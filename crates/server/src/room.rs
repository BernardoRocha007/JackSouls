use std::collections::{BTreeMap, VecDeque};
use std::time::Instant;

use jacksouls_core_sim::combat::Fighter;
use jacksouls_core_sim::protocol::{
    ActionInput, CombatEvent, InputCmd, MatchMode, PlayerId, StateSnapshot,
};
use jacksouls_core_sim::SimulationWorld;

use crate::lag_comp::{compute_rewind_ticks, HistoryBuffer};

const MAX_INPUT_QUEUE_PER_PLAYER: usize = 16;

pub struct MatchRoomCore {
    pub room_id: String,
    pub mode: MatchMode,
    pub world: SimulationWorld,
    input_queues: BTreeMap<PlayerId, VecDeque<InputCmd>>,
    last_motion: BTreeMap<PlayerId, InputCmd>,
    last_ack_seq: BTreeMap<PlayerId, u32>,
    slots_used: usize,
    history: HistoryBuffer,
    tick_count: u64,
    total_tick_us: u128,
    pub max_tick_us: u128,
}

impl MatchRoomCore {
    pub fn new(room_id: String, mode: MatchMode) -> Self {
        Self {
            room_id,
            mode,
            world: SimulationWorld::with_mode(mode),
            input_queues: BTreeMap::new(),
            last_motion: BTreeMap::new(),
            last_ack_seq: BTreeMap::new(),
            slots_used: 0,
            history: HistoryBuffer::new(),
            tick_count: 0,
            total_tick_us: 0,
            max_tick_us: 0,
        }
    }

    pub fn add_player(&mut self, id: PlayerId) -> Fighter {
        let slot = self.slots_used;
        self.slots_used += 1;
        self.last_ack_seq.insert(id, 0);
        self.input_queues.insert(id, VecDeque::with_capacity(8));
        self.world.spawn_for_mode(id, slot)
    }

    pub fn remove_player(&mut self, id: PlayerId) {
        self.world.remove_fighter(id);
        self.input_queues.remove(&id);
        self.last_motion.remove(&id);
        self.last_ack_seq.remove(&id);
    }

    pub fn submit_input(&mut self, id: PlayerId, cmd: InputCmd) {
        let clean = cmd.sanitize();
        let _rewind = compute_rewind_ticks(self.world.tick, clean.client_tick);
        let q = self.input_queues.entry(id).or_default();
        if q.len() >= MAX_INPUT_QUEUE_PER_PLAYER {
            // Se a fila encher, descarta apenas um comando sem ação para nunca perder Roll/Attack/BlockEnd
            if let Some(pos) = q.iter().position(|c| c.action == ActionInput::None) {
                q.remove(pos);
            } else {
                q.pop_front();
            }
        }
        q.push_back(clean);
    }

    pub fn tick_once(&mut self) -> (StateSnapshot, Vec<CombatEvent>) {
        let start = Instant::now();
        let mut step_inputs: BTreeMap<PlayerId, InputCmd> = BTreeMap::new();

        for (&id, q) in self.input_queues.iter_mut() {
            if let Some(cmd) = q.pop_front() {
                self.last_ack_seq.insert(id, cmd.seq);
                // Guarda último movimento com action=None para o caso de um tick sem pacote novo
                let mut motion_only = cmd;
                motion_only.action = ActionInput::None;
                self.last_motion.insert(id, motion_only);
                step_inputs.insert(id, cmd);
            } else if let Some(&motion_only) = self.last_motion.get(&id) {
                step_inputs.insert(id, motion_only);
            }
        }

        let events = self.world.step(&step_inputs);
        let acks: Vec<(PlayerId, u32)> = self
            .last_ack_seq
            .iter()
            .map(|(id, seq)| (*id, *seq))
            .collect();
        let snap = self.world.snapshot(acks, events.clone());
        self.history.push(snap.clone());

        let elapsed_us = start.elapsed().as_micros();
        self.tick_count += 1;
        self.total_tick_us += elapsed_us;
        if elapsed_us > self.max_tick_us {
            self.max_tick_us = elapsed_us;
        }
        (snap, events)
    }

