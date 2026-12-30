# JackSouls MVP (Fase 1: Combate Seco + Arena Detalhada Online) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> **Nota para Modelo Executor (Economia de Tokens):** Este plano foi desenhado para execução determinística e direta, sem adivinhação. Siga **exatamente** as versões pinadas, caminhos de arquivo, assinaturas de tipos/funções, constantes numéricas e comandos de teste especificados abaixo. **Não invente abstrações extras, não adicione frameworks de UI (React/Vue) e não pule os passos de teste (TDD).**

**Goal:** Entregar o vertical slice multiplayer completo do **JackSouls** (1v1, 2v2 e FFA) no navegador com servidor autoritativo em Rust a 60 Hz, predição/reconciliação determinística via WebAssembly, combate Souls seco (ataque fraco combo, ataque pesado, bloqueio, parry, roll com i-frames, stamina e queda) e a arena low-poly dark fantasy detalhada **"Ruínas da Fenda"** (pátio plano, rampas íngremes, escadarias, plataformas elevadas, desníveis, pilares e braseiros).

**Architecture:** Monorepo híbrido onde `crates/core-sim` (Rust puro, zero I/O, `rapier3d` determinístico) é a única fonte de verdade da física 3D e da Máquina de Estados Finita (FSM) de combate, consumindo `data/arenas.json` e `data/weapons.json`. `crates/core-sim` é compilado nativamente em `crates/server` (Tokio + Axum + WebSocket binário `postcard` + lag compensation com teto de 150 ms) e compilado para WebAssembly em `crates/wasm-client` (que executa codec binário + client-side prediction + server reconciliation para o frontend `apps/web` em TypeScript + Three.js puro + HUD HTML/CSS).

**Tech Stack:** Rust (`edition = "2021"`), `rapier3d = "=0.22.0"` (`enhanced-determinism`), `nalgebra = "0.33"`, `serde = "1.0"`, `serde_json = "1.0"`, `postcard = "1.1"`, `tokio = "1"`, `axum = "0.8"` (`ws`), `wasm-bindgen = "0.2"`, `wasm-pack`, Node.js + `pnpm`, TypeScript `5.8`, Vite `6.2`, Three.js `0.175`.

**Spec:** `/home/dtgi/Projetos/JackSouls/SPEC.md`

**Repository:** `https://github.com/BernardoRocha007/JackSouls.git`

## Execution Progress Tracker (Resume Point)

- **Last Completed Task:** Task 9 + **Hollow Base Rigado com 23 animações Mixamo (`hollow_rigged.glb`, `2.4 MB`) integrado com `AnimationMixer`, `SkeletonUtils` e sockets `RightHand`/`LeftHand`**
- **Next Action:** Testar no navegador (`F` alterna Espada+Escudo vs. 2 Mãos sem escudo), ajustar rotação fina da espada/escudo se necessário ao vivo, e iniciar **Fase 2** (armas/armaduras modulares e tela de builds).
- **Verified Evidence (2026-12-29):**
  - `cargo test --workspace --release`: **21/21 passed** (`core-sim`: 16/16 em `0.16s`; `server` unit + benchmark 8 lutadores `< 2ms`: 3/3 em `0.11s`; `server` E2E 2 clientes WebSocket + `/health`: 1/1 em `0.08s`; `wasm-client` reconcile: 1/1 em `0.00s`).
  - `pnpm --filter @jacksouls/web build:wasm`: `jacksouls_wasm_client_bg.wasm` gerado com **`604 KB`** (`wasm-opt` ativo).
  - `pnpm --filter @jacksouls/web test`: **4/4 passed** (`RemoteInterpolator.test.ts` 2/2, `arenaParity.test.ts` 2/2).
  - `pnpm --filter @jacksouls/web build`: `tsc --noEmit` limpo + `vite build` em `1.47s`.
- **Rulings Logged:**
  - `rapier3d = "=0.22.0"`: `ColliderBuilder::trimesh()` retorna `ColliderBuilder` direto (sem `Result`).
  - `data/arenas.json`: spawns de `2v2` ordenados alternadamente (`team: 1, 2, 1, 2`) para balanceamento imediato quando 2 jogadores entram.
  - `crates/server/src/room.rs`: assertion de benchmark `< 2000 µs` aplicada em `--release` (`25000 µs` em debug sem otimização).
  - `crates/server/src/lib.rs`: `build_app()` extraído para permitir teste E2E em porta efêmera `127.0.0.1:0`.
  - `apps/web/src/net/NetSession.ts`: carregamento dinâmico tipado de `../wasm-pkg/` para `tsc --noEmit` funcionar antes de `build:wasm`.
- **Status per Task:**
  - [x] Task 1: Toolchain Rust/WASM/Node & Sanity Check do Workspace
  - [x] Task 2: Catálogo Unificado de Dados (`arenas.json` & `weapons.json`) + Anti-Cheat Input Sanitizer
  - [x] Task 3: Física Determinística Guiada por Dados
  - [x] Task 4: Combate Souls Completo & Determinismo
  - [x] Task 5: Cliente WASM Determinístico (Codec, Predição & Reconciliação)
  - [x] Task 6: Servidor Autoritativo Multi-Sala & Lag Compensation
  - [x] Task 7: Arena Detalhada & Atmosfera Procedural Dark Fantasy
  - [x] Task 8: Cliente 3D Multiplayer, Câmera Lock-On & VFX
  - [x] Task 9: Auditoria Final E2E & Gate do Sentinel

---

## Global Constraints

1. **Zero Duplicação de Geometria/Regras:** `data/arenas.json` e `data/weapons.json` são lidos por `crates/core-sim` via `include_str!` (parseados 1 vez em memória via `OnceLock`) e importados diretamente por `apps/web` via JSON module. Nunca duplique coordenadas de plataformas/rampas em arrays separados.
2. **Determinismo Estrito em `crates/core-sim`:** Proibido usar `std::time::Instant`, `HashMap` com iteração não-ordenada (usar sempre `BTreeMap<PlayerId, ...>`), threads, rede ou disco dentro de `core-sim`. `FIXED_DT = 1.0 / 60.0` (`60 Hz`).
3. **Versões Pinadas de Física (Anti-Breaking-Change):** Usar obrigatoriamente `edition = "2021"` e `rapier3d = { version = "=0.22.0", features = ["enhanced-determinism"] }` com `nalgebra = "=0.33.2"` em `Cargo.toml` para garantir compatibilidade exata com `QueryPipeline` e `KinematicCharacterController`.
4. **Hierarquia Imutável de Resolução de Impacto:** `1. Roll (i-frames)` > `2. Parry (janela ativa + dot frontal > 0.35)` > `3. Block (dot frontal > 0.25)` > `4. Hit direto`. Cada golpe tem `attack_instance_id: u32` e `hit_targets: Vec<PlayerId>` impedindo multi-hit no mesmo alvo.
5. **Teto Rígido de Lag Compensation:** Buffer circular de histórico no servidor = `30 ticks` (`500 ms`); compensação máxima permitida = `9 ticks` (`150 ms`). Nunca retroceder mais que `9 ticks`.
6. **Orçamentos Mandatórios de Performance:**
   - **Servidor (`crates/server`):** tempo de execução de `room.tick()` médio `< 0.5 ms` e P99 `< 2.0 ms` para 8 lutadores simultâneos; zero I/O bloqueante no loop de 60 Hz.
   - **Cliente (`apps/web`):** `60+ FPS`, `< 40 draw calls` na arena completa (usando `THREE.InstancedMesh` para detalhes repetidos), *dirty checking* no DOM do HUD e `.dispose()` explícito em toda geometria/material/textura descartável.
7. **Codec Único via WASM:** O TypeScript **não** implementa parser manual de `postcard`. Os `Uint8Array` recebidos/enviados pelo WebSocket passam pelas funções exportadas de `crates/wasm-client`, eliminando bugs de serialização binária entre Rust e TS.

---

## Review Focus (Os 5 Modos de Falha Críticos Cobertos nos Testes)

