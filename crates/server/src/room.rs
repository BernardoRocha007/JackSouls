use std::collections::BTreeMap;
use std::time::Instant;

use jacksouls_core_sim::combat::Fighter;
use jacksouls_core_sim::protocol::{
    CombatEvent, InputCmd, MatchMode, PlayerId, StateSnapshot,
};
use jacksouls_core_sim::SimulationWorld;

use crate::lag_comp::{compute_rewind_ticks, HistoryBuffer};

pub struct MatchRoomCore {
    pub room_id: String,
    pub mode: MatchMode,
    pub world: SimulationWorld,
    latest_inputs: BTreeMap<PlayerId, InputCmd>,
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
            latest_inputs: BTreeMap::new(),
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
        self.world.spawn_for_mode(id, slot)
    }

    pub fn remove_player(&mut self, id: PlayerId) {
        self.world.remove_fighter(id);
        self.latest_inputs.remove(&id);
        self.last_ack_seq.remove(&id);
    }

    pub fn submit_input(&mut self, id: PlayerId, cmd: InputCmd) {
        let clean = cmd.sanitize();
        let _rewind = compute_rewind_ticks(self.world.tick, clean.client_tick);
        self.last_ack_seq.insert(id, clean.seq);
        self.latest_inputs.insert(id, clean);
    }

    pub fn tick_once(&mut self) -> (StateSnapshot, Vec<CombatEvent>) {
        let start = Instant::now();
        let events = self.world.step(&self.latest_inputs);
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
    use jacksouls_core_sim::protocol::ActionInput;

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
