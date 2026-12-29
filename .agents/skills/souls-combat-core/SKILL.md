---
name: souls-combat-core
description: Regras de design, FSM, física determinística com rapier3d e resolução de impacto para combate corpo-a-corpo Souls-like em terreno 3D irregular.
---

# Souls Combat Core (`crates/core-sim`)

## 1. Determinismo Absoluto
- Tick fixo em `60 Hz` (`DT = 1.0 / 60.0`).
- Zero I/O, zero `std::time::Instant`, zero RNG não-semeado.
- Usar `rapier3d` com feature `enhanced-determinism` e `KinematicCharacterController` (`autostep`, `max_slope_climb_angle`, `snap_to_ground`).

## 2. Máquina de Estados (FSM)
Estados válidos: `Idle`, `Move`, `Airborne`, `Roll`, `AttackLight`, `AttackHeavy`, `Block`, `Parry`, `Hitstun`, `GuardBreak`, `Parried`, `Dead`.
- Toda ação comprometida possui `startup_ticks`, `active_ticks` e `recovery_ticks`.
- **Input Buffer:** armazenar o último comando válido por até `9 ticks` (`150 ms`) para disparar no primeiro tick livre de recovery.
- **Airborne:** se perder contato com o chão (`!grounded`), entrar em `Airborne` e bloquear `Roll` e `Parry` até aterrissar.

## 3. Hierarquia de Resolução de Impacto
Ao detectar interseção da hitbox 3D de um golpe ativo (`attack_instance_id`) com a hurtbox de um alvo ainda não presente em `hit_targets`:
1. **`Roll` em `i-frame`:** golpe ignorado (emitir `Evaded`).
2. **`Parry` em janela ativa + frontal (`dot(defender_fwd, to_attacker) > 0.35`):** atacante entra em `Parried` (emitir `Parried`).
3. **`Block` ativo + frontal (`dot > 0.25`):** reduz dano conforme escudo e desconta stamina; se stamina zerar → `GuardBreak` (emitir `Blocked` / `GuardBroken`).
4. **Hit direto:** aplica dano, `Hitstun` e knockback 3D (emitir `Hit`).
5. Registrar `target_id` em `hit_targets` para impedir acertos duplicados.

## 4. Terreno Inclinado
- Projetar direção de movimento e `Roll` no plano da normal do chão quando `grounded`.
- Hitboxes 3D acompanham a posição `(x, y, z)` e `yaw` do atacante (nunca assumir `y = 0`).
