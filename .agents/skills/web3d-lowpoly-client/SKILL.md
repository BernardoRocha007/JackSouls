---
name: web3d-lowpoly-client
description: Padrões para cliente 3D em Three.js puro com estética low-poly dark fantasy, arena em duas camadas, personagem base modular e gerenciamento rigoroso de GPU.
---

# Web 3D Low-Poly Client (`apps/web`)

## 1. Separação Estrita de Loops
- Loop 3D imperativo puro em `requestAnimationFrame` (Three.js), totalmente desacoplado do DOM/HUD.
- HUD HTML/CSS atualizado apenas por *dirty checking* quando HP, Stamina ou estado de conexão mudam.

## 2. Arena em 2 Camadas & Estética Dark Fantasy
- **Malha Visual:** low-poly com silhueta forte, contraste entre piso e personagens, iluminação direcional + hemisférica + pontos de luz (tochas/braseiros) e `FogExp2`.
- **Malha de Colisão:** sincronizada com `data/arenas.json` (escadas viram rampas suaves na colisão).

## 3. Personagem Base, Câmera e Rede
- Rig/hierarquia base com *sockets* `hand_r` (arma) e `hand_l` (escudo).
- Câmera em terceira pessoa com *lock-on* suave (`lerp`/`slerp`) e proteção contra clipping na arena.
- **Jogador local:** predição via `wasm-client` + reconciliação suave.
- **Jogadores remotos:** interpolação com buffer de ~100 ms no passado.

## 4. Higiene de GPU & Performance
- Meta: **60+ FPS** estáveis.
- Todo `BufferGeometry`, `Material` e `Texture` descartados devem chamar `.dispose()`.
- Reutilizar geometrias/materiais (instancing ou cache compartilhado) para pilares, pedras e tochas.