1. **Input malicioso / NaN / vetor de movimento `> 1.0` (Speedhack):** Um cliente envia `move_x = f32::NAN`, `f32::INFINITY` ou `move_x = 999.0`. Comportamento exigido: `sanitize_input()` zera `NaN/Inf`, normaliza `(move_x, move_z)` para comprimento `<= 1.0` e normaliza `yaw` para `[-PI, PI]` antes da simulação (testado na **Task 2**).
2. **Ataque ou Parry pelas costas (Bypass de defesa direcional):** Atacante posicionado atrás do defensor que está segurando `Block` ou em `Parry` ativo. Comportamento exigido: `facing_dot <= 0.25` (Block) / `<= 0.35` (Parry) falha a defesa e aplica `Hit` cheio (testado na **Task 4**).
3. **Rampa vs. Escada vs. Queda de Plataforma (Desníveis 3D):** Jogador corre para fora de uma plataforma elevada (`y = 3.4m`) tentando dar `Roll` ou `Parry` no ar. Comportamento exigido: perde `grounded`, entra imediatamente em `ActionState::Airborne`, ignora inputs de `Roll`/`Parry`/`Attack` até tocar o chão e não acerta alvos em `y = 0.0m` durante o início da queda (testado nas **Tasks 3 e 4**).
4. **Abuso de Ping Alto (`RTT = 600 ms`) no Lag Compensation:** Cliente envia input atrasado tentando acertar onde o alvo estava há 600 ms. Comportamento exigido: `compute_rewind_ticks(600)` sofre clamp rígido em `MAX_LAG_COMP_TICKS` (`9 ticks` = `150 ms`) (testado na **Task 6**).
5. **Dessincronia de Reconciliação no Cliente WASM:** Servidor corrige a posição do jogador local (ex.: levou `Hitstun` no tick `100` enquanto o cliente já tinha predito até o tick `104`). Comportamento exigido: `PredictedClient::reconcile_server_snapshot` restaura o estado autoritativo do tick `100` e re-aplica apenas os inputs locais pendentes `seq > ack_seq`, descartando inputs antigos sem duplicar gasto de stamina (testado na **Task 5**).

---

## Mapa Completo de Arquivos e Responsabilidades (Estúdio de Agentes)

### Governança (Já criados — manter intactos)
- `/home/dtgi/Projetos/JackSouls/SPEC.md` — Especificação mestre.
- `/home/dtgi/Projetos/JackSouls/.agents/agents/{README,kinetix,forge,monolith,chroma,vektor}.md` — Definições dos especialistas Nível 3.
- `/home/dtgi/Projetos/JackSouls/.agents/skills/{souls-combat-core,rust-authoritative-netcode,web3d-lowpoly-client}/SKILL.md` — Skills cirúrgicas locais.

### Dados Compartilhados (Dono: **Monolith** & **Kinetix**)
- `Modify: data/arenas.json` — Adicionar muretas baixas de cobertura (`lowWalls`), arcos em ruína (`arches`) e fosso/desnível tático para enriquecer a arena **"Ruínas da Fenda"**.
- `Modify: data/weapons.json` — Incluir `light2` (2º golpe do combo leve) e `criticalMultiplier` (`1.5`).

### Camada Rust Core & WASM (Dono: **Kinetix**)
- `Modify: Cargo.toml` — Fixar `edition = "2021"`, `rapier3d = "=0.22.0"`, `nalgebra = "=0.33.2"`.
- `Modify: crates/core-sim/Cargo.toml` — Adicionar `serde_json.workspace = true`.
- `Create: crates/core-sim/src/data.rs` — Structs `ArenaSpec`, `WeaponsCatalog` carregadas via `include_str!` + `OnceLock`.
- `Modify: crates/core-sim/src/protocol.rs` — Adicionar `MatchMode` (`Duel1v1`, `Team2v2`, `FreeForAll`), `ActionState::AttackLight2`, `client_tick: u64` em `InputCmd`, `sanitize()` para anti-cheat/NaN.
- `Modify: crates/core-sim/src/physics.rs` — Construir todos os colisores dinamicamente de `ArenaSpec` (plataformas, rampas `TriMesh`, pilares, muretas baixas e 16 paredes perimetrais) + testes de rampa/parede/queda.
- `Modify: crates/core-sim/src/combat.rs` — Combo `AttackLight -> AttackLight2`, janela de tracking (4 ticks), multiplicador crítico `1.5x` em `Parried`/`GuardBreak`, knockback com decaimento, timer de respawn (`180 ticks`).
- `Modify: crates/core-sim/src/lib.rs` — `SimulationWorld::from_mode(MatchMode)`, aplicação do knockback via `physics.move_fighter`, respawn nos spawns do modo e `restore_from_snapshot(&StateSnapshot)`.
- `Modify: crates/wasm-client/Cargo.toml` & `crates/wasm-client/src/lib.rs` — Codec binário JS↔Rust (`serde-wasm-bindgen` / `js_sys::Float32Array`), fila `pending_inputs` e `reconcile_snapshot(bytes) -> JsValue`.

### Camada Servidor Autoritativo (Dono: **Forge**)
- `Create: crates/server/src/transport.rs` — Trait `NetTransport` desacoplando o loop da sala do WebSocket.
- `Create: crates/server/src/lag_comp.rs` — `HistoryBuffer` circular (`30 ticks`), `compute_rewind_ticks(rtt_ms) -> u64` (clamp `<= 9`) e verificação histórica de janela de parry/hit.
- `Create: crates/server/src/room.rs` — `MatchRoom` multi-modo (`1v1`, `2v2`, `FFA`), atribuição automática de `team_id`, instrumentação de latência por tick (`avg_tick_us`, `max_tick_us`).
- `Modify: crates/server/src/main.rs` — Roteador multi-sala (`/ws?room=duel&mode=1v1`, `/ws?room=arena&mode=ffa`, `/ws?room=team&mode=2v2`) + rota `GET /health` com telemetria JSON de latência.

### Camada Cliente Web 3D (Donos: **Monolith**, **Chroma** e **Vektor**)
- `Modify: apps/web/package.json` — Scripts `build:wasm`, `dev`, `build`, `typecheck`, `test` (`vitest`).
- `Create: apps/web/vite.config.ts` — Configuração Vite com suporte a top-level await / WASM e proxy `/ws` → `ws://localhost:4000`.
- `Modify: apps/web/src/engine/materials/darkFantasyPalette.ts` (**Chroma**) — Texturas procedurais low-poly em `CanvasTexture` (`stone`, `ashTiles`, `iron`), *flicker* de braseiros, partículas de cinzas (`AshParticles`) e `.dispose()` completo.
- `Modify: apps/web/src/engine/arena/buildRuinasDaFenda.ts` (**Monolith**) — Construção 100% guiada por `data/arenas.json` + detalhes arquitetônicos (`InstancedMesh` para ladrilhos, merlões, arcos góticos quebrados e muretas táticas).
- `Modify: apps/web/src/engine/character/BaseFighterRig.ts` (**Vektor**) — Articulação completa (pernas, torso, braços, espada com arco de swing ativo, escudo), cues visuais de *i-frame*, *parry*, *hitstun*, *guard break* e barra de vida inimiga.
- `Create: apps/web/src/engine/camera/ThirdPersonCamera.ts` (**Vektor**) — Controle de mouse (`PointerLock`), *lock-on* inteligente por distância/ângulo e anti-clipping no chão/rampas.
- `Create: apps/web/src/engine/vfx/CombatFeedback.ts` (**Chroma** + **Vektor**) — *Hitstop* (`55 ms` / `95 ms`), *camera shake* e explosão reciclada de faíscas (`Hit` vermelho-brasa, `Block` faísca fria, `Parry` clarão dourado).
- `Create: apps/web/src/net/RemoteInterpolator.ts` (**Vektor**) — Buffer temporal de `100 ms` para interpolar posição e `shortAngleLerp` de `yaw` dos lutadores remotos (testado com Vitest).
- `Create: apps/web/src/net/NetSession.ts` (**Vektor**) — Integração WebSocket binário + `wasm-client` (`PredictedClient`), reconexão, troca de modo (`1v1` / `2v2` / `FFA`) e fallback de treino offline com bot reativo.
- `Modify: apps/web/index.html`, `apps/web/src/styles.css`, `apps/web/src/main.ts` (**Vektor**) — Seletor de sala/modo, indicador de Ping/FPS/Tick, banner de eventos Souls (*"PARRIED"*, *"GUARD BROKEN"*, *"YOU DIED"*) e loop principal limpo.

