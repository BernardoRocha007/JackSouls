pub mod combat;
pub mod physics;
pub mod protocol;

use std::collections::BTreeMap;

use combat::{Fighter, resolve_melee_exchange};
use physics::ArenaPhysics;
use protocol::{ActionState, CombatEvent, FIXED_DT, InputCmd, PlayerId, StateSnapshot};

const MOVE_SPEED: f32 = 5.4;
const BLOCK_SPEED: f32 = 2.4;
const ROLL_SPEED: f32 = 9.2;
const GRAVITY: f32 = -22.0;

pub struct SimulationWorld {
    pub tick: u64,
    pub fighters: BTreeMap<PlayerId, Fighter>,
    pub physics: ArenaPhysics,
}

impl SimulationWorld {
    pub fn new() -> Self {
        Self {
            tick: 0,
            fighters: BTreeMap::new(),
            physics: ArenaPhysics::new_ruinas_da_fenda(),
        }
    }

    pub fn spawn_fighter(&mut self, id: PlayerId, team_id: Option<u8>, x: f32, y: f32, z: f32, yaw: f32) {
        self.fighters.insert(id, Fighter::new(id, team_id, x, y, z, yaw));
    }

    pub fn remove_fighter(&mut self, id: PlayerId) {
        self.fighters.remove(&id);
    }

    pub fn step(&mut self, inputs: &BTreeMap<PlayerId, InputCmd>) -> Vec<CombatEvent> {
        self.tick += 1;

        for (id, fighter) in self.fighters.iter_mut() {
            let input = inputs.get(id).copied();
            let mut move_x = 0.0_f32;
            let mut move_z = 0.0_f32;

            if let Some(cmd) = input {
                fighter.queue_action(cmd.action);
                if fighter.can_accept_action() {
                    fighter.yaw = cmd.yaw;
                }
                move_x = cmd.move_x;
                move_z = cmd.move_z;
            }

            let move_len = (move_x * move_x + move_z * move_z).sqrt();
            let moving = move_len > 0.05;
            if move_len > 1.0 {
                move_x /= move_len;
                move_z /= move_len;
            }

            fighter.tick_fsm(moving);

            let (dx, dz) = match fighter.state {
                ActionState::Move => (move_x * MOVE_SPEED * FIXED_DT, move_z * MOVE_SPEED * FIXED_DT),
                ActionState::Block => (move_x * BLOCK_SPEED * FIXED_DT, move_z * BLOCK_SPEED * FIXED_DT),
                ActionState::Roll => {
                    let (fx, fz) = fighter.forward_xz();
                    (fx * ROLL_SPEED * FIXED_DT, fz * ROLL_SPEED * FIXED_DT)
                }
                ActionState::Airborne => (move_x * (MOVE_SPEED * 0.45) * FIXED_DT, move_z * (MOVE_SPEED * 0.45) * FIXED_DT),
                _ => (0.0, 0.0),
            };

            fighter.vy = if fighter.grounded { -1.5 } else { (fighter.vy + GRAVITY * FIXED_DT).max(-28.0) };
            let dy = fighter.vy * FIXED_DT;

            let (nx, ny, nz, grounded) =
                self.physics
                    .move_fighter(fighter.x, fighter.y, fighter.z, dx, dy, dz, FIXED_DT);
            fighter.x = nx;
            fighter.y = ny;
            fighter.z = nz;
            fighter.grounded = grounded;
        }

        // Resolução determinística de combate (ordem por PlayerId via BTreeMap)
        let ids: Vec<PlayerId> = self.fighters.keys().copied().collect();
        let mut events = Vec::new();
        for &attacker_id in &ids {
            let profile = match self.fighters.get(&attacker_id).and_then(|f| f.active_attack_profile()) {
                Some(p) => p,
                None => continue,
            };
            for &defender_id in &ids {
                if attacker_id == defender_id {
                    continue;
                }
                let mut attacker = self.fighters.remove(&attacker_id).unwrap();
                let mut defender = self.fighters.remove(&defender_id).unwrap();
                if let Some(ev) = resolve_melee_exchange(&mut attacker, &mut defender, profile) {
                    events.push(ev);
                }
                self.fighters.insert(attacker_id, attacker);
                self.fighters.insert(defender_id, defender);
            }
        }

        events
    }

    pub fn snapshot(&self, ack_seq: u32, events: Vec<CombatEvent>) -> StateSnapshot {
        StateSnapshot {
            tick: self.tick,
            ack_seq,
            fighters: self.fighters.values().map(Fighter::snapshot).collect(),
            events,
        }
    }
}
