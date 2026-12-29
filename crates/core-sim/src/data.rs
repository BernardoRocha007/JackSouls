use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::protocol::MatchMode;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnSpec {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub team: Option<u8>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnsByMode {
    #[serde(rename = "1v1")]
    pub duel_1v1: Vec<SpawnSpec>,
    #[serde(rename = "2v2")]
    pub team_2v2: Vec<SpawnSpec>,
    pub ffa: Vec<SpawnSpec>,
}

impl SpawnsByMode {
    pub fn for_mode(&self, mode: MatchMode) -> &[SpawnSpec] {
        match mode {
            MatchMode::Duel1v1 => &self.duel_1v1,
            MatchMode::Team2v2 => &self.team_2v2,
            MatchMode::FreeForAll => &self.ffa,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformSpec {
    pub id: String,
    pub pos: [f32; 3],
    pub size: [f32; 3],
    pub role: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RampSpec {
    pub id: String,
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub width: f32,
    #[serde(default)]
    pub steep: bool,
    pub visual_steps: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PillarSpec {
    pub pos: [f32; 3],
    pub radius: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LowWallSpec {
    pub id: String,
    pub pos: [f32; 3],
    pub size: [f32; 3],
    pub yaw: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchSpec {
    pub pos: [f32; 3],
    pub width: f32,
    pub height: f32,
    pub yaw: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrazierSpec {
    pub pos: [f32; 3],
    pub intensity: f32,
    pub distance: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaSpec {
    pub id: String,
    pub name: String,
    pub bounds_radius: f32,
    pub wall_segments: usize,
    pub wall_radius: f32,
    pub wall_thickness: f32,
    pub wall_base_height: f32,
    pub spawns: SpawnsByMode,
    pub platforms: Vec<PlatformSpec>,
    pub ramps: Vec<RampSpec>,
    pub pillars: Vec<PillarSpec>,
    #[serde(default)]
    pub low_walls: Vec<LowWallSpec>,
    #[serde(default)]
    pub arches: Vec<ArchSpec>,
    #[serde(default)]
    pub braziers: Vec<BrazierSpec>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttackData {
    pub startup_ticks: u16,
    pub active_ticks: u16,
    pub recovery_ticks: u16,
    pub stamina_cost: f32,
    pub damage: i32,
    pub stamina_guard_damage: f32,
    pub range: f32,
    pub radius: f32,
    pub knockback: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponData {
    pub id: String,
    pub name: String,
    pub light: AttackData,
    pub light2: AttackData,
    pub heavy: AttackData,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParryData {
    pub startup_ticks: u16,
    pub active_ticks: u16,
    pub recovery_ticks: u16,
    pub stamina_cost: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShieldData {
    pub id: String,
    pub name: String,
    pub damage_reduction: f32,
    pub parry: ParryData,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponsCatalog {
    pub critical_multiplier: f32,
    pub weapons: BTreeMap<String, WeaponData>,
    pub shields: BTreeMap<String, ShieldData>,
}

#[derive(Debug, Clone)]
pub struct GameData {
    pub arena: ArenaSpec,
    pub weapons: WeaponsCatalog,
}

impl GameData {
    pub fn default_weapon(&self) -> &WeaponData {
        self.weapons
            .weapons
            .get("iron_longsword")
            .expect("missing iron_longsword in weapons.json")
    }

    pub fn default_shield(&self) -> &ShieldData {
        self.weapons
            .shields
            .get("heater_shield")
            .expect("missing heater_shield in weapons.json")
    }
}

pub fn game_data() -> &'static GameData {
    static CACHE: OnceLock<GameData> = OnceLock::new();
    CACHE.get_or_init(|| {
        let arena: ArenaSpec =
            serde_json::from_str(include_str!("../../../data/arenas.json"))
                .expect("invalid data/arenas.json");
        let weapons: WeaponsCatalog =
            serde_json::from_str(include_str!("../../../data/weapons.json"))
                .expect("invalid data/weapons.json");
        GameData { arena, weapons }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_and_weapons_json_parse_cleanly() {
        let gd = game_data();
        assert_eq!(gd.arena.id, "ruinas_da_fenda");
        assert!(gd.arena.platforms.len() >= 6);
        assert!(gd.arena.ramps.len() >= 5);
        assert!(!gd.arena.low_walls.is_empty());
        assert!(gd.weapons.critical_multiplier >= 1.5);
        assert_eq!(gd.default_weapon().light2.damage, 25);
    }
}
