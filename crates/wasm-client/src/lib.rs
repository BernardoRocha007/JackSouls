use std::collections::{BTreeMap, VecDeque};

use jacksouls_core_sim::protocol::{
    ActionInput, ClientMessage, FighterSnapshot, InputCmd, MatchMode, PlayerId, ServerMessage,
    StateSnapshot,
};
use jacksouls_core_sim::SimulationWorld;
use serde::Serialize;
use wasm_bindgen::prelude::*;

const MAX_PENDING_INPUTS: usize = 120;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum IngestOutput<'a> {
    Welcome {
        #[serde(rename = "playerId")]
        player_id: PlayerId,
        #[serde(rename = "arenaId")]
        arena_id: &'a str,
        mode: MatchMode,
    },
    Snapshot {
        #[serde(rename = "predictedLocal")]
        predicted_local: Option<FighterSnapshot>,
        #[serde(rename = "serverSnapshot")]
        server_snapshot: &'a StateSnapshot,
    },
}

pub struct PredictedClientCore {
    pub local_id: Option<PlayerId>,
    pub world: SimulationWorld,
    pending_inputs: VecDeque<InputCmd>,
}

impl PredictedClientCore {
    pub fn new(mode: MatchMode) -> Self {
        Self {
            local_id: None,
            world: SimulationWorld::with_mode(mode),
            pending_inputs: VecDeque::with_capacity(MAX_PENDING_INPUTS),
        }
    }

    pub fn set_local_id(&mut self, id: PlayerId) {
        self.local_id = Some(id);
        if !self.world.fighters.contains_key(&id) {
            self.world.spawn_for_mode(id, 0);
        }
    }

    pub fn pending_len(&self) -> usize {
        self.pending_inputs.len()
    }

    pub fn predict_step(
        &mut self,
        seq: u32,
        client_tick: u64,
        move_x: f32,
        move_z: f32,
        yaw: f32,
        lock_target: i32,
        action_code: u8,
    ) -> Option<FighterSnapshot> {
        let cmd = InputCmd {
            seq,
            client_tick,
            move_x,
            move_z,
            yaw,
            lock_on_target: if lock_target >= 0 {
                Some(lock_target as PlayerId)
            } else {
                None
            },
            action: ActionInput::from_code(action_code),
        }
        .sanitize();

        let id = self.local_id?;
        if self.pending_inputs.len() >= MAX_PENDING_INPUTS {
            self.pending_inputs.pop_front();
        }
        self.pending_inputs.push_back(cmd);

        let mut map = BTreeMap::new();
        map.insert(id, cmd);
        self.world.step(&map);
        self.world.fighters.get(&id).map(|f| f.snapshot())
    }

    pub fn ingest_message(&mut self, msg: &ServerMessage) -> Option<FighterSnapshot> {
        match msg {
            ServerMessage::Welcome { player_id, .. } => {
                self.set_local_id(*player_id);
                self.pending_inputs.clear();
                self.world.fighters.get(player_id).map(|f| f.snapshot())
            }
            ServerMessage::Snapshot(snap) => {
                self.world.restore_snapshot(snap);
                let local_id = self.local_id?;
                let ack = snap.ack_for(local_id);

                while let Some(front) = self.pending_inputs.front() {
                    if front.seq <= ack {
                        self.pending_inputs.pop_front();
                    } else {
                        break;
                    }
                }

                // Re-simula apenas os inputs locais ainda não confirmados pelo servidor
                let replay: Vec<InputCmd> = self.pending_inputs.iter().copied().collect();
                for cmd in replay {
                    let mut map = BTreeMap::new();
                    map.insert(local_id, cmd);
                    self.world.step(&map);
                }

                self.world.fighters.get(&local_id).map(|f| f.snapshot())
            }
        }
    }

    pub fn ingest_bytes(&mut self, packet_bytes: &[u8]) -> Result<Option<FighterSnapshot>, String> {
        let msg: ServerMessage =
            postcard::from_bytes(packet_bytes).map_err(|e| format!("decode server msg: {e}"))?;
        Ok(self.ingest_message(&msg))
    }
}

