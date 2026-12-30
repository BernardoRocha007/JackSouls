use crate::data::{game_data, AttackData};
use crate::protocol::{ActionInput, ActionState, CombatEvent, FighterSnapshot, PlayerId, FIXED_DT};

pub const ROLL_TOTAL_TICKS: u16 = 34; // ~0.57s (Dark Souls 3 medium roll)
pub const ROLL_IFRAME_START: u16 = 0; // Frame 0 imediato como no DS3
pub const ROLL_IFRAME_END: u16 = 13;  // 13 i-frames @ 60 Hz (seguidos de recovery punível por roll-catch)
pub const ROLL_STAMINA_COST: f32 = 22.0;

pub const HITSTUN_TICKS: u16 = 22; // Permite true-combo R1 -> R1 e roll antes do 3º golpe
pub const GUARD_BREAK_TICKS: u16 = 45;
pub const PARRIED_TICKS: u16 = 60;
pub const RESPAWN_TICKS: u16 = 180; // 3.0s @ 60 Hz
pub const INPUT_BUFFER_TICKS: u16 = 14; // ~233 ms (buffer estilo DS3)
pub const TRACKING_WINDOW_TICKS: u16 = 8; // Tracking no início do windup; depois trava a direção
pub const COMBO_CANCEL_TAIL_TICKS: u16 = 12; // R1 -> R1 abre no frame 24 (logo após o hit)
pub const ROLL_CANCEL_TAIL_TICKS: u16 = 8; // Permite rolar na cauda final do recovery (estilo DS3)
pub const KNOCKBACK_DECAY: f32 = 12.0;

pub fn light_attack_data() -> AttackData {
    game_data().default_weapon().light
}

pub fn light2_attack_data() -> AttackData {
    game_data().default_weapon().light2
}

pub fn heavy_attack_data() -> AttackData {
    game_data().default_weapon().heavy
}

#[derive(Debug, Clone)]
pub struct Fighter {
    pub id: PlayerId,
    pub team_id: Option<u8>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vy: f32,
    pub yaw: f32,
    pub kb_vx: f32,
    pub kb_vz: f32,
    pub spawn_pos: (f32, f32, f32, f32),
    pub hp: i32,
    pub max_hp: i32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub state: ActionState,
    pub state_tick: u16,
    pub grounded: bool,
    pub blocking_held: bool,
    pub buffered_action: Option<(ActionInput, u16)>,
    pub attack_instance_id: u32,
    pub hit_targets: Vec<PlayerId>,
}

impl Fighter {
    pub fn new(id: PlayerId, team_id: Option<u8>, x: f32, y: f32, z: f32, yaw: f32) -> Self {
        Self {
            id,
            team_id,
            x,
            y,
            z,
            vy: 0.0,
            yaw,
            kb_vx: 0.0,
            kb_vz: 0.0,
            spawn_pos: (x, y, z, yaw),
            hp: 100,
            max_hp: 100,
            stamina: 100.0,
            max_stamina: 100.0,
            state: ActionState::Idle,
            state_tick: 0,
            grounded: true,
            blocking_held: false,
            buffered_action: None,
            attack_instance_id: 0,
            hit_targets: Vec::new(),
        }
    }

    pub fn snapshot(&self) -> FighterSnapshot {
        FighterSnapshot {
            id: self.id,
            team_id: self.team_id,
            x: self.x,
            y: self.y,
            z: self.z,
            yaw: self.yaw,
            kb_vx: self.kb_vx,
            kb_vz: self.kb_vz,
            hp: self.hp,
            max_hp: self.max_hp,
            stamina: self.stamina,
            max_stamina: self.max_stamina,
            state: self.state,
            state_tick: self.state_tick,
            grounded: self.grounded,
            blocking_held: self.blocking_held,
        }
    }

    pub fn apply_snapshot(&mut self, snap: &FighterSnapshot) {
        self.team_id = snap.team_id;
        self.x = snap.x;
        self.y = snap.y;
        self.z = snap.z;
        self.yaw = snap.yaw;
        self.kb_vx = snap.kb_vx;
        self.kb_vz = snap.kb_vz;
        self.hp = snap.hp;
        self.max_hp = snap.max_hp;
        self.stamina = snap.stamina;
        self.max_stamina = snap.max_stamina;
        self.state = snap.state;
        self.state_tick = snap.state_tick;
        self.grounded = snap.grounded;
        self.blocking_held = snap.blocking_held;
        self.buffered_action = None;
    }

