use serde::{Deserialize, Serialize};

pub const TICK_RATE_HZ: u32 = 60;
pub const FIXED_DT: f32 = 1.0 / (TICK_RATE_HZ as f32);
pub const MAX_LAG_COMP_TICKS: u64 = 9; // 150 ms @ 60 Hz
pub const HISTORY_BUFFER_TICKS: usize = 30; // 500 ms @ 60 Hz

pub type PlayerId = u32;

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

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InputCmd {
    pub seq: u32,
    pub move_x: f32,
    pub move_z: f32,
    pub yaw: f32,
    pub lock_on_target: Option<PlayerId>,
    pub action: ActionInput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionState {
    Idle,
    Move,
    Airborne,
    Roll,
    AttackLight,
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
    pub hp: i32,
    pub max_hp: i32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub state: ActionState,
    pub state_tick: u16,
    pub grounded: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateSnapshot {
    pub tick: u64,
    pub ack_seq: u32,
    pub fighters: Vec<FighterSnapshot>,
    pub events: Vec<CombatEvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientMessage {
    JoinRoom { room_id: String, team_id: Option<u8> },
    Input(InputCmd),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome { player_id: PlayerId, arena_id: String },
    Snapshot(StateSnapshot),
}
