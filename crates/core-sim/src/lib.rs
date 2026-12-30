pub mod combat;
pub mod data;
pub mod physics;
pub mod protocol;

use std::collections::BTreeMap;

use combat::{resolve_melee_exchange, Fighter};
use data::game_data;
use physics::ArenaPhysics;
use protocol::{ActionState, CombatEvent, InputCmd, MatchMode, PlayerId, StateSnapshot, FIXED_DT};

const MOVE_SPEED: f32 = 5.4;
const BLOCK_SPEED: f32 = 2.4;
const ROLL_SPEED: f32 = 9.2;
const GRAVITY: f32 = -22.0;

pub struct SimulationWorld {
    pub tick: u64,
    pub mode: MatchMode,
    pub fighters: BTreeMap<PlayerId, Fighter>,
    pub physics: ArenaPhysics,
}

impl Default for SimulationWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl SimulationWorld {
    pub fn new() -> Self {
        Self::with_mode(MatchMode::FreeForAll)
    }

    pub fn with_mode(mode: MatchMode) -> Self {
        Self {
            tick: 0,
            mode,
            fighters: BTreeMap::new(),
            physics: ArenaPhysics::new_ruinas_da_fenda(),
        }
    }

    pub fn spawn_fighter(
        &mut self,
        id: PlayerId,
        team_id: Option<u8>,
        x: f32,
        y: f32,
        z: f32,
        yaw: f32,
    ) {
        self.fighters
            .insert(id, Fighter::new(id, team_id, x, y, z, yaw));
    }

    pub fn spawn_for_mode(&mut self, id: PlayerId, slot: usize) -> Fighter {
        let spawns = game_data().arena.spawns.for_mode(self.mode);
        let sp = &spawns[slot % spawns.len()];
        let team_id = match self.mode {
            MatchMode::Duel1v1 => Some(if slot % 2 == 0 { 1 } else { 2 }),
            MatchMode::Team2v2 => sp.team.or(Some(if slot % 2 == 0 { 1 } else { 2 })),
            MatchMode::FreeForAll => None,
        };
        let fighter = Fighter::new(id, team_id, sp.x, sp.y, sp.z, sp.yaw);
        self.fighters.insert(id, fighter.clone());
        fighter
    }

    pub fn remove_fighter(&mut self, id: PlayerId) {
        self.fighters.remove(&id);
    }

    pub fn restore_snapshot(&mut self, snap: &StateSnapshot) {
        self.tick = snap.tick;
        let present: std::collections::BTreeSet<PlayerId> =
            snap.fighters.iter().map(|f| f.id).collect();
        self.fighters.retain(|id, _| present.contains(id));

        for fs in &snap.fighters {
            if let Some(f) = self.fighters.get_mut(&fs.id) {
                f.apply_snapshot(fs);
            } else {
                let mut f = Fighter::new(fs.id, fs.team_id, fs.x, fs.y, fs.z, fs.yaw);
                f.apply_snapshot(fs);
                self.fighters.insert(fs.id, f);
            }
        }
    }