    pub fn is_invulnerable(&self) -> bool {
        self.state == ActionState::Roll
            && self.state_tick >= ROLL_IFRAME_START
            && self.state_tick <= ROLL_IFRAME_END
    }

    pub fn is_parry_active(&self) -> bool {
        let p = game_data().default_shield().parry;
        self.state == ActionState::Parry
            && self.state_tick >= p.startup_ticks
            && self.state_tick < p.startup_ticks + p.active_ticks
    }

    pub fn active_attack_profile(&self) -> Option<AttackData> {
        let profile = match self.state {
            ActionState::AttackLight => light_attack_data(),
            ActionState::AttackLight2 => light2_attack_data(),
            ActionState::AttackHeavy => heavy_attack_data(),
            _ => return None,
        };
        let active_end = profile.startup_ticks + profile.active_ticks;
        if self.state_tick >= profile.startup_ticks && self.state_tick < active_end {
            Some(profile)
        } else {
            None
        }
    }

    pub fn can_accept_action(&self) -> bool {
        matches!(
            self.state,
            ActionState::Idle | ActionState::Move | ActionState::Block
        )
    }

    pub fn can_track_yaw(&self) -> bool {
        self.can_accept_action()
            || (matches!(
                self.state,
                ActionState::AttackLight | ActionState::AttackLight2 | ActionState::AttackHeavy
            ) && self.state_tick <= TRACKING_WINDOW_TICKS)
    }

    pub fn queue_action(&mut self, action: ActionInput) {
        match action {
            ActionInput::None => {}
            ActionInput::BlockStart => self.blocking_held = true,
            ActionInput::BlockEnd => self.blocking_held = false,
            other => {
                self.buffered_action = Some((other, INPUT_BUFFER_TICKS));
            }
        }
    }