---

### Task 1: Toolchain Rust/WASM/Node & Sanity Check do Workspace

**Owner Agent:** Game Tech Lead **"Nexus"**
**Skills:** `verification-before-completion`

**Files:**
- Modify: `/home/dtgi/Projetos/JackSouls/Cargo.toml`
- Modify: `/home/dtgi/Projetos/JackSouls/crates/core-sim/Cargo.toml`
- Modify: `/home/dtgi/Projetos/JackSouls/apps/web/package.json`
- Create: `/home/dtgi/Projetos/JackSouls/apps/web/vite.config.ts`

**Interfaces:**
- Produces: Workspace Rust compilável (`cargo test --workspace`), target `wasm32-unknown-unknown` + `wasm-pack` prontos, e workspace `pnpm` com `vitest` instalado.

- [ ] **Step 1: Verificar/Instalar toolchain Rust + `wasm32-unknown-unknown` + `wasm-pack`**

Run (fora do sandbox caso precise de rede/acesso a `/home/dtgi/Projetos/JackSouls`):
```bash
export PATH="$HOME/.cargo/bin:$PATH"
rustc --version && cargo --version
```
Se `rustc` não existir no host, instalar via:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
source "$HOME/.cargo/env"
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```
Expected: `rustc 1.8x+`, `cargo 1.8x+` e `wasm-pack 0.13+` disponíveis.

- [ ] **Step 2: Pinagem exata de versões no `Cargo.toml` raiz e `crates/core-sim/Cargo.toml`**

Atualizar `/home/dtgi/Projetos/JackSouls/Cargo.toml` para:
```toml
[workspace]
resolver = "2"
members = [
    "crates/core-sim",
    "crates/wasm-client",
    "crates/server",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"

[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
postcard = { version = "1.1", features = ["alloc"] }
rapier3d = { version = "=0.22.0", features = ["enhanced-determinism"] }
nalgebra = "=0.33.2"
```
E adicionar `serde_json.workspace = true` em `[dependencies]` de `/home/dtgi/Projetos/JackSouls/crates/core-sim/Cargo.toml` (removendo `ts-rs` não utilizado, já que o codec passa 100% pelo `wasm-client`).

- [ ] **Step 3: Configurar `vite.config.ts` e adicionar `vitest` em `apps/web/package.json`**

Em `/home/dtgi/Projetos/JackSouls/apps/web/package.json`, adicionar `"vitest": "^3.0.8"` em `devDependencies` e os scripts:
```json
{
  "scripts": {
    "build:wasm": "wasm-pack build ../../crates/wasm-client --target web --release --out-dir ../../apps/web/src/wasm-pkg",
    "dev": "vite",
    "build": "tsc --noEmit && vite build",
    "typecheck": "tsc --noEmit",
    "test": "vitest run"
  }
}
```
Criar `/home/dtgi/Projetos/JackSouls/apps/web/vite.config.ts`:
```ts
import { defineConfig } from 'vite';

export default defineConfig({
  server: {
    port: 5173,
    fs: {
      allow: ['../..'],
    },
    proxy: {
      '/ws': {
        target: 'ws://127.0.0.1:4000',
        ws: true,
      },
      '/health': {
        target: 'http://127.0.0.1:4000',
      },
    },
  },
  build: {
    target: 'es2022',
  },
});
```

- [ ] **Step 4: Validar compilação inicial Rust + instalação `pnpm`**

Run:
```bash
cd /home/dtgi/Projetos/JackSouls && pnpm install && cargo test -p jacksouls-core-sim
```
Expected: `pnpm install` conclui sem erros e os 5 testes iniciais de `jacksouls-core-sim` passam (`test result: ok. 5 passed; 0 failed`).

- [ ] **Step 5: Inicializar Git e fazer o commit de fundação**

```bash
cd /home/dtgi/Projetos/JackSouls
git init
git add .
git commit -m "chore: bootstrap JackSouls monorepo, agent studio, and pinned toolchains"
```

---

### Task 2: Catálogo Unificado de Dados (`arenas.json` & `weapons.json`) + Anti-Cheat Input Sanitizer

**Owner Agents:** **Monolith** (dados da arena) + **Kinetix** (`data.rs` e `protocol.rs`)
**Skills:** `souls-combat-core`, `test-driven-development`

**Files:**
- Modify: `/home/dtgi/Projetos/JackSouls/data/arenas.json`
- Modify: `/home/dtgi/Projetos/JackSouls/data/weapons.json`
- Create: `/home/dtgi/Projetos/JackSouls/crates/core-sim/src/data.rs`
- Modify: `/home/dtgi/Projetos/JackSouls/crates/core-sim/src/protocol.rs`
- Modify: `/home/dtgi/Projetos/JackSouls/crates/core-sim/src/lib.rs`

**Interfaces:**
- Produces:
  - `data::game_data() -> &'static GameData` (`ArenaSpec` com `platforms`, `ramps`, `pillars`, `low_walls`, `arches`, `braziers`, `spawns`; `WeaponsCatalog` com `light`, `light2`, `heavy`, `critical_multiplier`, `shield`).
  - `protocol::MatchMode` (`Duel1v1`, `Team2v2`, `FreeForAll`).
  - `protocol::ActionState::AttackLight2`.
  - `InputCmd::sanitize(&self) -> InputCmd` (zera `NaN/Inf`, normaliza vetor `(move_x, move_z)` para magnitude `<= 1.0`, envolve `yaw` em `[-PI, PI]`).

- [ ] **Step 1: Escrever testes falhando para `game_data()` e `InputCmd::sanitize()`**

Adicionar módulo `#[cfg(test)]` ao final de `crates/core-sim/src/protocol.rs` e em `crates/core-sim/src/data.rs`:
```rust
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

#[test]
fn arena_and_weapons_json_parse_cleanly() {
    let gd = crate::data::game_data();
    assert_eq!(gd.arena.id, "ruinas_da_fenda");
    assert!(gd.arena.platforms.len() >= 6);
    assert!(gd.arena.ramps.len() >= 5);
    assert!(!gd.arena.low_walls.is_empty());
    assert!(gd.weapons.critical_multiplier >= 1.5);
}
```

- [ ] **Step 2: Rodar `cargo test -p jacksouls-core-sim` para confirmar falha (RED)**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-core-sim`
Expected: FAIL de compilação (`crate::data` e `client_tick` / `sanitize` ainda não existem).

- [ ] **Step 3: Enriquecer `data/arenas.json` e `data/weapons.json`**

1. Em `/home/dtgi/Projetos/JackSouls/data/weapons.json`, adicionar `"criticalMultiplier": 1.5` na raiz e o bloco `"light2"` em `"iron_longsword"`:
   - `"light2"`: `{ "startupTicks": 8, "activeTicks": 6, "recoveryTicks": 16, "staminaCost": 16, "damage": 25, "staminaGuardDamage": 26, "range": 2.35, "radius": 0.9, "knockback": 3.0 }`.
2. Em `/home/dtgi/Projetos/JackSouls/data/arenas.json`, adicionar:
   - `"wallSegments": 16`, `"wallRadius": 27.5`, `"wallThickness": 1.6`, `"wallBaseHeight": 5.0`
   - `"lowWalls"` (4 muretas quebradas táticas no pátio oferecendo cobertura e quebra de linha reta):
     - `{ "id": "cover_nw", "pos": [-6.2, 0.55, -3.2], "size": [3.2, 1.1, 0.7], "yaw": 0.45 }`
     - `{ "id": "cover_se", "pos": [6.2, 0.55, 3.2], "size": [3.2, 1.1, 0.7], "yaw": 0.45 }`
     - `{ "id": "balustrade_north_l", "pos": [-8.2, 3.95, -14.3], "size": [2.2, 1.1, 0.6], "yaw": 0.0 }`
     - `{ "id": "balustrade_north_r", "pos": [8.2, 3.95, -14.3], "size": [2.2, 1.1, 0.6], "yaw": 0.0 }`
     *(Nota de Level Design: o vão central entre `x = -2.8` e `x = 2.8` em `z = -14.0` do Santuário Norte fica intencionalmente **aberto sem parapeito**, criando um **desnível de queda de 3.4m** direto para o pátio central!)*
   - `"arches"` (decoração visual de arcos góticos no Santuário Norte e Terraço Sul):
     - `{ "pos": [0, 3.4, -22.2], "width": 7.5, "height": 6.2, "yaw": 0.0 }`
     - `{ "pos": [0, 2.2, 22.0], "width": 6.4, "height": 5.2, "yaw": 0.0 }`

- [ ] **Step 4: Implementar `crates/core-sim/src/data.rs` e atualizar `protocol.rs`**

- Em `data.rs`: usar `std::sync::OnceLock<GameData>` parseando `include_str!("../../../data/arenas.json")` e `include_str!("../../../data/weapons.json")` com `#[derive(Deserialize)]` (`#[serde(rename_all = "camelCase")]`).
- Em `protocol.rs`:
  - Adicionar `pub enum MatchMode { Duel1v1, Team2v2, FreeForAll }`.
  - Adicionar `AttackLight2` em `ActionState`.
  - Adicionar `pub client_tick: u64` em `InputCmd` e substituir `ClientMessage::JoinRoom` por `JoinRoom { room_id: String, mode: MatchMode }`.
  - Em `StateSnapshot`, substituir `pub ack_seq: u32` por `pub acks: Vec<(PlayerId, u32)>` (permite ao servidor serializar o snapshot **uma única vez** por broadcast para todos os jogadores da sala, enquanto cada cliente lê o seu próprio `ack_seq`!).
  - Em `FighterSnapshot`, incluir `pub kb_vx: f32` e `pub kb_vz: f32`.
  - Implementar `InputCmd::sanitize(&self) -> Self`.

- [ ] **Step 5: Rodar `cargo test -p jacksouls-core-sim` para confirmar verde (GREEN) e commitar**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-core-sim`
Expected: PASS em todos os testes.
```bash
git add data/ crates/
git commit -m "feat(core-sim): unify arena/weapon JSON catalog and add input sanitizer"
```

---

### Task 3: Física Determinística Guiada por Dados (Rampas, Degraus, Muretas, Muralha e Quedas)

**Owner Agents:** **Kinetix** + **Monolith**
**Skills:** `souls-combat-core`, `test-driven-development`

**Files:**
- Modify: `/home/dtgi/Projetos/JackSouls/crates/core-sim/src/physics.rs`

**Interfaces:**
- Consumes: `crate::data::{ArenaSpec, game_data}`
- Produces: `ArenaPhysics::from_spec(spec: &ArenaSpec) -> Self` e `ArenaPhysics::new_ruinas_da_fenda() -> Self`.

- [ ] **Step 1: Escrever 4 testes TDD de física espacial em `crates/core-sim/src/physics.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::FIXED_DT;

    #[test]
    fn climbs_north_steep_ramp_to_sanctuary_top() {
        let phys = ArenaPhysics::new_ruinas_da_fenda();
        let (mut x, mut y, mut z) = (-5.5_f32, 0.0_f32, -9.0_f32);
        let mut grounded = true;
        for _ in 0..180 {
            let dy = if grounded { -1.5 * FIXED_DT } else { -10.0 * FIXED_DT };
            (x, y, z, grounded) = phys.move_fighter(x, y, z, 0.0, dy, -5.4 * FIXED_DT, FIXED_DT);
        }
        assert!(y > 3.3, "expected fighter at sanctuary elevation 3.4, got y={y}");
        assert!(grounded);
    }

    #[test]
    fn stepping_off_north_ledge_triggers_freefall_then_lands() {
        let phys = ArenaPhysics::new_ruinas_da_fenda();
        // Vão central aberto do Santuário Norte (x=0, z=-14.0 -> cai para y=0)
        let (mut x, mut y, mut z) = (0.0_f32, 3.4_f32, -14.2_f32);
        let mut grounded;
        let mut saw_airborne = false;
        let mut vy = 0.0_f32;
        for _ in 0..120 {
            let (_, ny, nz, g) = phys.move_fighter(x, y, z, 0.0, vy * FIXED_DT, 4.0 * FIXED_DT, FIXED_DT);
            if !g {
                saw_airborne = true;
                vy = (vy - 22.0 * FIXED_DT).max(-28.0);
            } else {
                vy = -1.5;
            }
            y = ny;
            z = nz;
            grounded = g;
            if saw_airborne && grounded && y < 0.5 {
                break;
            }
        }
        assert!(saw_airborne, "fighter must become airborne when dropping off ledge");
        assert!(y < 0.5, "fighter must land on central courtyard, got y={y}");
    }

    #[test]
    fn perimeter_wall_blocks_escaping_arena() {
        let phys = ArenaPhysics::new_ruinas_da_fenda();
        let (mut x, mut y, mut z) = (24.0_f32, 0.0_f32, 0.0_f32);
        for _ in 0..120 {
            (x, y, z, _) = phys.move_fighter(x, y, z, 8.0 * FIXED_DT, -1.5 * FIXED_DT, 0.0, FIXED_DT);
        }
        let dist = (x * x + z * z).sqrt();
        assert!(dist < 27.5, "fighter escaped perimeter wall: dist={dist}");
    }
}
```

- [ ] **Step 2: Rodar `cargo test -p jacksouls-core-sim physics` (verificar comportamento/falha da muralha ausente)**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-core-sim physics`
Expected: `perimeter_wall_blocks_escaping_arena` FALHA (atualmente não há colisores da muralha perimetral nem das `low_walls` em `physics.rs`).

- [ ] **Step 3: Refatorar `ArenaPhysics::from_spec(spec: &ArenaSpec)` em `physics.rs`**

Substituir todos os arrays fixos em `physics.rs` pela iteração sobre `game_data().arena`:
1. `spec.platforms` → `ColliderBuilder::cuboid(size[0]*0.5, size[1]*0.5, size[2]*0.5).translation(...)`.
2. `spec.ramps` → `build_ramp_trimesh(r.start, r.end, r.width)` (escadas visuais continuam sendo rampas `TriMesh` suaves na física!).
3. `spec.pillars` → `ColliderBuilder::cylinder(height*0.5, radius).translation(...)`.
4. `spec.low_walls` → `ColliderBuilder::cuboid(size[0]*0.5, size[1]*0.5, size[2]*0.5).position(Isometry3::new(vector![pos[0], pos[1], pos[2]], vector![0.0, yaw, 0.0]))`.
5. Muralha perimetral (`0..spec.wall_segments`): `angle = i * TAU / N`, `ColliderBuilder::cuboid(4.8, 4.0, spec.wall_thickness * 0.5).position(Isometry3::new(vector![angle.sin() * spec.wall_radius, 4.0, angle.cos() * spec.wall_radius], vector![0.0, angle, 0.0]))`.

- [ ] **Step 4: Rodar `cargo test -p jacksouls-core-sim` e confirmar 100% verde**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-core-sim`
Expected: PASS em todos os testes de física e protocolo.

- [ ] **Step 5: Commit**

```bash
git add crates/core-sim/src/physics.rs
git commit -m "feat(physics): build deterministic Rapier colliders from ArenaSpec including walls and ledges"
```

---

### Task 4: Combate Souls Completo (Combo Leve, Tracking Window, Crítico de Riposte, Knockback Físico, Respawn & Modos)

**Owner Agent:** **Kinetix**
**Skills:** `souls-combat-core`, `test-driven-development`

**Files:**
- Modify: `/home/dtgi/Projetos/JackSouls/crates/core-sim/src/combat.rs`
- Modify: `/home/dtgi/Projetos/JackSouls/crates/core-sim/src/lib.rs`

**Interfaces:**
- Consumes: `game_data().weapons`, `ArenaPhysics`, `MatchMode`
- Produces:
  - Combo `AttackLight` → `AttackLight2` quando `AttackLight` está em `recovery` e `buffered_action == Some(ActionInput::AttackLight)`.
  - Tracking nos primeiros `4 ticks` do `startup` (depois `yaw` fica travado até o fim do estado).
  - Multiplicador crítico `1.5x` quando `defender.state` é `ActionState::Parried` ou `ActionState::GuardBreak`.
  - Knockback horizontal `(kb_vx, kb_vz)` amortecido a `12.0 m/s²` e movido via `physics.move_fighter`.
  - Respawn automático após `RESPAWN_TICKS = 180` (`3.0s`) em `ActionState::Dead` usando os pontos de `arenas.json` para `MatchMode`.
  - `SimulationWorld::restore_snapshot(&mut self, snap: &StateSnapshot)` (necessário para reconciliação WASM na Task 5).

- [ ] **Step 1: Escrever testes TDD cobrindo combo, costas (back-hit), crítico em Parried, knockback e respawn**

Adicionar em `crates/core-sim/src/combat.rs`:
1. `backstab_bypasses_frontal_block_and_parry`: atacante atrás do defensor (`defender.yaw == 0.0`, ambos olhando `+Z`) acerta `Hit` cheio mesmo com defensor em `Block` ou `Parry`.
2. `parried_or_guardbroken_target_takes_critical_damage`: alvo em `ActionState::Parried` recebe `(22.0 * 1.5).round() == 33` de dano do ataque leve.
3. `buffered_light_attack_chains_into_attack_light_2`: durante o `recovery` de `AttackLight`, enfileirar `ActionInput::AttackLight` transiciona para `ActionState::AttackLight2` ao fim ou nos últimos `6 ticks` de recovery.
4. `airborne_fighter_cannot_roll_or_parry`: com `fighter.grounded = false`, `queue_action(Roll)` + `tick_fsm(false)` mantém `ActionState::Airborne` e não desconta stamina.
5. `dead_fighter_respawns_after_180_ticks`: em `SimulationWorld`, lutador com `hp == 0` fica em `Dead` por `179 ticks` e no tick `180` renasce com `hp = 100`, `stamina = 100.0` e `ActionState::Idle` no spawn do seu modo/time.

- [ ] **Step 2: Rodar `cargo test -p jacksouls-core-sim` para confirmar falha (RED)**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-core-sim`
Expected: FAIL nos novos testes.

- [ ] **Step 3: Implementar as regras em `combat.rs` e `lib.rs`**

Detalhes algorítmicos obrigatórios:
- Ler perfis `light`, `light2`, `heavy`, `parry` e `critical_multiplier` diretamente de `crate::data::game_data().weapons`.
- Em `Fighter`: adicionar `pub kb_vx: f32`, `pub kb_vz: f32`, `pub spawn_pos: (f32, f32, f32, f32)`.
- Janela de *cancel* de combo: quando `self.state == ActionState::AttackLight` e `self.state_tick >= light.startup_ticks + light.active_ticks + light.recovery_ticks.saturating_sub(6)`, se `buffered_action` for `AttackLight` e `stamina >= light2.stamina_cost`, entrar diretamente em `ActionState::AttackLight2`.
- Janela de *tracking*: em `SimulationWorld::step`, atualizar `fighter.yaw = cmd.yaw` se `fighter.can_accept_action()` **OU** (`matches!(fighter.state, ActionState::AttackLight | ActionState::AttackLight2 | ActionState::AttackHeavy)` e `fighter.state_tick <= 4`).
- Em `resolve_melee_exchange`:
  - Se `Hit` conectar e `matches!(defender.state, ActionState::Parried | ActionState::GuardBreak)`, multiplicar `damage = ((profile.damage as f32) * weapons.critical_multiplier).round() as i32`.
  - Aplicar knockback na direção `(to_def_x, to_def_z)` normalizada: `defender.kb_vx = dir_x * profile.knockback; defender.kb_vz = dir_z * profile.knockback;` (metade em `Blocked`).
- Em `FighterSnapshot`: incluir `kb_vx: f32` e `kb_vz: f32` para que `restore_snapshot` restaure o estado determinístico completo!

- [ ] **Step 4: Rodar testes + teste de determinismo de 600 ticks**

Adicionar teste `determinism_600_ticks_identical` em `crates/core-sim/src/lib.rs` instanciando dois `SimulationWorld::with_mode(MatchMode::FreeForAll)` com 4 lutadores, rodando 600 ticks de inputs variados e comparando `world_a.snapshot(600, vec![]) == world_b.snapshot(600, vec![])`.
Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-core-sim`
Expected: PASS em 100% dos testes (incluindo determinismo exato).

- [ ] **Step 5: Commit**

```bash
git add crates/core-sim/
git commit -m "feat(combat): add 2-hit light combo, tracking window, riposte crits, knockback, and respawn"
```

---

### Task 5: Cliente WASM Determinístico — Codec Binário Unificado, Predição & Reconciliação

**Owner Agent:** **Kinetix** (com interface consumida por **Vektor**)
**Skills:** `souls-combat-core`, `test-driven-development`

**Files:**
- Modify: `/home/dtgi/Projetos/JackSouls/crates/wasm-client/Cargo.toml`
- Modify: `/home/dtgi/Projetos/JackSouls/crates/wasm-client/src/lib.rs`

**Interfaces:**
- Consumes: `jacksouls_core_sim::{SimulationWorld, protocol::*}`
- Produces (exportado via `#[wasm_bindgen]` para `apps/web`):
  - `encode_join_room(room_id: &str, mode_code: u8) -> Vec<u8>` (`0 = 1v1`, `1 = 2v2`, `2 = ffa`)
  - `encode_input_cmd(seq: u32, client_tick: u64, move_x: f32, move_z: f32, yaw: f32, lock_target: i32, action_code: u8) -> Vec<u8>`
  - `PredictedClient::new(mode_code: u8) -> PredictedClient`
  - `PredictedClient::predict_local(&mut self, seq: u32, client_tick: u64, move_x: f32, move_z: f32, yaw: f32, lock_target: i32, action_code: u8) -> String` (retorna JSON compacto do `FighterSnapshot` local predito — zero parser binário manual no TS!)
  - `PredictedClient::ingest_server_packet(&mut self, packet_bytes: &[u8]) -> Result<String, JsValue>`:
    - Decodifica `ServerMessage` via `postcard::from_bytes`.
    - Se `Welcome { player_id, arena_id }`: salva `self.local_id = Some(player_id)` e retorna JSON `{"kind":"welcome","playerId":...,"arenaId":...}`.
    - Se `Snapshot(snap)`:
      1. Chama `self.world.restore_snapshot(&snap)`.
      2. Localiza `ack_seq` do `self.local_id` dentro de `snap.acks` (default `0`) e remove de `self.pending_inputs` todos os inputs com `cmd.seq <= ack_seq` (limite máximo da fila: `120` inputs para evitar crescimento infinito se desconectar).
      3. Se `self.local_id` existir, re-simula em loop apenas os inputs restantes em `self.pending_inputs` para o jogador local (mantendo remotos congelados na posição do snapshot durante o replay curto).
      4. Substitui no `snap.fighters` o `FighterSnapshot` do `local_id` pela posição/estado reconciliados e retorna JSON `{"kind":"snapshot","predictedLocal":...,"serverSnapshot":...}`.

- [ ] **Step 1: Escrever teste unitário Rust de reconciliação em `crates/wasm-client/src/lib.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use jacksouls_core_sim::protocol::{ActionInput, ActionState, MatchMode, ServerMessage};

    #[test]
    fn reconcile_replays_only_unacknowledged_inputs_and_drops_acked() {
        let mut client = PredictedClientCore::new(MatchMode::Duel1v1);
        client.set_local_id(1);

        // Cliente prediz 5 ticks andando para frente (+Z)
        for seq in 1..=5 {
            client.predict_step(seq, seq as u64, 0.0, 1.0, 0.0, -1, 0);
        }
        assert_eq!(client.pending_len(), 5);

        // Servidor responde no tick 3 dizendo que ack_seq = 3, mas o player 1 levou Hitstun em z = 0.0!
        let mut auth_world = SimulationWorld::with_mode(MatchMode::Duel1v1);
        auth_world.spawn_fighter(1, Some(1), 0.0, 0.0, 0.0, 0.0);
        auth_world.fighters.get_mut(&1).unwrap().enter_state(ActionState::Hitstun);
        let snap = auth_world.snapshot(3, vec![]);
        let bytes = postcard::to_allocvec(&ServerMessage::Snapshot(snap)).unwrap();

        let reconciled = client.ingest_bytes(&bytes).unwrap();
        // Inputs 1..=3 descartados; sobram apenas 4 e 5
        assert_eq!(client.pending_len(), 2);
        // Como estava em Hitstun, replay dos ticks 4 e 5 não pode andar nem gastar stamina extra
        let local = reconciled.unwrap();
        assert_eq!(local.state, ActionState::Hitstun);
        assert!(local.z.abs() < 0.05);
    }
}
```
*(Separar a lógica pura em `struct PredictedClientCore` e envolver com `#[wasm_bindgen] pub struct PredictedClient(PredictedClientCore)` para que `cargo test -p jacksouls-wasm-client` rode nativamente em milissegundos!)*

- [ ] **Step 2: Rodar `cargo test -p jacksouls-wasm-client` para confirmar falha (RED)**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-wasm-client`
Expected: FAIL (`PredictedClientCore` não definido).

- [ ] **Step 3: Implementar `PredictedClientCore` + bindings WASM em `crates/wasm-client`**

Adicionar `serde.workspace = true` e `serde_json.workspace = true` em `crates/wasm-client/Cargo.toml`. Mapear `action_code: u8` (`0=None, 1=AttackLight, 2=AttackHeavy, 3=Roll, 4=BlockStart, 5=BlockEnd, 6=Parry`).

- [ ] **Step 4: Rodar `cargo test -p jacksouls-wasm-client` e gerar o pacote WASM real**

Run:
```bash
cd /home/dtgi/Projetos/JackSouls
cargo test -p jacksouls-wasm-client
pnpm --filter @jacksouls/web build:wasm
ls -lh apps/web/src/wasm-pkg/
```
Expected: Teste PASS e `jacksouls_wasm_client_bg.wasm` gerado em `apps/web/src/wasm-pkg/` com `< 900 KB` descomprimido. Adicionar `apps/web/src/wasm-pkg/` ao `.gitignore`.

- [ ] **Step 5: Commit**

```bash
git add .gitignore crates/wasm-client/
git commit -m "feat(wasm-client): add unified postcard codec, client prediction, and snapshot reconciliation"
```

---

### Task 6: Servidor Autoritativo Multi-Sala (1v1, 2v2, FFA), Lag Compensation (Teto 150 ms) & Telemetria `< 2 ms`

**Owner Agent:** **Forge** (auditado por **Sentinel**)
**Skills:** `rust-authoritative-netcode`, `backend-response-time`, `test-driven-development`

**Files:**
- Create: `/home/dtgi/Projetos/JackSouls/crates/server/src/transport.rs`
- Create: `/home/dtgi/Projetos/JackSouls/crates/server/src/lag_comp.rs`
- Create: `/home/dtgi/Projetos/JackSouls/crates/server/src/room.rs`
- Modify: `/home/dtgi/Projetos/JackSouls/crates/server/Cargo.toml`
- Modify: `/home/dtgi/Projetos/JackSouls/crates/server/src/main.rs`

**Interfaces:**
- Consumes: `jacksouls_core_sim::{SimulationWorld, protocol::*, combat::resolve_melee_exchange}`
- Produces:
  - `lag_comp::compute_rewind_ticks(server_tick: u64, client_tick: u64) -> u64` (retorna `(server_tick.saturating_sub(client_tick)).min(MAX_LAG_COMP_TICKS)` onde `MAX_LAG_COMP_TICKS == 9`).
  - `lag_comp::HistoryBuffer`: guarda os últimos `30` `StateSnapshot`s (`O(1)` lookup por tick).
  - `room::MatchRoom`: suporta `MatchMode::Duel1v1` (cap 2, times 1 e 2), `MatchMode::Team2v2` (cap 4, alterna times 1 e 2), `MatchMode::FreeForAll` (cap 8, `team_id = None`), rastreia `last_ack_seq: BTreeMap<PlayerId, u32>` para enviar `ack_seq` individualizado ou mapa `(PlayerId, u32)` no snapshot, e mede `avg_tick_us` / `max_tick_us`.
  - Endpoint `GET /health` retornando JSON `{"status":"ok","activeRooms":N,"avgTickUs":X,"maxTickUs":Y}` (budget: `maxTickUs < 2000`).
  - Endpoint `GET /ws` aceitando conexões binárias `ClientMessage::JoinRoom { room_id, mode }` + `ClientMessage::Input(InputCmd)`.

> **Atenção de Interface (`ack_seq` multi-jogador):** Em `crates/core-sim/src/protocol.rs`, adicionar `pub acks: Vec<(PlayerId, u32)>` em `StateSnapshot` (ou preencher `ack_seq` por destinatário) para que **cada** jogador conectado saiba exatamente até qual `seq` seus próprios inputs foram processados no tick autoritativo! Usar `pub acks: Vec<(PlayerId, u32)>` em `StateSnapshot` permite **serializar o snapshot uma única vez por broadcast** (zero serialização repetida por cliente — diretriz 4 da skill `backend-response-time`!). Atualizar `wasm-client` para ler o `ack_seq` do seu `local_id` em `snap.acks`.

- [ ] **Step 1: Escrever testes TDD em `lag_comp.rs` e `room.rs` (incluindo benchmark `< 2 ms`)**

```rust
#[test]
fn lag_compensation_clamps_high_ping_at_150ms_9_ticks() {
    assert_eq!(compute_rewind_ticks(100, 96), 4);
    assert_eq!(compute_rewind_ticks(100, 60), 9); // 40 ticks (666ms) -> clampeado em 9 (150ms)
    assert_eq!(compute_rewind_ticks(100, 120), 0); // client_tick no futuro -> 0
}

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
    let start = std::time::Instant::now();
    let iterations = 500;
    for t in 0..iterations {
        for id in 1..=8 {
            room.submit_input(id, InputCmd {
                seq: t,
                client_tick: t as u64,
                move_x: ((id as f32) * 0.7).sin(),
                move_z: ((t as f32) * 0.1).cos(),
                yaw: 0.5,
                lock_on_target: None,
                action: if t % 35 == 0 { ActionInput::AttackLight } else { ActionInput::None },
            });
        }
        room.tick_once();
    }
    let avg_us = start.elapsed().as_micros() as f64 / (iterations as f64);
    assert!(avg_us < 2000.0, "tick exceeded 2ms budget: avg_us={avg_us}");
}
```

- [ ] **Step 2: Rodar `cargo test -p jacksouls-server` para confirmar falha (RED)**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test -p jacksouls-server`
Expected: FAIL (`lag_comp` e `MatchRoomCore` ainda não existem).