    pub fn step(&mut self, inputs: &BTreeMap<PlayerId, InputCmd>) -> Vec<CombatEvent> {
        self.tick += 1;

        for (id, fighter) in self.fighters.iter_mut() {
            let input = inputs.get(id).map(InputCmd::sanitize);
            let mut move_x = 0.0_f32;
            let mut move_z = 0.0_f32;

            if let Some(cmd) = input {
                fighter.queue_action(cmd.action);
                if fighter.can_track_yaw() {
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

            if fighter.state == ActionState::Dead {
                continue;
            }

            let (dx, dz) = match fighter.state {
                ActionState::Move => (
                    move_x * MOVE_SPEED * FIXED_DT,
                    move_z * MOVE_SPEED * FIXED_DT,
                ),
                ActionState::Block => (
                    move_x * BLOCK_SPEED * FIXED_DT,
                    move_z * BLOCK_SPEED * FIXED_DT,
                ),
                ActionState::Roll => {
                    // Curva de velocidade estilo Dark Souls 3: impulso forte na rolagem, desaceleração na queda
                    let (fx, fz) = fighter.forward_xz();
                    let speed = if fighter.state_tick < 20 {
                        ROLL_SPEED * 1.06
                    } else {
                        let t = ((fighter.state_tick - 20) as f32 / 14.0).clamp(0.0, 1.0);
                        ROLL_SPEED * (1.0 - t) * 0.55
                    };
                    (fx * speed * FIXED_DT, fz * speed * FIXED_DT)
                }
                ActionState::AttackLight | ActionState::AttackLight2 => {
                    // Passo/lunge curto durante startup+active (como R1 do DS3) e planta os pés no recovery
                    let (fx, fz) = fighter.forward_xz();
                    let speed = if fighter.state_tick >= 3 && fighter.state_tick < 15 {
                        2.8
                    } else {
                        0.0
                    };
                    (fx * speed * FIXED_DT, fz * speed * FIXED_DT)
                }
                ActionState::AttackHeavy => {
                    // Avanço mais pesado durante o preparo/golpe do R2 e parada total no recovery
                    let (fx, fz) = fighter.forward_xz();
                    let speed = if fighter.state_tick >= 8 && fighter.state_tick < 28 {
                        3.8
                    } else {
                        0.0
                    };
                    (fx * speed * FIXED_DT, fz * speed * FIXED_DT)
                }
                ActionState::Airborne => (
                    move_x * (MOVE_SPEED * 0.45) * FIXED_DT,
                    move_z * (MOVE_SPEED * 0.45) * FIXED_DT,
                ),
                _ => (0.0, 0.0),
            };

            let total_dx = dx + fighter.kb_vx * FIXED_DT;
            let total_dz = dz + fighter.kb_vz * FIXED_DT;

            fighter.vy = if fighter.grounded {
                -1.5
            } else {
                (fighter.vy + GRAVITY * FIXED_DT).max(-28.0)
            };
            let dy = fighter.vy * FIXED_DT;

            let (nx, ny, nz, grounded) = self
                .physics
                .move_fighter(fighter.x, fighter.y, fighter.z, total_dx, dy, total_dz, FIXED_DT);
            fighter.x = nx;
            fighter.y = ny;
            fighter.z = nz;
            fighter.grounded = grounded;
        }

        // Resolução determinística de combate (ordem por PlayerId via BTreeMap)
        let ids: Vec<PlayerId> = self.fighters.keys().copied().collect();
        let mut events = Vec::new();
        for &attacker_id in &ids {
            let profile = match self
                .fighters
                .get(&attacker_id)
                .and_then(|f| f.active_attack_profile())
            {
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

    pub fn snapshot(&self, acks: Vec<(PlayerId, u32)>, events: Vec<CombatEvent>) -> StateSnapshot {
        StateSnapshot {
            tick: self.tick,
            acks,
            fighters: self.fighters.values().map(Fighter::snapshot).collect(),
            events,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::ActionInput;

    #[test]
    fn determinism_600_ticks_identical() {
        let mut a = SimulationWorld::with_mode(MatchMode::FreeForAll);
        let mut b = SimulationWorld::with_mode(MatchMode::FreeForAll);
        for slot in 0..4 {
            a.spawn_for_mode((slot + 1) as PlayerId, slot);
            b.spawn_for_mode((slot + 1) as PlayerId, slot);
        }

        for t in 0..600_u32 {
            let mut inputs = BTreeMap::new();
            for id in 1..=4_u32 {
                let action = if (t + id * 17) % 45 == 0 {
                    ActionInput::AttackLight
                } else if (t + id * 11) % 70 == 0 {
                    ActionInput::Roll
                } else {
                    ActionInput::None
                };
                inputs.insert(
                    id,
                    InputCmd {
                        seq: t,
                        client_tick: t as u64,
                        move_x: ((t as f32) * 0.05 + id as f32).sin(),
                        move_z: ((t as f32) * 0.03 + id as f32).cos(),
                        yaw: ((t as f32) * 0.02 + id as f32).sin(),
                        lock_on_target: None,
                        action,
                    },
                );
            }
            a.step(&inputs);
            b.step(&inputs);
        }

        assert_eq!(a.snapshot(vec![], vec![]), b.snapshot(vec![], vec![]));
    }
}
