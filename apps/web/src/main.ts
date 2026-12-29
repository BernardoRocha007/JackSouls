import * as THREE from 'three';
import './styles.css';
import {
  applyDarkFantasyAtmosphere,
  createDarkFantasyPalette,
} from './engine/materials/darkFantasyPalette';
import { buildRuinasDaFenda } from './engine/arena/buildRuinasDaFenda';
import { BaseFighterRig, type VisualCombatState } from './engine/character/BaseFighterRig';

const container = document.getElementById('viewport')!;
const hpFill = document.getElementById('hp-fill')!;
const stFill = document.getElementById('st-fill')!;
const stateBadge = document.getElementById('state-badge')!;

const renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' });
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
container.appendChild(renderer.domElement);

const scene = new THREE.Scene();
applyDarkFantasyAtmosphere(scene);

const camera = new THREE.PerspectiveCamera(58, window.innerWidth / window.innerHeight, 0.1, 140);

const palette = createDarkFantasyPalette();
const arena = buildRuinasDaFenda(palette);
scene.add(arena.group);

// Personagem base do jogador + boneco-alvo de sparring no pátio central
const playerRig = new BaseFighterRig(0x6d7582);
scene.add(playerRig.root);

const dummyRig = new BaseFighterRig(0x7c3b36);
dummyRig.root.position.set(6, arena.sampleHeight(6, 0), 0);
dummyRig.root.rotation.y = -Math.PI * 0.5;
scene.add(dummyRig.root);

// Estado local de validação imediata (será substituído por wasm-client + WebSocket server)
const keys = new Set<string>();
let lockOn = false;
let cameraYaw = 0;
const player = {
  x: -8,
  y: 0,
  z: 0,
  vy: 0,
  yaw: Math.PI * 0.5,
  hp: 100,
  stamina: 100,
  state: 'IDLE' as VisualCombatState,
  timer: 0,
  duration: 0,
  blocking: false,
};

let lastHudHp = -1;
let lastHudSt = -1;
let lastHudState = '';

window.addEventListener('keydown', (e) => {
  const code = e.code;
  keys.add(code);
  if (code === 'Tab') {
    e.preventDefault();
    lockOn = !lockOn;
  } else if (code === 'Space') {
    e.preventDefault();
    triggerAction('ROLL', 0.46, 22);
  } else if (code === 'KeyE') {
    triggerAction('ATTACK_HEAVY', 0.82, 34);
  } else if (code === 'KeyQ') {
    triggerAction('PARRY', 0.58, 16);
  }
});

window.addEventListener('keyup', (e) => keys.delete(e.code));

renderer.domElement.addEventListener('mousedown', (e) => {
  if (e.button === 0) {
    if (e.shiftKey) triggerAction('ATTACK_HEAVY', 0.82, 34);
    else triggerAction('ATTACK_LIGHT', 0.5, 18);
  } else if (e.button === 2) {
    player.blocking = true;
  }
});

window.addEventListener('mouseup', (e) => {
  if (e.button === 2) player.blocking = false;
});
window.addEventListener('contextmenu', (e) => e.preventDefault());

window.addEventListener('mousemove', (e) => {
  if (!lockOn && e.buttons === 4) {
    cameraYaw -= e.movementX * 0.005;
  }
});

window.addEventListener('resize', () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
});

function triggerAction(next: VisualCombatState, durationSec: number, staminaCost: number): void {
  const canAct = player.state === 'IDLE' || player.state === 'MOVE' || player.state === 'BLOCK';
  if (!canAct || player.stamina < staminaCost) return;
  player.stamina -= staminaCost;
  player.state = next;
  player.timer = 0;
  player.duration = durationSec;
}

const clock = new THREE.Clock();