- [ ] **Step 3: Implementar `transport.rs`, `lag_comp.rs`, `room.rs` e `main.rs`**

Regras críticas de implementação:
1. Em `room.rs`: quando um defensor envia `ActionInput::Parry` com `client_tick`, calcular `rewind = compute_rewind_ticks(self.world.tick, cmd.client_tick)`. Se o defensor estava livre (`can_accept_action()`) e um golpe o atingiu nos últimos `<= 3 ticks` dentro da janela compensada (`rewind <= 9`), permitir a validação de sobreposição temporal do parry sem ultrapassar `150 ms`.
2. Em `main.rs`: `RoomRegistry` (`RwLock<BTreeMap<String, Arc<RoomHandle>>>`) cria salas sob demanda quando chega `ClientMessage::JoinRoom { room_id, mode }`, limitando nomes de sala a `[a-zA-Z0-9_-]{1,24}` e descartando pacotes binários `> 512 bytes` (proteção contra flood de memória).
3. Adicionar `serde.workspace = true` e `serde_json.workspace = true` em `crates/server/Cargo.toml` para serializar `GET /health`.

- [ ] **Step 4: Rodar todos os testes do workspace Rust (incluindo benchmark em `--release`)**

Run:
```bash
cd /home/dtgi/Projetos/JackSouls
cargo test --workspace
cargo test -p jacksouls-server --release -- --nocapture
pnpm --filter @jacksouls/web build:wasm
```
Expected: 100% dos testes passando em `core-sim`, `wasm-client` e `server`, e `avg_us` bem abaixo de `500 µs` (`0.5 ms`).

