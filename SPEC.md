# JackSouls — Especificação Técnica (Fase 1: MVP Seco + Arena Detalhada)

## 1. Visão Geral
**JackSouls** é um jogo de navegador 3D **low-poly** focado em combate estilo **Souls** (trocação pura), suportando modos **1v1, 2v2 e FFA** em salas autoritativas.

- **Escopo da Fase 1 ("Seco" + Mapa Detalhado):**
  - **Personagens:** apenas o **personagem base** (silhueta/rig low-poly único com 1 espada base + 1 escudo base). Customização completa de armaduras e builds entra na Fase 2.
  - **Arena (já detalhada desde a Fase 1):** arena dark fantasy low-poly com **pátio central plano, rampas íngremes, escadarias, plataformas elevadas, pilares/ruínas com cobertura, iluminação dramática e névoa**.
  - **Combate Núcleo:** movimentação 3D em terreno inclinado, *lock-on*, **ataque fraco**, **ataque pesado**, **bloqueio**, **parry**, **esquiva (roll com i-frames)**, **stamina** e estado **queda (`Airborne/Falling`)**.

## 2. Arquitetura (Monorepo)
```text
JackSouls/
├── Cargo.toml                 # Workspace Rust
├── package.json               # Workspace TS (pnpm)
├── pnpm-workspace.yaml
├── SPEC.md                    # Esta especificação
├── .agents/
│   ├── agents/                # Especialistas do Estúdio JackSouls (Nível 3)
│   └── skills/                # 3 Skills cirúrgicas locais do projeto
├── data/
│   ├── weapons.json           # Movesets, frames startup/active/recovery, alcance, stamina
│   └── arenas.json            # Metadados, spawns (1v1/2v2/FFA) e geometria de colisão
├── crates/
│   ├── core-sim/              # Rust PURO (sem I/O): FSM, rapier3d determinístico, combate, ts-rs
│   ├── wasm-client/           # Wrapper wasm-bindgen para predição 100% determinística no browser
│   └── server/                # Tokio + Axum + salas (1v1/2v2/FFA) + tick 60Hz + lag-comp
└── apps/
    └── web/                   # Vite + TypeScript + Three.js puro + HUD HTML/CSS
```

## 3. Regras de Ouro da Simulação e Combate (`core-sim`)
- **Tick Fixo:** `60 Hz` (`dt = 1/60s`). Broadcast de snapshots a `20–30 Hz`.
- **Física/Terreno:** `rapier3d` (`enhanced-determinism`) com `KinematicCharacterController` sobre `TriMesh` simplificada da arena (`autostep`, limite de inclinação de rampa, `snap_to_ground`).
- **Estados da FSM (`ActionState`):**
  `Idle`, `Move`, `Airborne`, `Roll`, `AttackLight`, `AttackHeavy`, `Block`, `Parry`, `Hitstun`, `GuardBreak`, `Parried`, `Dead`.
- **Fases de Golpe:** `startup` → `active` → `recovery`, com **input buffer** de 150 ms.
- **Ordem de Resolução de Impacto (imutável):**
  1. `i-frame` (`Roll`) → ignora o golpe.
  2. `Parry` (janela ativa + atacante frontal via *dot product*) → atacante entra em `Parried`.
  3. `Block` (atacante frontal via *dot product*) → desconta stamina (se zerar → `GuardBreak`) + dano residual.
  4. `Hit` → aplica dano, `Hitstun`, empurrão leve e emite evento discreto.
- **Deduplicação de Hit:** cada golpe possui `attack_instance_id` e lista de `hit_targets` para nunca acertar o mesmo alvo duas vezes no mesmo golpe.

## 4. Regras de Rede (`server` ↔ `apps/web`)
- **Salas genéricas:** `team_id = None` (FFA) ou `Some(team)` (1v1, 2v2, 3v3).
- **Transporte plugável:** trait `NetTransport`. Fase 1 usa **WebSocket binário (`axum` + `postcard`)**; upgrade futuro para **`wtransport` (WebTransport/QUIC)** sem alterar o combate.
- **Lag Compensation:** buffer circular de **500 ms** no servidor com **teto rígido de 150 ms** na avaliação de hits e *parry*.
- **Orçamentos de Performance:**
  - Servidor: **< 2 ms** por tick de simulação (60 Hz) por sala.
  - Cliente: **60+ FPS** estáveis, descarte explícito de recursos GPU (`.dispose()`).

## 5. Critérios de Aceite da Fase 1
1. `cargo test` passando 100% no `core-sim` (FSM, stamina, prioridade `Roll > Parry > Block > Hit`, rampas/degraus/quedas no `rapier3d`).
2. Servidor Rust rodando localmente com WebSocket binário e salas 1v1/FFA.
3. Cliente web Three.js renderizando a arena detalhada (planos, rampas íngremes, escadas, plataformas, pilares, iluminação dark fantasy e névoa) + personagem base seco controlável.
4. Duas abas do navegador conectadas na mesma sala trocando ataques fracos/pesados, bloqueando, dando *parry* e rolando com sincronização estável.
