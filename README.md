# JackSouls

> Jogo de navegador 3D estilo **Souls** (estética *dark fantasy / JoJo dark linework*) focado em **trocação PvP** (**1v1 Duelo**, **2v2 Equipes** e **FFA Arena**), com acesso livre a armas e armaduras para montagem de build.

- **Repositório:** https://github.com/BernardoRocha007/JackSouls.git
- **Plano mestre e ponto de retomada:** [`docs/superpowers/plans/2026-12-29-jacksouls-mvp-phase1.md`](docs/superpowers/plans/2026-12-29-jacksouls-mvp-phase1.md)
- **Especificação técnica:** [`SPEC.md`](SPEC.md)

---

## 1. Visão Geral e Decisões de Arquitetura

O **JackSouls** usa uma **arquitetura híbrida** (**Servidor autoritativo em Rust + Predição em WebAssembly + Cliente 3D fino em Three.js**):

- **Por que Rust + WASM no core (em vez de JS puro ou C#)?**
  - Tanto JS quanto WASM rodam em **1 thread por padrão** no navegador (multithreading exige *Web Workers* / `SharedArrayBuffer` com headers `COOP`/`COEP`).
  - A vantagem real do Rust/WASM é **zero pausas de Garbage Collector (GC)**, matemática/física determinística e payload minúsculo (**`604 KB`** com `rapier3d` + netcode, contra 15–50+ MB de uma build Unity/C# ou runtime .NET).
- **Por que Three.js puro no cliente?**
  - A GPU faz o render; o Three.js atua como despachante leve (`< 35 draw calls` na arena), com HUD/menus em HTML/CSS limpo (atualizado por *dirty checking*).
- **Fonte única de verdade (`data/`):**
  - `data/arenas.json` e `data/weapons.json` alimentam **tanto** os colisores `rapier3d` no servidor (via `include_str!` + `OnceLock`) **quanto** as malhas visuais no Three.js — evitando desalinhamento entre visual e física.
- **Codec binário único via WASM (`postcard`):**
  - O frontend TypeScript **não** implementa parser binário manual; todos os pacotes `Uint8Array` do WebSocket passam pelo `crates/wasm-client`.
- **Transporte plugável (`NetTransport`):**
  - Fase 1 usa **WebSocket binário (`axum` + `postcard`)** isolado atrás da trait `NetTransport`, pronto para upgrade futuro para **WebTransport / QUIC (`wtransport`)**.
- **Combate justo com latência:**
  - Simulação a **60 Hz** (`FIXED_DT = 1/60s`), broadcast a **30 Hz** (ou imediato em eventos de combate), histórico circular de **500 ms** (`30 ticks`) e **teto rígido de `150 ms` (`9 ticks`)** para *lag compensation*.
  - Hierarquia imutável de impacto: **`i-frame (Roll)` > `Parry` frontal (`dot > 0.35`) > `Block` frontal (`dot > 0.25`) > `Hit` direto** (com multiplicador crítico `1.5x` em `Parried`/`GuardBreak` e deduplicação via `hit_targets`).
- **Arena em 2 camadas (`Ruínas da Fenda`):**
  - Pátio plano central, estágio elevado, **rampas íngremes**, **escadas** (tratadas como rampas `TriMesh` suaves na física para evitar trepidação), **plataformas elevadas**, vão central de queda livre (`3.4 m`), pilares, muretas táticas, arcos góticos, muralha perimetral (16 segmentos) e braseiros com luz pulsante.

---

## 2. Estrutura do Monorepo

```text
JackSouls/
├── README.md                          # Este documento
├── SPEC.md                            # Especificação técnica (Fase 1)
├── Cargo.toml                         # Workspace Rust (edition 2021)
├── package.json                       # Workspace Node/pnpm
├── pnpm-workspace.yaml                # Config pnpm + esbuild aprovado
├── docs/superpowers/plans/            # Plano mestre com tracker de retomada
├── .agents/
│   ├── agents/                        # Estúdio de Agentes Nível 3
│   └── skills/                        # 3 Skills cirúrgicas locais
├── data/
│   ├── arenas.json                    # Geometria, spawns (1v1/2v2/FFA), braseiros e arcos
│   └── weapons.json                   # Movesets (light, light2, heavy), parry e crítico 1.5x
├── crates/
│   ├── core-sim/                      # Rust puro (zero I/O): FSM, rapier3d, combate, data.rs
│   ├── wasm-client/                   # Wrapper wasm-bindgen (codec, predição e reconciliação)
│   └── server/                        # Tokio + Axum + salas + lag_comp + /health + E2E
├── apps/
│   └── web/
│       ├── public/models/
│       │   └── hollow_base.glb        # Personagem base otimizado (745 KB, 1.75 m, A-pose)
│       └── src/
│           ├── engine/
│           │   ├── arena/             # Ruínas da Fenda (InstancedMesh + amostrador de altura)
│           │   ├── camera/            # ThirdPersonCamera (PointerLock, Lock-On, anti-clipping)
│           │   ├── character/         # BaseFighterRig (carrega hollow_base.glb + sockets)
│           │   ├── materials/         # Texturas procedurais CanvasTexture + cinzas/brasas
│           │   └── vfx/               # CombatFeedback (hitstop 55/95ms, shake, faíscas)
│           ├── net/                   # NetSession (WS binário + WASM) + RemoteInterpolator
│           ├── main.ts                # Loop 3D desacoplado + fallback offline
│           └── styles.css             # HUD dark fantasy
└── assets/
    └── hollow_base/
        ├── asset.json                 # Config das 4 vistas (1.75 m)
        ├── refs/                      # Prancha original de referência (sheet.png)
        └── output/
            ├── hollow_base_final.blend        # Arquivo Blender editável (1.75 m, 1024px)
            └── hollow_base_for_mixamo.fbx     # FBX com texturas embutidas pronto pro Mixamo
```

---

## 3. Estúdio de Agentes & Skills do Projeto

Baseado no repositório [`FPKZ/Skils`](https://github.com/FPKZ/Skils.git), adaptado em **4 níveis** para criação de jogos:

| Nível | Agente | Responsabilidade |
| :--- | :--- | :--- |
| **0** | **Agente 0 / Arquiteto** | Orquestração global e criação/refino de agentes |
| **1** | **Atlas** *(Game Designer)* | Requisitos, frame data e `SPEC.md` (proibido codar) |
| **2** | **Nexus** *(Game Tech Lead)* | Planos atômicos, TDD, performance e entrega |
| **3** | **Kinetix** | Mecânica, FSM de combate e `rapier3d` (`core-sim`, `wasm-client`) |
| **3** | **Forge** | Servidor autoritativo 60 Hz, salas e netcode (`crates/server`) |
| **3** | **Monolith** | Level design, geometria e paridade de arena (`data/arenas.json`) |
| **3** | **Chroma** | Texturas procedurais, materiais, iluminação e atmosfera |
| **3** | **Vektor** | Cliente Three.js, rig do personagem, câmera/*lock-on* e HUD |
| **4** | **Sentinel** *(Auditor QA)* | Auditoria de tick (`< 2 ms`), FPS/VRAM e evidências |
| **4** | **Cipher** *(Investigador)* | Pesquisa técnica profunda de bugs/workarounds |

**Skills cirúrgicas locais (`.agents/skills/`):**
1. `souls-combat-core` — determinismo, FSM, *input buffer*, *i-frames*, *parry*, *block*, hitboxes 3D e terreno inclinado.
2. `rust-authoritative-netcode` — tick 60 Hz, `postcard`, `NetTransport` e *lag compensation* limitado a `150 ms`.
3. `web3d-lowpoly-client` — Three.js puro, `.dispose()` obrigatório, arena em 2 camadas, interpolação e *hitstop*.

---

## 4. Ferramentas e Stack Utilizadas

| Camada | Ferramenta / Versão | Uso no Projeto |
| :--- | :--- | :--- |
| **Simulação & Servidor** | Rust `1.101.0` (`edition = "2021"`) | Core determinístico e servidor autoritativo |
| **Física 3D** | `rapier3d = "=0.22.0"` (`enhanced-determinism`) + `nalgebra = "=0.33.2"` | `KinematicCharacterController`, rampas `TriMesh`, degraus (`autostep`), paredes e quedas |
| **Rede & Serialização** | `tokio 1`, `axum 0.8` (`ws`), `postcard 1.1`, `serde` | WebSocket binário multi-sala + telemetria `GET /health` |
| **WebAssembly** | `wasm-pack 0.15.2` (`wasm32-unknown-unknown`) + `wasm-opt` | Compilação de `crates/wasm-client` (`604 KB`) |
| **Frontend 3D** | Node `v26.15.0`, `pnpm 11.20.0`, Vite `6.4.6`, TypeScript `5.8`, Three.js `0.175` | Render 3D, `GLTFLoader`, câmera/*lock-on*, HUD e VFX |
| **Testes** | `cargo test` + `tokio-tungstenite 0.26` + `reqwest 0.12` + `vitest 3.2.7` | Unitários, determinismo, benchmark `< 2 ms`, E2E WebSocket e testes TS |
| **Pipeline 3D / Assets** | Blender `5.3.1` + Python `3.14.10` (`numpy 2.6.0`, `pillow 13.0.0`) | Otimização, escala, projeção UV, exportação `.glb` / `.fbx` |
| **Skill 3D Global** | [`meshcrafter3d`](https://github.com/tonymich19/meshcrafter3d) (`~/.gemini/config/skills/meshcrafter3d`) | Instalada globalmente (útil para **armas, escudos, elmos e props rígidos** em Blender headless) |
| **Geração 2D / 3D** | **Gemini** (concept art 4 vistas + A-pose frontal) e **Miora** (geração do `.glb` final) | Criação da identidade *JoJo dark* e da malha final do Hollow |

---

## 5. Jornada do Personagem 3D (`Hollow Base`) — O que foi testado e escolhido

Esta etapa gerou aprendizados importantes que economizam tempo nas próximas peças/armaduras:

1. **Concept Art (Gemini):**
   - Criada uma prancha RGBA de 4 vistas (`FRENTE`, `LADO ESQUERDO`, `LADO DIREITO`, `COSTAS`) em estilo *JoJo dark* com hachuras de mangá, pele quente, costelas salientes, 14 vértebras e cabelo escuro bagunçado.
   - Depois refinada a vista frontal em **A-pose** com braços mais abertos, mãos abertas e o **pano gasto com corda estilo Souls** (em vez da sunga lisa).
2. **Teste 1 — `meshcrafter3d` (Blender por código SDF/primitivas):**
   - Chegou a gerar `76.814` faces com costelas, coluna, sobrancelhas e pés de 5 dedos, mas **a técnica procedural via cápsulas/marching cubes tem um teto baixo para anatomia humana expressiva e cabelo de mangá**.
   - **Lição:** guardar o `meshcrafter3d` para **armas, escudos, elmos e props geométricos da arena**.
3. **Teste 2 — Blender Studio *Human Base Meshes* (CC0) + projeção UV das 4 vistas:**
   - Base `GEO-body_male_realistic` (`10.590` quads) afinada para o biotipo *hollow* com projeção UV alinhada por landmarks (`ruler-head.png`). Funcionou bem no tronco/rosto, mas gerava pequenas costuras/manchas em braços/pernas abertos em A-pose.
4. **Solução Final Escolhida — Miora (`YXW8lMPfAkpMtMfLiMDiYeziRtUcPb2kF9u0.glb`) + Otimização no Blender:**
   - Gerado a partir das vistas refinadas com **`9.689` vértices / `14.264` faces** (A-pose impecável, pano rasgado com corda, rosto *JoJo dark*, vértebras e hachuras fiéis de todos os ângulos).
   - Processado no **Blender 5.3.1**:
     - Texturas redimensionadas de **`4096×4096` → `1024×1024` (JPEG qualidade 85)** → arquivo caiu de **`7,3 MB` para `745 KB`**.
     - Escalado exatamente para **`1,75 m`** com pivô dos pés em `z = 0` e `smooth shading`.
5. **Rigging & Animações (Mixamo → `hollow_rigged.glb`):**
   - Importados **`Pro Sword and Shield Pack`** + **`Great Sword Pack`** (combate sem escudo / 2 mãos) + **`Sprinting Forward Roll.fbx`** com *root motion* horizontal travado (*In-Place*) para sincronizar com o `rapier3d`.
   - Empacotadas **23 animações** (`ss_*`, `gs_*` e `Roll`) + **65 ossos** + texturas `1024×1024` em um único **`apps/web/public/models/hollow_rigged.glb` (`2,4 MB`)**.
   - Integrado no `BaseFighterRig.ts` via `SkeletonUtils.clone` + `THREE.AnimationMixer` (crossfade `0.11s`, velocidade ajustada aos ticks do servidor) com espada e escudo presos nos ossos reais **`RightHand`/`LeftHand`** e tecla **`F`** para alternar entre **Espada & Escudo** e **2 Mãos (sem escudo)**.

---

## 6. Evidências Reais de Testes & Performance

- **`cargo test --workspace --release`:** **`21/21 passed`**
  - `crates/core-sim`: `16/16` (`0.16s` — rampa íngreme até `3.4 m`, queda livre do vão norte, muralha perimetral, sanitização anti-cheat/`NaN`, *backstab*, crítico `33` em `Parried`, combo `AttackLight → AttackLight2`, bloqueio aéreo, respawn em `180 ticks` e **determinismo bit-a-bit de 600 ticks**).
  - `crates/server` (unit + benchmark): `3/3` (`0.11s` — **500 ticks de 8 lutadores em ~`0.22 ms/tick`**, bem abaixo do limite de `2 ms`, balanceamento `2v2` e clamp de *lag compensation* em `150 ms`).
  - `crates/server` (E2E WebSocket): `1/1` (`0.08s` — 2 clientes binários reais em `Duel1v1`, `Welcome`, `ack >= 42` e `/health` com `maxTickUs < 2000`).
  - `crates/wasm-client`: `1/1` (`0.00s` — reconciliação sob `Hitstun` descartando `seq <= ack_seq`).
- **Build WASM (`pnpm --filter @jacksouls/web build:wasm`):** `jacksouls_wasm_client_bg.wasm` = **`604 KB`**.
- **Frontend Web (`apps/web`):**
  - `vitest run`: **`4/4 passed`** (`RemoteInterpolator.test.ts` + `arenaParity.test.ts`).
  - `tsc --noEmit && vite build`: **0 erros**.

---

## 7. Como Rodar o Jogo

### Se clonou em outro PC (primeira vez)
```bash
git clone https://github.com/BernardoRocha007/JackSouls.git
cd JackSouls
pnpm install
pnpm --filter @jacksouls/web build:wasm
```

### Rodando localmente (2 terminais)
```bash
# Terminal 1 — Servidor Autoritativo Rust (60 Hz)
export PATH="$HOME/.cargo/bin:$PATH"
cargo run --release -p jacksouls-server

# Terminal 2 — Cliente 3D Three.js + WASM
pnpm dev:web
```

Abra **`http://localhost:5173`** (pode abrir **2 abas** no mesmo modo — `1v1 Duelo`, `2v2 Equipes` ou `FFA Arena`).
Telemetria do servidor em tempo real: **`http://localhost:4000/health`**.

### Controles
- **`WASD`** — Mover (sobe rampas íngremes, escadas e plataformas)
- **`Space`** — *Roll* com *i-frames*
- **`Clique Esquerdo`** — Ataque fraco (aperte de novo no final para o combo `AttackLight2`)
- **`E` ou `Shift + Clique Esquerdo`** — Ataque pesado
- **`Clique Direito` (segurar)** — Bloqueio
- **`Q`** — *Parry*
- **`Tab` (ou botão do meio do mouse)** — *Lock-On*

---

## 8. Próximos Passos (Roadmap)

1. **Rigging e Animações (Mixamo → `hollow_rigged.glb`):**
   - Subir `assets/hollow_base/output/hollow_base_for_mixamo.fbx` em https://www.mixamo.com e baixar em `FBX Binary` (`In Place` marcado em movimento/roll):
     - `Idle.fbx` *(With Skin)*
     - `Move.fbx`, `Roll.fbx`, `AttackLight.fbx`, `AttackLight2.fbx`, `AttackHeavy.fbx`, `Block.fbx`, `Parry.fbx`, `Hitstun.fbx`, `Parried.fbx`, `Dead.fbx` *(Without Skin)*
   - Juntar tudo no Blender em um único `hollow_rigged.glb`, plugar o `AnimationMixer` no Three.js sincronizado aos ticks do `core-sim` e prender espada/escudo nos ossos `RightHand` / `LeftHand`.
2. **Fase 2 — Builds & Equipamentos Modulares:**
   - Armas extras (espadão, lança, adaga) e armaduras modulares usando o mesmo esqueleto base + UI de montagem de build.
3. **Evoluções Técnicas:**
   - Upgrade de transporte para **WebTransport / QUIC (`wtransport`)**.
   - **Áudio / SFX** (impacto metálico, *parry*, quebra de guarda, passos na pedra).
   - **Web Worker** para o `wasm-client` caso o número de lutadores por sala cresça bastante.