    pub fn tick_fsm(&mut self, moving: bool) {
        if self.state == ActionState::Dead {
            self.state_tick = self.state_tick.saturating_add(1);
            if self.state_tick >= RESPAWN_TICKS {
                self.respawn();
            }
            return;
        }

        if let Some((act, ttl)) = self.buffered_action {
            if ttl <= 1 {
                self.buffered_action = None;
            } else {
                self.buffered_action = Some((act, ttl - 1));
            }
        }

        if !self.grounded && self.state != ActionState::Airborne && self.state != ActionState::Roll {
            self.enter_state(ActionState::Airborne);
            return;
        }

        if self.grounded && self.state == ActionState::Airborne {
            self.enter_state(if moving {
                ActionState::Move
            } else {
                ActionState::Idle
            });
        }

        self.state_tick = self.state_tick.saturating_add(1);

        // Decaimento de knockback horizontal
        let kb_mag = (self.kb_vx * self.kb_vx + self.kb_vz * self.kb_vz).sqrt();
        if kb_mag > 0.001 {
            let new_mag = (kb_mag - KNOCKBACK_DECAY * FIXED_DT).max(0.0);
            let scale = new_mag / kb_mag;
            self.kb_vx *= scale;
            self.kb_vz *= scale;
        } else {
            self.kb_vx = 0.0;
            self.kb_vz = 0.0;
        }

        let light = light_attack_data();
        let light2 = light2_attack_data();
        let heavy = heavy_attack_data();
        let parry = game_data().default_shield().parry;

        // Cancel de combo AttackLight -> AttackLight2 (DS3: abre após active + follow-through curto)
        if self.state == ActionState::AttackLight {
            let total = light.startup_ticks + light.active_ticks + light.recovery_ticks;
            let cancel_start = total.saturating_sub(COMBO_CANCEL_TAIL_TICKS);
            if self.state_tick >= cancel_start {
                if let Some((ActionInput::AttackLight, _)) = self.buffered_action {
                    if self.stamina >= light2.stamina_cost {
                        self.buffered_action = None;
                        self.stamina -= light2.stamina_cost;
                        self.attack_instance_id = self.attack_instance_id.wrapping_add(1);
                        self.hit_targets.clear();
                        self.enter_state(ActionState::AttackLight2);
                        return;
                    }
                }
            }
        }

        // Roll-cancel na cauda final do recovery de ataques (estilo Dark Souls 3:
        // o golpe compromete startup+active+recovery inicial, mas libera esquiva no final)
        let attack_total = match self.state {
            ActionState::AttackLight => {
                Some(light.startup_ticks + light.active_ticks + light.recovery_ticks)
            }
            ActionState::AttackLight2 => {
                Some(light2.startup_ticks + light2.active_ticks + light2.recovery_ticks)
            }
            ActionState::AttackHeavy => {
                Some(heavy.startup_ticks + heavy.active_ticks + heavy.recovery_ticks)
            }
            _ => None,
        };
        if let Some(total) = attack_total {
            if self.state_tick >= total.saturating_sub(ROLL_CANCEL_TAIL_TICKS) {
                if let Some((ActionInput::Roll, _)) = self.buffered_action {
                    if self.stamina >= ROLL_STAMINA_COST {
                        self.buffered_action = None;
                        self.stamina -= ROLL_STAMINA_COST;
                        self.enter_state(ActionState::Roll);
                        return;
                    }
                }
            }
        }

        let finished = match self.state {
            ActionState::Roll => self.state_tick >= ROLL_TOTAL_TICKS,
            ActionState::AttackLight => {
                self.state_tick >= light.startup_ticks + light.active_ticks + light.recovery_ticks
            }
            ActionState::AttackLight2 => {
                self.state_tick
                    >= light2.startup_ticks + light2.active_ticks + light2.recovery_ticks
            }
            ActionState::AttackHeavy => {
                self.state_tick >= heavy.startup_ticks + heavy.active_ticks + heavy.recovery_ticks
            }
            ActionState::Parry => {
                self.state_tick >= parry.startup_ticks + parry.active_ticks + parry.recovery_ticks
            }
            ActionState::Hitstun => self.state_tick >= HITSTUN_TICKS,
            ActionState::GuardBreak => self.state_tick >= GUARD_BREAK_TICKS,
            ActionState::Parried => self.state_tick >= PARRIED_TICKS,
            _ => false,
        };

        if finished {
            self.enter_state(ActionState::Idle);
        }

        if self.can_accept_action() {
            if let Some((buffered, _)) = self.buffered_action.take() {
                if self.try_start_action(buffered) {
                    return;
                }
            }

            if self.blocking_held {
                if self.state != ActionState::Block {
                    self.enter_state(ActionState::Block);
                }
            } else if moving {
                if self.state != ActionState::Move {
                    self.enter_state(ActionState::Move);
                }
            } else if self.state != ActionState::Idle {
                self.enter_state(ActionState::Idle);
            }
        }

        // Regeneração de stamina (mais lenta em Block, pausada durante ações)
        let regen_per_sec = match self.state {
            ActionState::Idle | ActionState::Move => 28.0,
            ActionState::Block => 8.0,
            _ => 0.0,
        };
        if regen_per_sec > 0.0 {
            self.stamina = (self.stamina + regen_per_sec * FIXED_DT).min(self.max_stamina);
        }
    }

    fn try_start_action(&mut self, action: ActionInput) -> bool {
        if !self.grounded {
            return false;
        }
        let light = light_attack_data();
        let heavy = heavy_attack_data();
        let parry = game_data().default_shield().parry;

        match action {
            ActionInput::Roll if self.stamina >= ROLL_STAMINA_COST => {
                self.stamina -= ROLL_STAMINA_COST;
                self.enter_state(ActionState::Roll);
                true
            }
            ActionInput::AttackLight if self.stamina >= light.stamina_cost => {
                self.stamina -= light.stamina_cost;
                self.attack_instance_id = self.attack_instance_id.wrapping_add(1);
                self.hit_targets.clear();
                self.enter_state(ActionState::AttackLight);
                true
            }
            ActionInput::AttackHeavy if self.stamina >= heavy.stamina_cost => {
                self.stamina -= heavy.stamina_cost;
                self.attack_instance_id = self.attack_instance_id.wrapping_add(1);
                self.hit_targets.clear();
                self.enter_state(ActionState::AttackHeavy);
                true
            }
            ActionInput::Parry if self.stamina >= parry.stamina_cost => {
                self.stamina -= parry.stamina_cost;
                self.enter_state(ActionState::Parry);
                true
            }
            _ => false,
        }
    }

    pub fn respawn(&mut self) {
        self.x = self.spawn_pos.0;
        self.y = self.spawn_pos.1;
        self.z = self.spawn_pos.2;
        self.yaw = self.spawn_pos.3;
        self.vy = 0.0;
        self.kb_vx = 0.0;
        self.kb_vz = 0.0;
        self.hp = self.max_hp;
        self.stamina = self.max_stamina;
        self.blocking_held = false;
        self.buffered_action = None;
        self.hit_targets.clear();
        self.enter_state(ActionState::Idle);
    }