#[wasm_bindgen]
pub fn encode_join_room(room_id: &str, mode_code: u8) -> Result<Vec<u8>, JsValue> {
    let msg = ClientMessage::JoinRoom {
        room_id: room_id.to_string(),
        mode: MatchMode::from_code(mode_code),
    };
    postcard::to_allocvec(&msg).map_err(|e| JsValue::from_str(&format!("encode join: {e}")))
}

#[wasm_bindgen]
pub fn encode_input_cmd(
    seq: u32,
    client_tick: u64,
    move_x: f32,
    move_z: f32,
    yaw: f32,
    lock_target: i32,
    action_code: u8,
) -> Result<Vec<u8>, JsValue> {
    let cmd = InputCmd {
        seq,
        client_tick,
        move_x,
        move_z,
        yaw,
        lock_on_target: if lock_target >= 0 {
            Some(lock_target as PlayerId)
        } else {
            None
        },
        action: ActionInput::from_code(action_code),
    }
    .sanitize();
    postcard::to_allocvec(&ClientMessage::Input(cmd))
        .map_err(|e| JsValue::from_str(&format!("encode input: {e}")))
}

#[wasm_bindgen]
pub struct PredictedClient(PredictedClientCore);

#[wasm_bindgen]
impl PredictedClient {
    #[wasm_bindgen(constructor)]
    pub fn new(mode_code: u8) -> Self {
        Self(PredictedClientCore::new(MatchMode::from_code(mode_code)))
    }

    pub fn set_local_id(&mut self, id: u32) {
        self.0.set_local_id(id);
    }

    pub fn predict_local(
        &mut self,
        seq: u32,
        client_tick: u64,
        move_x: f32,
        move_z: f32,
        yaw: f32,
        lock_target: i32,
        action_code: u8,
    ) -> Result<String, JsValue> {
        let snap = self
            .0
            .predict_step(seq, client_tick, move_x, move_z, yaw, lock_target, action_code);
        serde_json::to_string(&snap).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn ingest_server_packet(&mut self, packet_bytes: &[u8]) -> Result<String, JsValue> {
        let msg: ServerMessage = postcard::from_bytes(packet_bytes)
            .map_err(|e| JsValue::from_str(&format!("decode server msg: {e}")))?;
        let predicted = self.0.ingest_message(&msg);

        match &msg {
            ServerMessage::Welcome {
                player_id,
                arena_id,
                mode,
            } => serde_json::to_string(&IngestOutput::Welcome {
                player_id: *player_id,
                arena_id,
                mode: *mode,
            })
            .map_err(|e| JsValue::from_str(&e.to_string())),
            ServerMessage::Snapshot(snap) => serde_json::to_string(&IngestOutput::Snapshot {
                predicted_local: predicted,
                server_snapshot: snap,
            })
            .map_err(|e| JsValue::from_str(&e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jacksouls_core_sim::protocol::{ActionState, MatchMode, ServerMessage};

    #[test]
    fn reconcile_replays_only_unacknowledged_inputs_and_drops_acked() {
        let mut client = PredictedClientCore::new(MatchMode::Duel1v1);
        client.set_local_id(1);

        for seq in 1..=5 {
            client.predict_step(seq, seq as u64, 0.0, 1.0, 0.0, -1, 0);
        }
        assert_eq!(client.pending_len(), 5);

        let mut auth_world = SimulationWorld::with_mode(MatchMode::Duel1v1);
        auth_world.spawn_fighter(1, Some(1), 0.0, 0.0, 0.0, 0.0);
        auth_world
            .fighters
            .get_mut(&1)
            .unwrap()
            .enter_state(ActionState::Hitstun);
        let snap = auth_world.snapshot(vec![(1, 3)], vec![]);
        let bytes = postcard::to_allocvec(&ServerMessage::Snapshot(snap)).unwrap();

        let reconciled = client.ingest_bytes(&bytes).unwrap();
        assert_eq!(client.pending_len(), 2);
        let local = reconciled.unwrap();
        assert_eq!(local.state, ActionState::Hitstun);
        assert!(local.z.abs() < 0.05);
    }
}
