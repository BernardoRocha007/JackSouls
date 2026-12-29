---
name: rust-authoritative-netcode
description: Padrões para servidor autoritativo de jogos em Rust com tick 60Hz, transporte plugável, serialização binária postcard e lag compensation limitado.
---

# Rust Authoritative Netcode (`crates/server`)

## 1. Arquitetura de Sala
- Uma tarefa Tokio por sala (`MatchRoom`), sem locks globais compartilhados entre salas.
- Suporte nativo a **FFA** (`team_id: None`) e **Times 1v1/2v2/3v3** (`team_id: Some(u8)`) na mesma estrutura.
- Simulação interna a **60 Hz** (`tokio::time::interval` com `MissedTickBehavior::Skip`); broadcast de snapshots a **20–30 Hz**.

## 2. Protocolo & Serialização
- Serialização binária com `postcard` sobre structs compartilhadas de `core-sim`.
- Cliente envia apenas `InputCmd { seq, move_x, move_z, yaw, lock_on_target, action }`.
- Servidor envia `StateSnapshot { tick, ack_seq, fighters }` + eventos discretos (`CombatEvent`).
- Isolar transporte atrás da trait `NetTransport` (Fase 1: WebSocket via `axum`; evolução futura: `wtransport` / QUIC sem alterar o motor da sala).

## 3. Lag Compensation Seguro
- Manter ring buffer de histórico de posições/estados dos últimos **500 ms** (`30 ticks`).
- **Teto rígido:** nunca compensar latência acima de **150 ms** (`9 ticks`).
- Zero I/O bloqueante dentro do loop da sala. Orçamento alvo: **< 2 ms por tick**.
