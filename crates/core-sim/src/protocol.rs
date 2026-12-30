use serde::{Deserialize, Serialize};

pub const TICK_RATE_HZ: u32 = 60;
pub const FIXED_DT: f32 = 1.0 / (TICK_RATE_HZ as f32);
pub const MAX_LAG_COMP_TICKS: u64 = 9; // 150 ms @ 60 Hz
pub const HISTORY_BUFFER_TICKS: usize = 30; // 500 ms @ 60 Hz

pub type PlayerId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchMode {
    Duel1v1,
    Team2v2,
    FreeForAll,
}

impl MatchMode {
    pub fn from_code(code: u8) -> Self {
        match code {
            0 => MatchMode::Duel1v1,
            1 => MatchMode::Team2v2,
            _ => MatchMode::FreeForAll,
        }
    }

    pub fn max_players(self) -> usize {
        match self {
            MatchMode::Duel1v1 => 2,
            MatchMode::Team2v2 => 4,
            MatchMode::FreeForAll => 8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionInput {
    None,
    AttackLight,
    AttackHeavy,
    Roll,
    BlockStart,
    BlockEnd,
    Parry,
}

impl ActionInput {
    pub fn from_code(code: u8) -> Self {
        match code {
            1 => ActionInput::AttackLight,
            2 => ActionInput::AttackHeavy,
            3 => ActionInput::Roll,
            4 => ActionInput::BlockStart,
            5 => ActionInput::BlockEnd,
            6 => ActionInput::Parry,
            _ => ActionInput::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InputCmd {
    pub seq: u32,
    pub client_tick: u64,
    pub move_x: f32,
    pub move_z: f32,
    pub yaw: f32,
    pub lock_on_target: Option<PlayerId>,
    pub action: ActionInput,
}

impl InputCmd {
    /// Anti-cheat: elimina NaN/Inf, impede speedhack via vetor > 1.0 e normaliza yaw em [-PI, PI].
    pub fn sanitize(&self) -> Self {
        let mut mx = if self.move_x.is_finite() {
            self.move_x
        } else {
            0.0
        };
        let mut mz = if self.move_z.is_finite() {
            self.move_z
        } else {
            0.0
        };
        let mag = (mx * mx + mz * mz).sqrt();
        if mag > 1.0 {
            mx /= mag;
            mz /= mag;
        }
        let yaw = if self.yaw.is_finite() {
            let pi = std::f32::consts::PI;
            let two_pi = std::f32::consts::TAU;
            let wrapped = (self.yaw + pi).rem_euclid(two_pi) - pi;
            wrapped
        } else {
            0.0
        };
        Self {
            seq: self.seq,
            client_tick: self.client_tick,
            move_x: mx,
            move_z: mz,
            yaw,
            lock_on_target: self.lock_on_target,
            action: self.action,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionState {
    Idle,
    Move,
    Airborne,
    Roll,
    AttackLight,
    AttackLight2,
    AttackHeavy,
    Block,
    Parry,
    Hitstun,
    GuardBreak,
    Parried,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatEvent {
    Hit {
        attacker: PlayerId,
        target: PlayerId,
        damage: i32,
        critical: bool,
    },
    Blocked {
        attacker: PlayerId,
        target: PlayerId,
        stamina_loss: i32,
        chip_damage: i32,
    },
    GuardBroken {
        attacker: PlayerId,
        target: PlayerId,
    },
    Parried {
        attacker: PlayerId,
        defender: PlayerId,
    },
    Evaded {
        attacker: PlayerId,
        defender: PlayerId,
    },
    FighterDied {
        victim: PlayerId,
        killer: PlayerId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FighterSnapshot {
    pub id: PlayerId,
    pub team_id: Option<u8>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub kb_vx: f32,
    pub kb_vz: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub state: ActionState,
    pub state_tick: u16,
    pub grounded: bool,
    pub blocking_held: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateSnapshot {
    pub tick: u64,
    pub acks: Vec<(PlayerId, u32)>,
    pub fighters: Vec<FighterSnapshot>,
    pub events: Vec<CombatEvent>,
}

impl StateSnapshot {
    pub fn ack_for(&self, id: PlayerId) -> u32 {
        self.acks
            .iter()
            .find_map(|(pid, seq)| if *pid == id { Some(*seq) } else { None })
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientMessage {
    JoinRoom { room_id: String, mode: MatchMode },
    Input(InputCmd),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome {
        player_id: PlayerId,
        arena_id: String,
        mode: MatchMode,
    },
    Snapshot(StateSnapshot),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_clamps_speedhack_and_replaces_nan() {
        let raw = InputCmd {
            seq: 7,
            client_tick: 120,
            move_x: 99.0,
            move_z: 99.0,
            yaw: f32::NAN,
            lock_on_target: None,
            action: ActionInput::AttackLight,
        };
        let clean = raw.sanitize();
        let mag = (clean.move_x * clean.move_x + clean.move_z * clean.move_z).sqrt();
        assert!((mag - 1.0).abs() < 1e-4);
        assert_eq!(clean.yaw, 0.0);
    }
}
