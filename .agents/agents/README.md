# Estúdio de Agentes — JackSouls (Hierarquia em 4 Níveis)

Adaptado do Hub Central `FPKZ/Skils` seguindo as 5 Leis do Arquiteto de Agentes (SRP, Ferramentas Mínimas, Skills Vinculadas, Regras de Ouro e Handoff Padronizado).

## Organograma

| Nível | Agente | Papel | Origem |
| :--- | :--- | :--- | :--- |
| **Nível 0** | **Agente 0 / Arquiteto** | Orquestração global e evolução de agentes | Hub Central (`~/.gemini/agents/`) |
| **Nível 1** | **Game Designer "Atlas"** | Discovery, balanceamento de frames, regras e `SPEC.md` (proibido codar) | Hub Central (`consultor.md`) |
| **Nível 2** | **Game Tech Lead "Nexus"** | Planos atômicos, TDD, governança de performance e coordenação | Hub Central (`tech-lead.md`) |
| **Nível 3** | **Kinetix** | Mecânica de Combate & Física Determinística (`core-sim`, `wasm-client`) | `./kinetix.md` |
| **Nível 3** | **Forge** | Servidor Autoritativo & Netcode (`crates/server`) | `./forge.md` |
| **Nível 3** | **Monolith** | Level Design & Geometria de Arena (`data/arenas.json`, colliders) | `./monolith.md` |
| **Nível 3** | **Chroma** | Texturas, Materiais Low-Poly, Shaders & Iluminação Dark Fantasy | `./chroma.md` |
| **Nível 3** | **Vektor** | Cliente 3D Three.js, Personagem Base, Câmera/*Lock-on* & HUD | `./vektor.md` |
| **Nível 4** | **Auditor QA "Sentinel"** | Auditoria de tick (< 2ms), FPS/VRAM, determinismo e evidências | Hub Central (`quality-auditor.md`) |
| **Nível 4** | **Investigador "Cipher"** | Garimpo técnico profundo para bugs obscuros de Rust/Rapier/WebGL | Hub Central (`investigator-cipher.md`) |