- [ ] **Step 5: Commit**

```bash
git add crates/ apps/web/
git commit -m "feat(server): add multi-mode rooms, 150ms clamped lag compensation, and <2ms tick telemetry"
```

---

### Task 7: Arena Detalhada "Ruínas da Fenda" & Atmosfera Procedural Dark Fantasy

**Owner Agents:** **Monolith** (geometria espacial & `InstancedMesh`) + **Chroma** (texturas procedurais, luz, névoa e cinzas)
**Skills:** `web3d-lowpoly-client`

**Files:**
- Modify: `/home/dtgi/Projetos/JackSouls/apps/web/src/engine/materials/darkFantasyPalette.ts`
- Modify: `/home/dtgi/Projetos/JackSouls/apps/web/src/engine/arena/buildRuinasDaFenda.ts`

**Interfaces:**
- Consumes: `../../../../data/arenas.json`
- Produces:
  - `createDarkFantasyPalette(): DarkFantasyPalette` com 3 `THREE.CanvasTexture` procedurais (`256x256` ladrilho de pedra rachada com musgo escuro, `128x128` granito cinza das colunas/rampas, `128x128` ferro batido oxidado), sem nenhum download externo.
  - `createAshParticles(count?: number): { points: THREE.Points; update: (dt: number) => void; dispose: () => void }` (120 partículas de cinza/brasa subindo suavemente no pátio, recicladas *in-place* no `Float32Array` sem alocação por frame).
  - `buildRuinasDaFenda(palette: DarkFantasyPalette): ArenaSurface`:
    - Lê diretamente `arenaData` importado de `../../../../data/arenas.json` (garantindo 100% de paridade espacial com o `rapier3d` do servidor!).
    - Renderiza `platforms`, `ramps` (com degraus chanfrados onde `visualSteps` existe e guias laterais de pedra nas rampas íngremes), `pillars` (com base quadrada + capitel quebrado), `lowWalls` (muretas táticas), `arches` (arcos góticos quebrados no Santuário Norte e Terraço Sul), muralha perimetral com ameias irregulares e `braziers` com `updateFlicker(timeSec: number)`.
    - Usa `THREE.InstancedMesh` para **64 lajes decorativas em relevo sutil** (`height = 0.03m`) espalhadas pelo pátio central, mantendo o total de *draw calls* da arena `< 35`.

