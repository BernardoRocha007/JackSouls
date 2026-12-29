use crate::protocol::{ActionInput, ActionState, CombatEvent, FighterSnapshot, FIXED_DT, PlayerId};

#[derive(Debug, Clone, Copy)]
pub struct AttackProfile {
    pub startup_ticks: u16,
    pub active_ticks: u16,
    pub recovery_ticks: u16,
    pub stamina_cost: f32,
    pub damage: i32,
    pub guard_stamina_damage: f32,
    pub range: f32,
    pub radius: f32,
}

pub const LIGHT_ATTACK: AttackProfile = AttackProfile {
    startup_ticks: 10,
    active_ticks: 6,
    recovery_ticks: 14,
    stamina_cost: 18.0,
    damage: 22,
    guard_stamina_damage: 24.0,
    range: 2.3,
    radius: 0.85,
};

pub const HEAVY_ATTACK: AttackProfile = AttackProfile {
    startup_ticks: 20,
    active_ticks: 8,
    recovery_ticks: 22,
    stamina_cost: 34.0,
    damage: 44,
    guard_stamina_damage: 52.0,
    range: 2.6,
    radius: 1.0,
};

pub const ROLL_TOTAL_TICKS: u16 = 28;
pub const ROLL_IFRAME_START: u16 = 2;
pub const ROLL_IFRAME_END: u16 = 16;
pub const ROLL_STAMINA_COST: f32 = 22.0;

pub const PARRY_STARTUP_TICKS: u16 = 6;
pub const PARRY_ACTIVE_TICKS: u16 = 10;
pub const PARRY_RECOVERY_TICKS: u16 = 20;
pub const PARRY_STAMINA_COST: f32 = 16.0;

pub const HITSTUN_TICKS: u16 = 16;
pub const GUARD_BREAK_TICKS: u16 = 45;
pub const PARRIED_TICKS: u16 = 60;
pub const INPUT_BUFFER_TICKS: u16 = 9; // 150 ms