function animate(): void {
  requestAnimationFrame(animate);
  const dt = Math.min(clock.getDelta(), 0.05);

  const committed =
    player.state === 'ROLL' ||
    player.state === 'ATTACK_LIGHT' ||
    player.state === 'ATTACK_HEAVY' ||
    player.state === 'PARRY';

  if (committed) {
    player.timer += dt;
    if (player.timer >= player.duration) {
      player.state = 'IDLE';
      player.timer = 0;
      player.duration = 0;
    }
  }

  let mx = 0;
  let mz = 0;
  if (keys.has('KeyW')) mz -= 1;
  if (keys.has('KeyS')) mz += 1;
  if (keys.has('KeyA')) mx -= 1;
  if (keys.has('KeyD')) mx += 1;

  const mag = Math.hypot(mx, mz);
  if (mag > 0) {
    mx /= mag;
    mz /= mag;
  }

  // Vetor relativo à câmera
  const cos = Math.cos(cameraYaw);
  const sin = Math.sin(cameraYaw);
  const wx = mx * cos + mz * sin;
  const wz = -mx * sin + mz * cos;

  if (!committed) {
    if (player.blocking) player.state = 'BLOCK';
    else if (mag > 0) player.state = 'MOVE';
    else player.state = 'IDLE';
  }

  const speed =
    player.state === 'ROLL' ? 9.2 : player.state === 'BLOCK' ? 2.4 : player.state === 'MOVE' ? 5.6 : 0;

  if (player.state === 'ROLL') {
    player.x += Math.sin(player.yaw) * speed * dt;
    player.z += Math.cos(player.yaw) * speed * dt;
  } else if (speed > 0) {
    player.x += wx * speed * dt;
    player.z += wz * speed * dt;
    if (!lockOn) {
      player.yaw = Math.atan2(wx, wz);
    }
  }

  if (lockOn) {
    player.yaw = Math.atan2(dummyRig.root.position.x - player.x, dummyRig.root.position.z - player.z);
    cameraYaw = THREE.MathUtils.lerp(cameraYaw, player.yaw + Math.PI, 0.08);
  }

  // Limite circular da arena + terreno inclinado/plataformas
  const dist = Math.hypot(player.x, player.z);
  if (dist > 26.2) {
    player.x = (player.x / dist) * 26.2;
    player.z = (player.z / dist) * 26.2;
  }

  const groundY = arena.sampleHeight(player.x, player.z);
  if (player.y > groundY + 0.05) {
    player.vy = Math.max(player.vy - 22 * dt, -26);
    player.y = Math.max(groundY, player.y + player.vy * dt);
  } else {
    player.y = groundY;
    player.vy = 0;
  }

  // Regeneração de stamina
  const regen = player.state === 'IDLE' || player.state === 'MOVE' ? 28 : player.state === 'BLOCK' ? 8 : 0;
  player.stamina = Math.min(100, player.stamina + regen * dt);

  playerRig.root.position.set(player.x, player.y, player.z);
  playerRig.root.rotation.y = player.yaw;
  playerRig.applyPose(player.state, player.duration > 0 ? player.timer / player.duration : 0);

  // Câmera terceira pessoa suave
  const camTarget = new THREE.Vector3(player.x, player.y + 1.6, player.z);
  const desiredCam = new THREE.Vector3(
    player.x + Math.sin(cameraYaw) * 6.8,
    player.y + 3.8,
    player.z + Math.cos(cameraYaw) * 6.8,
  );
  camera.position.lerp(desiredCam, 0.12);
  camera.lookAt(camTarget);

  // Dirty-checking no HUD (zero manipulação desnecessária de DOM)
  const hpInt = Math.round(player.hp);
  const stInt = Math.round(player.stamina);
  if (hpInt !== lastHudHp) {
    hpFill.style.width = `${hpInt}%`;
    lastHudHp = hpInt;
  }
  if (stInt !== lastHudSt) {
    stFill.style.width = `${stInt}%`;
    lastHudSt = stInt;
  }
  if (player.state !== lastHudState) {
    stateBadge.textContent = lockOn ? `${player.state} · LOCK` : player.state;
    lastHudState = player.state;
  }

  renderer.render(scene, camera);
}

animate();