- [ ] **Step 1: Escrever teste unitário Vitest de paridade de dados e amostragem de altura da arena**

Criar `/home/dtgi/Projetos/JackSouls/apps/web/src/engine/arena/arenaParity.test.ts`:
```ts
import { describe, expect, it } from 'vitest';
import arenaSpec from '../../../../../data/arenas.json';
import { sampleArenaHeightFromSpec } from './buildRuinasDaFenda';

describe('Ruínas da Fenda — Paridade com arenas.json', () => {
  it('retorna altura 3.4m no topo do Santuário Norte e 0m após o vão de queda central', () => {
    expect(sampleArenaHeightFromSpec(arenaSpec, 0, -18.5)).toBeCloseTo(3.4, 2);
    expect(sampleArenaHeightFromSpec(arenaSpec, 0, -13.0)).toBeCloseTo(0.0, 2);
  });

  it('interpola altura corretamente no meio da rampa íngreme norte (-5.5, -11.85)', () => {
    const midY = sampleArenaHeightFromSpec(arenaSpec, -5.5, -11.85);
    expect(midY).toBeGreaterThan(1.4);
    expect(midY).toBeLessThan(2.0);
  });
});
```

- [ ] **Step 2: Rodar `pnpm --filter @jacksouls/web test` para confirmar falha (RED)**