#[derive(Debug, Clone)]
pub struct Fighter {
    pub id: PlayerId,
    pub team_id: Option<u8>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vy: f32,
    pub yaw: f32,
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
            hp: self.hp,
            max_hp: self.max_hp,
            stamina: self.stamina,
            max_stamina: self.max_stamina,
            state: self.state,
            state_tick: self.state_tick,
            grounded: self.grounded,
        }
    }

    pub fn is_invulnerable(&self) -> bool {
        self.state == ActionState::Roll
            && self.state_tick >= ROLL_IFRAME_START
            && self.state_tick <= ROLL_IFRAME_END
    }

    pub fn is_parry_active(&self) -> bool {
        self.state == ActionState::Parry
            && self.state_tick >= PARRY_STARTUP_TICKS
            && self.state_tick < PARRY_STARTUP_TICKS + PARRY_ACTIVE_TICKS
    }

    pub fn active_attack_profile(&self) -> Option<AttackProfile> {
        let profile = match self.state {
            ActionState::AttackLight => LIGHT_ATTACK,
            ActionState::AttackHeavy => HEAVY_ATTACK,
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
            return;
        }

        if let Some((act, ttl)) = self.buffered_action {
            if ttl <= 1 {
                self.buffered_action = None;
            } else {
                self.buffered_action = Some((act, ttl - 1));
            }
        }

        if !self.grounded && self.state != ActionState::Airborne {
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

        let finished = match self.state {
            ActionState::Roll => self.state_tick >= ROLL_TOTAL_TICKS,
            ActionState::AttackLight => {
                self.state_tick
                    >= LIGHT_ATTACK.startup_ticks
                        + LIGHT_ATTACK.active_ticks
                        + LIGHT_ATTACK.recovery_ticks
            }
            ActionState::AttackHeavy => {
                self.state_tick
                    >= HEAVY_ATTACK.startup_ticks
                        + HEAVY_ATTACK.active_ticks
                        + HEAVY_ATTACK.recovery_ticks
            }
            ActionState::Parry => {
                self.state_tick >= PARRY_STARTUP_TICKS + PARRY_ACTIVE_TICKS + PARRY_RECOVERY_TICKS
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
        match action {
            ActionInput::Roll if self.stamina >= ROLL_STAMINA_COST => {
                self.stamina -= ROLL_STAMINA_COST;
                self.enter_state(ActionState::Roll);
                true
            }
            ActionInput::AttackLight if self.stamina >= LIGHT_ATTACK.stamina_cost => {
                self.stamina -= LIGHT_ATTACK.stamina_cost;
                self.attack_instance_id = self.attack_instance_id.wrapping_add(1);
                self.hit_targets.clear();
                self.enter_state(ActionState::AttackLight);
                true
            }
            ActionInput::AttackHeavy if self.stamina >= HEAVY_ATTACK.stamina_cost => {
                self.stamina -= HEAVY_ATTACK.stamina_cost;
                self.attack_instance_id = self.attack_instance_id.wrapping_add(1);
                self.hit_targets.clear();
                self.enter_state(ActionState::AttackHeavy);
                true
            }
            ActionInput::Parry if self.stamina >= PARRY_STAMINA_COST => {
                self.stamina -= PARRY_STAMINA_COST;
                self.enter_state(ActionState::Parry);
                true
            }
            _ => false,
        }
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
    profile: AttackProfile,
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

    // Vetor normalizado do defensor para o atacante (para checar defesa frontal)
    let to_att_x = attacker.x - defender.x;
    let to_att_z = attacker.z - defender.z;
    let len = (to_att_x * to_att_x + to_att_z * to_att_z).sqrt().max(1e-5);
    let (def_fx, def_fz) = defender.forward_xz();
    let facing_dot = (def_fx * (to_att_x / len)) + (def_fz * (to_att_z / len));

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
        let chip = ((profile.damage as f32) * 0.15).round() as i32;
        defender.hp = (defender.hp - chip).max(0);
        defender.stamina -= profile.guard_stamina_damage;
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
            stamina_loss: profile.guard_stamina_damage as i32,
            chip_damage: chip,
        });
    }

    // 4. Hit direto
    defender.hp = (defender.hp - profile.damage).max(0);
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
        damage: profile.damage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_duel() -> (Fighter, Fighter) {
        // Atacante em z=0 olhando +Z (yaw=0); Defensor em z=1.5 olhando -Z (yaw=PI)
        let a = Fighter::new(1, Some(1), 0.0, 0.0, 0.0, 0.0);
        let d = Fighter::new(2, Some(2), 0.0, 0.0, 1.5, std::f32::consts::PI);
        (a, d)
    }

    #[test]
    fn iframe_roll_beats_active_attack() {
        let (mut a, mut d) = setup_duel();
        a.enter_state(ActionState::AttackLight);
        a.state_tick = LIGHT_ATTACK.startup_ticks;
        d.enter_state(ActionState::Roll);
        d.state_tick = ROLL_IFRAME_START + 1;

        let ev = resolve_melee_exchange(&mut a, &mut d, LIGHT_ATTACK);
        assert_eq!(ev, Some(CombatEvent::Evaded { attacker: 1, defender: 2 }));
        assert_eq!(d.hp, 100);
    }

    #[test]
    fn frontal_parry_staggers_attacker() {
        let (mut a, mut d) = setup_duel();
        a.enter_state(ActionState::AttackLight);
        a.state_tick = LIGHT_ATTACK.startup_ticks;
        d.enter_state(ActionState::Parry);
        d.state_tick = PARRY_STARTUP_TICKS;

        let ev = resolve_melee_exchange(&mut a, &mut d, LIGHT_ATTACK);
        assert_eq!(ev, Some(CombatEvent::Parried { attacker: 1, defender: 2 }));
        assert_eq!(a.state, ActionState::Parried);
    }

    #[test]
    fn frontal_block_drains_stamina_and_triggers_guard_break() {
        let (mut a, mut d) = setup_duel();
        a.enter_state(ActionState::AttackHeavy);
        a.state_tick = HEAVY_ATTACK.startup_ticks;
        d.enter_state(ActionState::Block);
        d.stamina = 30.0;

        let ev = resolve_melee_exchange(&mut a, &mut d, HEAVY_ATTACK);
        assert_eq!(ev, Some(CombatEvent::GuardBroken { attacker: 1, target: 2 }));
        assert_eq!(d.state, ActionState::GuardBreak);
    }

    #[test]
    fn same_attack_never_hits_same_target_twice() {
        let (mut a, mut d) = setup_duel();
        a.enter_state(ActionState::AttackLight);
        a.state_tick = LIGHT_ATTACK.startup_ticks;

        let first = resolve_melee_exchange(&mut a, &mut d, LIGHT_ATTACK);
        let second = resolve_melee_exchange(&mut a, &mut d, LIGHT_ATTACK);
        assert!(matches!(first, Some(CombatEvent::Hit { .. })));
        assert_eq!(second, None);
    }

    #[test]
    fn elevation_difference_prevents_false_hit() {
        let (mut a, mut d) = setup_duel();
        d.y = 3.4; // Defensor em plataforma elevada
        a.enter_state(ActionState::AttackLight);
        a.state_tick = LIGHT_ATTACK.startup_ticks;

        let ev = resolve_melee_exchange(&mut a, &mut d, LIGHT_ATTACK);
        assert_eq!(ev, None);
    }
}