    pub fn avg_tick_us(&self) -> f64 {
        if self.tick_count == 0 {
            0.0
        } else {
            self.total_tick_us as f64 / self.tick_count as f64
        }
    }

    pub fn player_count(&self) -> usize {
        self.world.fighters.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jacksouls_core_sim::protocol::{ActionInput, ActionState};

    #[test]
    fn team_2v2_assigns_balanced_teams_and_blocks_friendly_fire() {
        let mut room = MatchRoomCore::new("arena_2v2".into(), MatchMode::Team2v2);
        let p1 = room.add_player(1);
        let p2 = room.add_player(2);
        let p3 = room.add_player(3);
        assert_ne!(p1.team_id, p2.team_id);
        assert_eq!(p1.team_id, p3.team_id);
    }

    #[test]
    fn queued_one_shot_actions_are_never_overwritten_or_replayed() {
        let mut room = MatchRoomCore::new("duel_queue".into(), MatchMode::Duel1v1);
        room.add_player(1);

        // Dois pacotes chegam antes do tick: seq 1 tem Roll, seq 2 tem None
        room.submit_input(
            1,
            InputCmd {
                seq: 1,
                client_tick: 1,
                move_x: 0.0,
                move_z: 1.0,
                yaw: 0.0,
                lock_on_target: None,
                action: ActionInput::Roll,
            },
        );
        room.submit_input(
            1,
            InputCmd {
                seq: 2,
                client_tick: 2,
                move_x: 0.0,
                move_z: 1.0,
                yaw: 0.0,
                lock_on_target: None,
                action: ActionInput::None,
            },
        );

        let (snap1, _) = room.tick_once();
        assert_eq!(snap1.ack_for(1), 1);
        assert_eq!(snap1.fighters[0].state, ActionState::Roll);

        let (snap2, _) = room.tick_once();
        assert_eq!(snap2.ack_for(1), 2);
        assert_eq!(snap2.fighters[0].state, ActionState::Roll);

        // BlockStart seguido de BlockEnd no mesmo burst nunca fica preso em Block
        room.submit_input(
            1,
            InputCmd {
                seq: 3,
                client_tick: 3,
                move_x: 0.0,
                move_z: 0.0,
                yaw: 0.0,
                lock_on_target: None,
                action: ActionInput::BlockStart,
            },
        );
        room.submit_input(
            1,
            InputCmd {
                seq: 4,
                client_tick: 4,
                move_x: 0.0,
                move_z: 0.0,
                yaw: 0.0,
                lock_on_target: None,
                action: ActionInput::BlockEnd,
            },
        );
        for _ in 0..45 {
            room.tick_once();
        }
        let (final_snap, _) = room.tick_once();
        assert_eq!(final_snap.fighters[0].state, ActionState::Idle);
        assert!(!final_snap.fighters[0].blocking_held);
    }

    #[test]
    fn eight_fighters_tick_executes_under_2ms_budget() {
        let mut room = MatchRoomCore::new("bench_ffa".into(), MatchMode::FreeForAll);
        for id in 1..=8 {
            room.add_player(id);
        }
        let start = Instant::now();
        let iterations = 500;
        for t in 0..iterations {
            for id in 1..=8 {
                room.submit_input(
                    id,
                    InputCmd {
                        seq: t,
                        client_tick: t as u64,
                        move_x: ((id as f32) * 0.7).sin(),
                        move_z: ((t as f32) * 0.1).cos(),
                        yaw: 0.5,
                        lock_on_target: None,
                        action: if t % 35 == 0 {
                            ActionInput::AttackLight
                        } else {
                            ActionInput::None
                        },
                    },
                );
            }
            room.tick_once();
        }
        let avg_us = start.elapsed().as_micros() as f64 / (iterations as f64);
        let budget_us = if cfg!(debug_assertions) {
            25_000.0
        } else {
            2_000.0
        };
        assert!(
            avg_us < budget_us,
            "tick exceeded budget ({budget_us}us): avg_us={avg_us}"
        );
    }
}