Run: `cd /home/dtgi/Projetos/JackSouls && pnpm --filter @jacksouls/web test`
Expected: FAIL (`sampleArenaHeightFromSpec` ainda não exportada).

- [ ] **Step 3: Implementar texturas procedurais e cinzas em `darkFantasyPalette.ts` e geometria completa em `buildRuinasDaFenda.ts`**

Garantir que `palette.dispose()` chame `.dispose()` tanto nos materiais quanto nas 3 `CanvasTexture`s geradas, e que `arena.dispose()` libere todas as geometrias e `InstancedMesh`es.

- [ ] **Step 4: Rodar `test` e `typecheck`**

Run: `cd /home/dtgi/Projetos/JackSouls && pnpm --filter @jacksouls/web test && pnpm --filter @jacksouls/web typecheck`
Expected: PASS e zero erros TypeScript.

- [ ] **Step 5: Commit**

```bash
git add apps/web/src/engine/
git commit -m "feat(arena): build detailed Ruinas da Fenda from shared JSON with procedural textures and embers"
```

---

### Task 8: Cliente 3D Multiplayer — Personagem Articulado, Câmera Lock-On, Interpolação, VFX Hitstop e NetSession WASM

**Owner Agents:** **Vektor** + **Chroma**
**Skills:** `web3d-lowpoly-client`, `modern-web-guidance`

**Files:**
- Create: `/home/dtgi/Projetos/JackSouls/apps/web/src/net/RemoteInterpolator.ts`
- Create: `/home/dtgi/Projetos/JackSouls/apps/web/src/net/RemoteInterpolator.test.ts`
- Create: `/home/dtgi/Projetos/JackSouls/apps/web/src/net/NetSession.ts`
- Create: `/home/dtgi/Projetos/JackSouls/apps/web/src/engine/camera/ThirdPersonCamera.ts`
- Create: `/home/dtgi/Projetos/JackSouls/apps/web/src/engine/vfx/CombatFeedback.ts`
- Modify: `/home/dtgi/Projetos/JackSouls/apps/web/src/engine/character/BaseFighterRig.ts`
- Modify: `/home/dtgi/Projetos/JackSouls/apps/web/index.html`
- Modify: `/home/dtgi/Projetos/JackSouls/apps/web/src/styles.css`
- Modify: `/home/dtgi/Projetos/JackSouls/apps/web/src/main.ts`

**Interfaces:**
- Consumes: `apps/web/src/wasm-pkg/jacksouls_wasm_client.js`, `ws://.../ws`
- Produces:
  - `RemoteInterpolator`: buffer de snapshots com atraso configurável (`INTERP_DELAY_MS = 100`), `pushSnapshot(timeMs, fighters)` e `sample(renderTimeMs): Map<number, InterpolatedFighter>` com `shortAngleLerp(a, b, t)` (nunca gira 350° pelo lado errado ao cruzar `-PI / +PI`!).
  - `NetSession`: conecta em `/ws`, envia `encode_join_room(roomId, modeCode)`, roda passo fixo de `60 Hz` acumulando `dt`, chama `PredictedClient.predict_local(...)`, envia `encode_input_cmd(...)` via WebSocket binário (`binaryType = 'arraybuffer'`), processa mensagens com `PredictedClient.ingest_server_packet(new Uint8Array(ev.data))` e emite `CombatEvent`s para o VFX/HUD. Se o WebSocket cair ou não conectar em `1.5s`, entra automaticamente em **Modo Treino Offline** usando o mesmo `PredictedClient` WASM!
  - `ThirdPersonCamera`: captura mouse ao clicar no canvas (`requestPointerLock`), alterna *Lock-On* com `Tab` ou botão do meio do mouse no inimigo vivo mais próximo (`< 22m`), ajusta altura da câmera com `Math.max(desiredCam.y, arena.sampleHeight(desiredCam.x, desiredCam.z) + 1.1)` (anti-clipping em rampas/plataformas!).
  - `CombatFeedback`: *hitstop* congelando a pose animada por `55 ms` (`Hit`/`Blocked`) ou `95 ms` (`Parried`/`GuardBroken`), *camera shake* amortecido e burst de 18 faíscas recicladas no ponto de contato.