    pub fn enter_state(&mut self, next: ActionState) {
        self.state = next;
        self.state_tick = 0;
    }

    pub fn forward_xz(&self) -> (f32, f32) {
        (self.yaw.sin(), self.yaw.cos())
    }
}

/// Resolve colisão e hierarquia de combate entre um atacante em janela ativa e um defensor.
/// Hierarquia imutável: i-frame (Roll) > Parry > Block > Hit.
pub fn resolve_melee_exchange(
    attacker: &mut Fighter,
    defender: &mut Fighter,
    profile: AttackData,
) -> Option<CombatEvent> {
    if attacker.id == defender.id || defender.state == ActionState::Dead {
        return None;
    }
    if let (Some(ta), Some(td)) = (attacker.team_id, defender.team_id) {
        if ta == td {
            return None;
        }
    }
    if attacker.hit_targets.contains(&defender.id) {
        return None;
    }

    // Hitbox 3D em cápsula/esfera projetada à frente do atacante
    let (fwd_x, fwd_z) = attacker.forward_xz();
    let hit_x = attacker.x + fwd_x * (profile.range * 0.65);
    let hit_y = attacker.y + 1.0;
    let hit_z = attacker.z + fwd_z * (profile.range * 0.65);

    let dx = defender.x - hit_x;
    let dy = (defender.y + 1.0) - hit_y;
    let dz = defender.z - hit_z;
    let dist_sq = dx * dx + dy * dy + dz * dz;
    let max_r = profile.radius + 0.55;
    if dist_sq > max_r * max_r {
        return None;
    }

    attacker.hit_targets.push(defender.id);

    // 1. i-frames (Roll)
    if defender.is_invulnerable() {
        return Some(CombatEvent::Evaded {
            attacker: attacker.id,
            defender: defender.id,
        });
    }

    // Vetor normalizado do defensor para o atacante (checagem frontal)
    let to_att_x = attacker.x - defender.x;
    let to_att_z = attacker.z - defender.z;
    let len = (to_att_x * to_att_x + to_att_z * to_att_z)
        .sqrt()
        .max(1e-5);
    let (def_fx, def_fz) = defender.forward_xz();
    let facing_dot = (def_fx * (to_att_x / len)) + (def_fz * (to_att_z / len));

    // Direção de knockback (do atacante para o defensor)
    let kb_dx = -to_att_x / len;
    let kb_dz = -to_att_z / len;

    // 2. Parry frontal
    if defender.is_parry_active() && facing_dot > 0.35 {
        attacker.enter_state(ActionState::Parried);
        return Some(CombatEvent::Parried {
            attacker: attacker.id,
            defender: defender.id,
        });
    }

    // 3. Block frontal
    if defender.state == ActionState::Block && facing_dot > 0.25 {
        let reduction = game_data().default_shield().damage_reduction;
        let chip = ((profile.damage as f32) * (1.0 - reduction)).round() as i32;
        defender.hp = (defender.hp - chip).max(0);
        defender.stamina -= profile.stamina_guard_damage;
        defender.kb_vx = kb_dx * (profile.knockback * 0.5);
        defender.kb_vz = kb_dz * (profile.knockback * 0.5);
        if defender.stamina <= 0.0 {
            defender.stamina = 0.0;
            defender.enter_state(ActionState::GuardBreak);
            return Some(CombatEvent::GuardBroken {
                attacker: attacker.id,
                target: defender.id,
            });
        }
        return Some(CombatEvent::Blocked {
            attacker: attacker.id,
            target: defender.id,
            stamina_loss: profile.stamina_guard_damage as i32,
            chip_damage: chip,
        });
    }

    // 4. Hit direto (com multiplicador crítico se o alvo estiver Parried ou GuardBreak)
    let critical = matches!(defender.state, ActionState::Parried | ActionState::GuardBreak);
    let damage = if critical {
        ((profile.damage as f32) * game_data().weapons.critical_multiplier).round() as i32
    } else {
        profile.damage
    };

    defender.kb_vx = kb_dx * profile.knockback;
    defender.kb_vz = kb_dz * profile.knockback;
    defender.hp = (defender.hp - damage).max(0);

    if defender.hp == 0 {
        defender.enter_state(ActionState::Dead);
        return Some(CombatEvent::FighterDied {
            victim: defender.id,
            killer: attacker.id,
        });
    }
    defender.enter_state(ActionState::Hitstun);
    Some(CombatEvent::Hit {
        attacker: attacker.id,
        target: defender.id,
        damage,
        critical,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::InputCmd;
    use crate::SimulationWorld;
    use std::collections::BTreeMap;

    fn setup_duel() -> (Fighter, Fighter) {
        let a = Fighter::new(1, Some(1), 0.0, 0.0, 0.0, 0.0);
        let d = Fighter::new(2, Some(2), 0.0, 0.0, 1.5, std::f32::consts::PI);
        (a, d)
    }

    #[test]
    fn iframe_roll_beats_active_attack() {
        let (mut a, mut d) = setup_duel();
        let light = light_attack_data();
        a.enter_state(ActionState::AttackLight);
        a.state_tick = light.startup_ticks;
        d.enter_state(ActionState::Roll);
        d.state_tick = ROLL_IFRAME_START + 1;

        let ev = resolve_melee_exchange(&mut a, &mut d, light);
        assert_eq!(
            ev,
            Some(CombatEvent::Evaded {
                attacker: 1,
                defender: 2
            })
        );
        assert_eq!(d.hp, 100);
    }

    #[test]
    fn frontal_parry_staggers_attacker() {
        let (mut a, mut d) = setup_duel();
        let light = light_attack_data();
        let parry = game_data().default_shield().parry;
        a.enter_state(ActionState::AttackLight);
        a.state_tick = light.startup_ticks;
        d.enter_state(ActionState::Parry);
        d.state_tick = parry.startup_ticks;

        let ev = resolve_melee_exchange(&mut a, &mut d, light);
        assert_eq!(
            ev,
            Some(CombatEvent::Parried {
                attacker: 1,
                defender: 2
            })
        );
        assert_eq!(a.state, ActionState::Parried);
    }

    #[test]
    fn frontal_block_drains_stamina_and_triggers_guard_break() {
        let (mut a, mut d) = setup_duel();
        let heavy = heavy_attack_data();
        a.enter_state(ActionState::AttackHeavy);
        a.state_tick = heavy.startup_ticks;
        d.enter_state(ActionState::Block);
        d.stamina = 30.0;

        let ev = resolve_melee_exchange(&mut a, &mut d, heavy);
        assert_eq!(
            ev,
            Some(CombatEvent::GuardBroken {
                attacker: 1,
                target: 2
            })
        );
        assert_eq!(d.state, ActionState::GuardBreak);
    }

    #[test]
    fn same_attack_never_hits_same_target_twice() {
        let (mut a, mut d) = setup_duel();
        let light = light_attack_data();
        a.enter_state(ActionState::AttackLight);
        a.state_tick = light.startup_ticks;

        let first = resolve_melee_exchange(&mut a, &mut d, light);
        let second = resolve_melee_exchange(&mut a, &mut d, light);
        assert!(matches!(first, Some(CombatEvent::Hit { .. })));
        assert_eq!(second, None);
    }

    #[test]
    fn elevation_difference_prevents_false_hit() {
        let (mut a, mut d) = setup_duel();
        let light = light_attack_data();
        d.y = 3.4;
        a.enter_state(ActionState::AttackLight);
        a.state_tick = light.startup_ticks;

        let ev = resolve_melee_exchange(&mut a, &mut d, light);
        assert_eq!(ev, None);
    }

    #[test]
    fn backstab_bypasses_frontal_block_and_parry() {
        let light = light_attack_data();
        let parry = game_data().default_shield().parry;
        let mut a = Fighter::new(1, Some(1), 0.0, 0.0, 0.0, 0.0);
        // Defensor também olhando +Z (de costas para o atacante)
        let mut d = Fighter::new(2, Some(2), 0.0, 0.0, 1.5, 0.0);
        a.enter_state(ActionState::AttackLight);
        a.state_tick = light.startup_ticks;
        d.enter_state(ActionState::Parry);
        d.state_tick = parry.startup_ticks;

        let ev = resolve_melee_exchange(&mut a, &mut d, light);
        assert_eq!(
            ev,
            Some(CombatEvent::Hit {
                attacker: 1,
                target: 2,
                damage: 22,
                critical: false,
            })
        );
    }

    #[test]
    fn parried_or_guardbroken_target_takes_critical_damage() {
        let (mut a, mut d) = setup_duel();
        let light = light_attack_data();
        a.enter_state(ActionState::AttackLight);
        a.state_tick = light.startup_ticks;
        d.enter_state(ActionState::Parried);

        let ev = resolve_melee_exchange(&mut a, &mut d, light);
        assert_eq!(
            ev,
            Some(CombatEvent::Hit {
                attacker: 1,
                target: 2,
                damage: 33,
                critical: true,
            })
        );
    }

    #[test]
    fn buffered_light_attack_chains_into_attack_light_2() {
        let light = light_attack_data();
        let mut f = Fighter::new(1, None, 0.0, 0.0, 0.0, 0.0);
        f.queue_action(ActionInput::AttackLight);
        f.tick_fsm(false);
        assert_eq!(f.state, ActionState::AttackLight);

        let total = light.startup_ticks + light.active_ticks + light.recovery_ticks;
        let buffer_at = total - COMBO_CANCEL_TAIL_TICKS;
        for _ in 0..(buffer_at - 1) {
            f.tick_fsm(false);
        }
        f.queue_action(ActionInput::AttackLight);
        f.tick_fsm(false);
        assert_eq!(f.state, ActionState::AttackLight2);
    }

    #[test]
    fn airborne_fighter_cannot_roll_or_parry() {
        let mut f = Fighter::new(1, None, 0.0, 3.4, 0.0, 0.0);
        f.grounded = false;
        f.queue_action(ActionInput::Roll);
        f.tick_fsm(false);
        assert_eq!(f.state, ActionState::Airborne);
        assert_eq!(f.stamina, 100.0);
        f.queue_action(ActionInput::Parry);
        f.tick_fsm(false);
        assert_eq!(f.state, ActionState::Airborne);
        assert_eq!(f.stamina, 100.0);
    }

    #[test]
    fn roll_is_not_aborted_by_ungrounded_terrain_flicker() {
        let mut f = Fighter::new(1, None, 0.0, 0.0, 0.0, 0.0);
        f.queue_action(ActionInput::Roll);
        f.tick_fsm(true);
        assert_eq!(f.state, ActionState::Roll);
        f.grounded = false;
        f.tick_fsm(true);
        assert_eq!(f.state, ActionState::Roll);
    }

    #[test]
    fn attack_recovery_tail_allows_roll_cancel_like_ds3() {
        let light = light_attack_data();
        let mut f = Fighter::new(1, None, 0.0, 0.0, 0.0, 0.0);
        f.queue_action(ActionInput::AttackLight);
        f.tick_fsm(false);
        assert_eq!(f.state, ActionState::AttackLight);

        // No meio do startup/active não pode cancelar em roll
        f.queue_action(ActionInput::Roll);
        for _ in 0..8 {
            f.tick_fsm(false);
        }
        assert_eq!(f.state, ActionState::AttackLight);

        // Na cauda do recovery, o buffer de Roll dispara antes do término total
        let total = light.startup_ticks + light.active_ticks + light.recovery_ticks;
        let cancel_at = total - ROLL_CANCEL_TAIL_TICKS;
        while f.state == ActionState::AttackLight && f.state_tick + 1 < cancel_at {
            f.tick_fsm(false);
        }
        f.queue_action(ActionInput::Roll);
        f.tick_fsm(false);
        assert_eq!(f.state, ActionState::Roll);
    }

    #[test]
    fn dead_fighter_respawns_after_180_ticks() {
        let mut world = SimulationWorld::new();
        world.spawn_fighter(1, Some(1), -10.0, 0.2, 0.0, 1.57);
        {
            let f = world.fighters.get_mut(&1).unwrap();
            f.hp = 0;
            f.x = 3.0;
            f.enter_state(ActionState::Dead);
        }
        let empty: BTreeMap<PlayerId, InputCmd> = BTreeMap::new();
        for _ in 0..(RESPAWN_TICKS - 1) {
            world.step(&empty);
        }
        assert_eq!(world.fighters.get(&1).unwrap().state, ActionState::Dead);

        world.step(&empty);
        let f = world.fighters.get(&1).unwrap();
        assert_eq!(f.state, ActionState::Idle);
        assert_eq!(f.hp, 100);
        assert_eq!(f.stamina, 100.0);
        assert!((f.x - (-10.0)).abs() < 0.5);
    }
}