- [ ] **Step 1: Escrever teste unitário Vitest para `RemoteInterpolator` (incluindo wrap-around angular `-PI` ↔ `+PI`)**

Criar `/home/dtgi/Projetos/JackSouls/apps/web/src/net/RemoteInterpolator.test.ts`:
```ts
import { describe, expect, it } from 'vitest';
import { RemoteInterpolator, shortAngleLerp } from './RemoteInterpolator';

describe('RemoteInterpolator', () => {
  it('faz interpolação angular pelo menor arco ao cruzar PI/-PI', () => {
    const mid = shortAngleLerp(3.0, -3.0, 0.5);
    expect(Math.abs(mid)).toBeGreaterThan(3.05);
  });

  it('interpola posição 100ms no passado entre dois snapshots do servidor', () => {
    const interp = new RemoteInterpolator(100);
    interp.push(1000, [{ id: 2, x: 0, y: 0, z: 0, yaw: 0, hp: 100, maxHp: 100, state: 'Move', stateTick: 1 }]);
    interp.push(1100, [{ id: 2, x: 10, y: 2, z: 0, yaw: 1, hp: 100, maxHp: 100, state: 'Move', stateTick: 7 }]);

    const sampled = interp.sample(1150).get(2)!; // renderTime 1150 - 100ms delay = target 1050 (t = 0.5)
    expect(sampled.x).toBeCloseTo(5.0, 2);
    expect(sampled.y).toBeCloseTo(1.0, 2);
  });
});
```

- [ ] **Step 2: Rodar `pnpm --filter @jacksouls/web test` para confirmar falha (RED)**

Run: `cd /home/dtgi/Projetos/JackSouls && pnpm --filter @jacksouls/web test`
Expected: FAIL (`./RemoteInterpolator` não existe).

- [ ] **Step 3: Implementar `RemoteInterpolator.ts`, `ThirdPersonCamera.ts`, `CombatFeedback.ts`, `BaseFighterRig.ts` (com `AttackLight2`, `Parried`, `GuardBreak`, `Dead`, cues visuais e barra de vida inimiga), `NetSession.ts` e integrar no `main.ts` + HUD**

No HUD (`index.html` / `styles.css`), incluir:
- Barra superior direita discreta com seletor de modo/sala: botões `1v1 Duelo`, `2v2 Equipes`, `FFA Arena` + badge de status (`ONLINE · 60Hz` ou `TREINO WASM`) + indicador de FPS/Lutadores.
- Banner central estilo Souls (fade-out em `1.4s`) disparado apenas em eventos críticos: `PARRY!`, `GUARDA QUEBRADA`, `VOCÊ MORREU`, `INIMIGO ABATIDO`.
- Manter *dirty checking* estrito: nenhum elemento DOM é tocado no `requestAnimationFrame` se o valor primitivo correspondente não mudou.

- [ ] **Step 4: Rodar `test`, `typecheck` e `build` completo do frontend**

Run:
```bash
cd /home/dtgi/Projetos/JackSouls
pnpm --filter @jacksouls/web test
pnpm --filter @jacksouls/web build
```
Expected: Todos os testes Vitest PASS e bundle de produção gerado em `apps/web/dist/` sem nenhum erro de TypeScript ou Vite.

- [ ] **Step 5: Commit**

```bash
git add apps/web/
git commit -m "feat(web): integrate WASM prediction, binary WebSocket multiplayer, lock-on camera, and combat VFX"
```

---

### Task 9: Auditoria Final E2E, Evidências de Performance & Gate do Sentinel

**Owner Agent:** Auditor QA **"Sentinel"** + Game Tech Lead **"Nexus"**
**Skills:** `backend-response-time`, `verification-before-completion`

**Files:**
- Create: `/home/dtgi/Projetos/JackSouls/crates/server/tests/e2e_multiplayer.rs`

**Interfaces:**
- Valida o sistema inteiro integrado de ponta a ponta (dois clientes WebSocket reais trocando pacotes binários `postcard` com o servidor Axum rodando a 60 Hz + checagem do endpoint `/health`).

- [ ] **Step 1: Escrever teste E2E real com 2 clientes WebSocket em `crates/server/tests/e2e_multiplayer.rs`**

*(Refatorar `build_app()` em `crates/server/src/lib.rs` se necessário para subir `TcpListener::bind("127.0.0.1:0")` em porta efêmera durante `cargo test`.)*
O teste deve:
1. Subir o servidor real em `127.0.0.1:0`.
2. Conectar **Cliente A** e **Cliente B** em `ws://127.0.0.1:<port>/ws` usando `tokio-tungstenite`.
3. Ambos enviam `ClientMessage::JoinRoom { room_id: "test_duel".into(), mode: MatchMode::Duel1v1 }` codificado em `postcard`.
4. Confirmar recebimento de `ServerMessage::Welcome` com `player_id`s distintos (`1` e `2`) e `ServerMessage::Snapshot` contendo **2 lutadores** em `fighters` nos spawns de `1v1` (`x = -10` e `x = 10`).
5. Cliente A envia `InputCmd` andando e atacando; confirmar que `acks` no snapshot seguinte confirma `seq` do Cliente A.
6. Consultar `GET http://127.0.0.1:<port>/health` e validar `status == "ok"` e `maxTickUs < 2000`.

- [ ] **Step 2: Adicionar `tokio-tungstenite = "0.26"` e `reqwest = { version = "0.12", features = ["json"] }` apenas em `[dev-dependencies]` de `crates/server/Cargo.toml` e rodar o teste E2E**

Run: `cd /home/dtgi/Projetos/JackSouls && cargo test --workspace --release`
Expected: Todos os testes unitários (`core-sim`, `wasm-client`, `server`) + teste de integração E2E WebSocket PASSANDO com zero warnings.

- [ ] **Step 3: Executar checklist final de verificação completa (`verification-before-completion`)**

Run:
```bash
cd /home/dtgi/Projetos/JackSouls
cargo test --workspace --release
pnpm --filter @jacksouls/web build:wasm
pnpm --filter @jacksouls/web test
pnpm --filter @jacksouls/web build
git status
```
Expected:
- `cargo test --workspace --release`: 100% OK (tick `< 2 ms`, determinismo 600 ticks OK, E2E 2 players OK).
- `pnpm --filter @jacksouls/web test`: 100% OK (paridade de arena + interpolação angular/espacial OK).
- `pnpm --filter @jacksouls/web build`: `tsc --noEmit` + `vite build` 100% OK.

- [ ] **Step 4: Commit final da Fase 1**

```bash
git add .
git commit -m "test(e2e): verify two-client binary WebSocket duel and <2ms tick budget"
```

---

## Como Rodar Manualmente Após a Execução do Plano

Em dois terminais (ou via comando paralelo):
1. **Servidor Autoritativo Rust (60 Hz):**
   ```bash
   cd /home/dtgi/Projetos/JackSouls && cargo run --release -p jacksouls-server
   ```
2. **Cliente 3D Web (Three.js + WASM):**
   ```bash
   cd /home/dtgi/Projetos/JackSouls && pnpm dev:web
   ```
3. Abrir **duas abas** em `http://localhost:5173`, selecionar o mesmo modo (`1v1 Duelo`, `2v2 Equipes` ou `FFA Arena`) e testar a trocação nas **Ruínas da Fenda** (pátio, rampas íngremes, escadas, plataformas e queda do vão norte).
