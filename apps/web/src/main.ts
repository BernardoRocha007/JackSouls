import * as THREE from 'three';
import './styles.css';
import {
  applyDarkFantasyAtmosphere,
  createAshParticles,
  createDarkFantasyPalette,
} from './engine/materials/darkFantasyPalette';
import { buildRuinasDaFenda } from './engine/arena/buildRuinasDaFenda';
import { BaseFighterRig, type VisualCombatState } from './engine/character/BaseFighterRig';
import { ThirdPersonCamera, type LockCandidate } from './engine/camera/ThirdPersonCamera';
import { CombatFeedback } from './engine/vfx/CombatFeedback';
import { NetSession, type CombatEventView, type ModeCode } from './net/NetSession';

const FIXED_DT = 1 / 60;

const container = document.getElementById('viewport')!;
const hpFill = document.getElementById('hp-fill')!;
const stFill = document.getElementById('st-fill')!;
const stateBadge = document.getElementById('state-badge')!;
const netBadge = document.getElementById('net-badge')!;
const perfBadge = document.getElementById('perf-badge')!;
const eventBanner = document.getElementById('event-banner')!;
const modeButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('.mode-btn'));

const renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' });
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
container.appendChild(renderer.domElement);

const scene = new THREE.Scene();
applyDarkFantasyAtmosphere(scene);

const camera = new THREE.PerspectiveCamera(58, window.innerWidth / window.innerHeight, 0.1, 140);
const tpCam = new ThirdPersonCamera();

const palette = createDarkFantasyPalette();
const arena = buildRuinasDaFenda(palette);
scene.add(arena.group);

const ash = createAshParticles(120);
scene.add(ash.points);

const feedback = new CombatFeedback();
scene.add(feedback.group);

const playerRig = new BaseFighterRig(0x6d7582, false);
scene.add(playerRig.root);

const remoteRigs = new Map<number, BaseFighterRig>();
const session = new NetSession();

let bannerTimer: number | null = null;
function showBanner(text: string, danger = false): void {
  eventBanner.textContent = text;
  eventBanner.classList.toggle('danger', danger);
  eventBanner.classList.add('visible');
  if (bannerTimer !== null) clearTimeout(bannerTimer);
  bannerTimer = window.setTimeout(() => {
    eventBanner.classList.remove('visible');
  }, 1400);
}

let lastNetStatus = '';
session.onStatusChange = (status) => {
  if (status !== lastNetStatus) {
    netBadge.textContent = status;
    lastNetStatus = status;
  }
};

session.onEvent = (ev: CombatEventView) => {
  if (ev.Parried) {
    const pos =
      ev.Parried.defender === session.localId ? session.localFighter : getRemotePos(ev.Parried.defender);
    feedback.trigger('PARRY', pos.x, pos.y, pos.z);
    showBanner('PARRY!');
  } else if (ev.GuardBroken) {
    const pos =
      ev.GuardBroken.target === session.localId
        ? session.localFighter
        : getRemotePos(ev.GuardBroken.target);
    feedback.trigger('GUARD_BREAK', pos.x, pos.y, pos.z);
    showBanner('GUARDA QUEBRADA');
  } else if (ev.FighterDied) {
    if (ev.FighterDied.victim === session.localId) {
      showBanner('VOCÊ MORREU', true);
    } else if (ev.FighterDied.killer === session.localId) {
      showBanner('INIMIGO ABATIDO');
    }
  } else if (ev.Blocked) {
    const pos =
      ev.Blocked.target === session.localId ? session.localFighter : getRemotePos(ev.Blocked.target);
    feedback.trigger('BLOCK', pos.x, pos.y, pos.z);
  } else if (ev.Hit) {
    const pos =
      ev.Hit.target === session.localId ? session.localFighter : getRemotePos(ev.Hit.target);
    feedback.trigger(ev.Hit.critical ? 'CRITICAL' : 'HIT', pos.x, pos.y, pos.z);
  }
};

function getRemotePos(id: number): { x: number; y: number; z: number } {
  const rig = remoteRigs.get(id);
  if (rig) {
    return { x: rig.root.position.x, y: rig.root.position.y, z: rig.root.position.z };
  }
  return session.localFighter;
}

// Bot-dummy local para treino quando offline
const dummyRig = new BaseFighterRig(0x7c3b36, true);
dummyRig.root.position.set(6, arena.sampleHeight(6, 0), 0);
dummyRig.root.rotation.y = -Math.PI * 0.5;
scene.add(dummyRig.root);

const keys = new Set<string>();
const actionQueue: number[] = []; // 1=Light, 2=Heavy, 3=Roll, 4=BlockStart, 5=BlockEnd, 6=Parry
let blockingHeld = false;

function pushAction(code: number): void {
  if (actionQueue.length < 4) {
    actionQueue.push(code);
  }
}

modeButtons.forEach((btn) => {
  btn.addEventListener('click', () => {
    const mode = Number(btn.dataset.mode) as ModeCode;
    modeButtons.forEach((b) => b.classList.toggle('active', b === btn));
    void session.connect(mode);
  });
});

window.addEventListener('keydown', (e) => {
  const code = e.code;
  keys.add(code);
  if (code === 'Tab') {
    e.preventDefault();
    tpCam.toggleLockOn(session.localFighter.x, session.localFighter.z, gatherLockCandidates());
  } else if (code === 'Space') {
    e.preventDefault();
    pushAction(3);
  } else if (code === 'KeyE') {
    pushAction(2);
  } else if (code === 'KeyQ') {
    pushAction(6);
  } else if (code === 'KeyF') {
    const next = playerRig.getStance() === 'sword_shield' ? 'great_sword' : 'sword_shield';
    playerRig.setStance(next);
    showBanner(next === 'great_sword' ? '2 MÃOS (SEM ESCUDO)' : 'ESPADA & ESCUDO');
  }
});

window.addEventListener('keyup', (e) => keys.delete(e.code));

window.addEventListener('blur', () => {
  keys.clear();
  if (blockingHeld) {
    blockingHeld = false;
    pushAction(5);
  }
});

renderer.domElement.addEventListener('mousedown', (e) => {
  if (document.pointerLockElement !== renderer.domElement && e.button === 0) {
    renderer.domElement.requestPointerLock?.();
  }
  if (e.button === 0) {
    pushAction(e.shiftKey ? 2 : 1);
  } else if (e.button === 1) {
    e.preventDefault();
    tpCam.toggleLockOn(session.localFighter.x, session.localFighter.z, gatherLockCandidates());
  } else if (e.button === 2) {
    if (!blockingHeld) {
      blockingHeld = true;
      pushAction(4);
    }
  }
});

window.addEventListener('mouseup', (e) => {
  if (e.button === 2 && blockingHeld) {
    blockingHeld = false;
    pushAction(5);
  }
});
window.addEventListener('contextmenu', (e) => e.preventDefault());

window.addEventListener('mousemove', (e) => {
  if (document.pointerLockElement === renderer.domElement || e.buttons === 4) {
    tpCam.handleMouseMove(e.movementX, e.movementY);
  }
});

window.addEventListener('resize', () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
});

function gatherLockCandidates(): LockCandidate[] {
  const list: LockCandidate[] = [];
  if (session.online) {
    const sampled = session.interpolator.sample(performance.now());
    for (const r of sampled.values()) {
      list.push({ id: r.id, x: r.x, y: r.y, z: r.z, hp: r.hp });
    }
  } else {
    list.push({
      id: 999,
      x: dummyRig.root.position.x,
      y: dummyRig.root.position.y,
      z: dummyRig.root.position.z,
      hp: 100,
    });
  }
  return list;
}

// Fallback TS caso o pacote WASM ainda não tenha sido compilado
const fallbackLocal = {
  x: -8,
  y: 0,
  z: 0,
  vy: 0,
  yaw: Math.PI * 0.5,
  stamina: 100,
  state: 'Idle' as VisualCombatState,
  stateTick: 0,
  durationTicks: 0,
};

function stepFallback(mx: number, mz: number, yaw: number, actionCode: number): void {
  const committed =
    fallbackLocal.state === 'Roll' ||
    fallbackLocal.state === 'AttackLight' ||
    fallbackLocal.state === 'AttackHeavy' ||
    fallbackLocal.state === 'Parry';

  if (committed) {
    fallbackLocal.stateTick += 1;
    if (fallbackLocal.stateTick >= fallbackLocal.durationTicks) {
      fallbackLocal.state = 'Idle';
      fallbackLocal.stateTick = 0;
      fallbackLocal.durationTicks = 0;
    }
  } else {
    if (actionCode === 3 && fallbackLocal.stamina >= 22) {
      fallbackLocal.stamina -= 22;
      fallbackLocal.state = 'Roll';
      fallbackLocal.stateTick = 0;
      fallbackLocal.durationTicks = 28;
    } else if (actionCode === 1 && fallbackLocal.stamina >= 18) {
      fallbackLocal.stamina -= 18;
      fallbackLocal.state = 'AttackLight';
      fallbackLocal.stateTick = 0;
      fallbackLocal.durationTicks = 30;
    } else if (actionCode === 2 && fallbackLocal.stamina >= 34) {
      fallbackLocal.stamina -= 34;
      fallbackLocal.state = 'AttackHeavy';
      fallbackLocal.stateTick = 0;
      fallbackLocal.durationTicks = 50;
    } else if (actionCode === 6 && fallbackLocal.stamina >= 16) {
      fallbackLocal.stamina -= 16;
      fallbackLocal.state = 'Parry';
      fallbackLocal.stateTick = 0;
      fallbackLocal.durationTicks = 36;
    } else if (blockingHeld) {
      fallbackLocal.state = 'Block';
    } else if (Math.hypot(mx, mz) > 0.05) {
      fallbackLocal.state = 'Move';
    } else {
      fallbackLocal.state = 'Idle';
    }
    fallbackLocal.yaw = yaw;
  }

  const speed =
    fallbackLocal.state === 'Roll'
      ? 9.2
      : fallbackLocal.state === 'Block'
        ? 2.4
        : fallbackLocal.state === 'Move'
          ? 5.4
          : 0;
  if (fallbackLocal.state === 'Roll') {
    fallbackLocal.x += Math.sin(fallbackLocal.yaw) * speed * FIXED_DT;
    fallbackLocal.z += Math.cos(fallbackLocal.yaw) * speed * FIXED_DT;
  } else if (speed > 0) {
    fallbackLocal.x += mx * speed * FIXED_DT;
    fallbackLocal.z += mz * speed * FIXED_DT;
  }
  const dist = Math.hypot(fallbackLocal.x, fallbackLocal.z);
  if (dist > 26.2) {
    fallbackLocal.x = (fallbackLocal.x / dist) * 26.2;
    fallbackLocal.z = (fallbackLocal.z / dist) * 26.2;
  }
  const groundY = arena.sampleHeight(fallbackLocal.x, fallbackLocal.z);
  if (fallbackLocal.y > groundY + 0.05) {
    fallbackLocal.vy = Math.max(fallbackLocal.vy - 22 * FIXED_DT, -26);
    fallbackLocal.y = Math.max(groundY, fallbackLocal.y + fallbackLocal.vy * FIXED_DT);
  } else {
    fallbackLocal.y = groundY;
    fallbackLocal.vy = 0;
  }
  const regen =
    fallbackLocal.state === 'Idle' || fallbackLocal.state === 'Move'
      ? 28
      : fallbackLocal.state === 'Block'
        ? 8
        : 0;
  fallbackLocal.stamina = Math.min(100, fallbackLocal.stamina + regen * FIXED_DT);

  session.localFighter.x = fallbackLocal.x;
  session.localFighter.y = fallbackLocal.y;
  session.localFighter.z = fallbackLocal.z;
  session.localFighter.yaw = fallbackLocal.yaw;
  session.localFighter.stamina = fallbackLocal.stamina;
  session.localFighter.state = fallbackLocal.state;
  session.localFighter.stateTick = fallbackLocal.stateTick;
}

let accumulator = 0;
let lastFrameMs = performance.now();
let fpsAccum = 0;
let fpsFrames = 0;
let lastHudHp = -1;
let lastHudSt = -1;
let lastHudState = '';
let lastPerfText = '';
let visualPosInit = false;
const visualLocalPos = new THREE.Vector3();
let visualLocalYaw = Math.PI * 0.5;
const remotePrevPos = new Map<number, { x: number; z: number }>();

void session.connect(0);

function shortAngleLerp(from: number, to: number, alpha: number): number {
  let diff = ((to - from + Math.PI) % (Math.PI * 2)) - Math.PI;
  if (diff < -Math.PI) diff += Math.PI * 2;
  return from + diff * alpha;
}

function animate(nowMs: number): void {
  requestAnimationFrame(animate);
  const dt = Math.min((nowMs - lastFrameMs) / 1000, 0.05);
  lastFrameMs = nowMs;

  arena.updateFlicker(nowMs / 1000);
  ash.update(dt);
  feedback.update(dt);

  const candidates = gatherLockCandidates();
  const lockTarget =
    tpCam.lockTargetId !== null
      ? (candidates.find((c) => c.id === tpCam.lockTargetId) ?? null)
      : null;

  accumulator += dt;
  while (accumulator >= FIXED_DT) {
    accumulator -= FIXED_DT;

    let rx = 0;
    let rz = 0;
    if (keys.has('KeyW')) rz -= 1;
    if (keys.has('KeyS')) rz += 1;
    if (keys.has('KeyA')) rx -= 1;
    if (keys.has('KeyD')) rx += 1;
    const mag = Math.hypot(rx, rz);
    if (mag > 0) {
      rx /= mag;
      rz /= mag;
    }

    const cos = Math.cos(tpCam.yaw);
    const sin = Math.sin(tpCam.yaw);
    const wx = rx * cos + rz * sin;
    const wz = -rx * sin + rz * cos;

    let desiredYaw = session.localFighter.yaw;
    if (lockTarget) {
      desiredYaw = Math.atan2(
        lockTarget.x - session.localFighter.x,
        lockTarget.z - session.localFighter.z,
      );
    } else if (mag > 0) {
      desiredYaw = Math.atan2(wx, wz);
    }

    const act = actionQueue.shift() ?? 0;

    if (
      !session.stepInput(
        wx,
        wz,
        desiredYaw,
        lockTarget ? lockTarget.id : -1,
        act,
      )
    ) {
      stepFallback(wx, wz, desiredYaw, act);
    }
  }

  // Suavização visual do jogador local para eliminar micro-stutter de 60Hz/reconciliação
  const lf = session.localFighter;
  const dxv = lf.x - visualLocalPos.x;
  const dyv = lf.y - visualLocalPos.y;
  const dzv = lf.z - visualLocalPos.z;
  if (!visualPosInit || dxv * dxv + dyv * dyv + dzv * dzv > 16) {
    visualLocalPos.set(lf.x, lf.y, lf.z);
    visualLocalYaw = lf.yaw;
    visualPosInit = true;
  } else {
    const smoothPosAlpha = 1 - Math.exp(-26 * dt);
    const smoothYAlpha = 1 - Math.exp(-20 * dt);
    const smoothYawAlpha = 1 - Math.exp(-22 * dt);
    visualLocalPos.x += dxv * smoothPosAlpha;
    visualLocalPos.y += dyv * smoothYAlpha;
    visualLocalPos.z += dzv * smoothPosAlpha;
    visualLocalYaw = shortAngleLerp(visualLocalYaw, lf.yaw, smoothYawAlpha);
  }

  const localIsMoving =
    keys.has('KeyW') || keys.has('KeyS') || keys.has('KeyA') || keys.has('KeyD');

  playerRig.root.position.copy(visualLocalPos);
  playerRig.root.rotation.y = visualLocalYaw;
  if (!feedback.isHitstopActive()) {
    playerRig.applyPose(lf.state, lf.stateTick, localIsMoving);
    playerRig.update(dt);
  }

  // Atualiza lutadores remotos interpolados (ou dummy local quando offline)
  let totalFighters = 1;
  if (session.online) {
    dummyRig.root.visible = false;
    const sampled = session.interpolator.sample(nowMs);
    totalFighters += sampled.size;

    for (const [id, rig] of remoteRigs) {
      if (!sampled.has(id)) {
        scene.remove(rig.root);
        rig.dispose();
        remoteRigs.delete(id);
        remotePrevPos.delete(id);
      }
    }
    for (const [id, rf] of sampled) {
      let rig = remoteRigs.get(id);
      if (!rig) {
        rig = new BaseFighterRig(0x8c3a32, true);
        scene.add(rig.root);
        remoteRigs.set(id, rig);
      }
      const prev = remotePrevPos.get(id);
      const remoteMoving = prev ? Math.hypot(rf.x - prev.x, rf.z - prev.z) > 0.005 : false;
      remotePrevPos.set(id, { x: rf.x, z: rf.z });

      rig.root.position.set(rf.x, rf.y, rf.z);
      rig.root.rotation.y = rf.yaw;
      rig.setHpRatio(rf.hp / Math.max(1, rf.maxHp), camera);
      if (!feedback.isHitstopActive()) {
        rig.applyPose(rf.state as VisualCombatState, rf.stateTick, remoteMoving);
        rig.update(dt);
      }
    }
  } else {
    dummyRig.root.visible = true;
    dummyRig.setHpRatio(1, camera);
    dummyRig.applyPose('Idle', 0, false);
    dummyRig.update(dt);
    totalFighters = 2;
  }

  tpCam.update(
    camera,
    visualLocalPos.x,
    visualLocalPos.y,
    visualLocalPos.z,
    lockTarget,
    arena.sampleHeight,
    feedback.shakeOffset,
    dt,
  );

  // Dirty-checking no HUD
  const hpInt = Math.round((lf.hp / Math.max(1, lf.maxHp)) * 100);
  const stInt = Math.round((lf.stamina / Math.max(1, lf.maxStamina)) * 100);
  if (hpInt !== lastHudHp) {
    hpFill.style.width = `${hpInt}%`;
    lastHudHp = hpInt;
  }
  if (stInt !== lastHudSt) {
    stFill.style.width = `${stInt}%`;
    lastHudSt = stInt;
  }
  const stateText = lockTarget ? `${lf.state} · LOCK` : lf.state;
  if (stateText !== lastHudState) {
    stateBadge.textContent = stateText;
    lastHudState = stateText;
  }

  fpsAccum += dt;
  fpsFrames += 1;
  if (fpsAccum >= 0.5) {
    const fps = Math.round(fpsFrames / fpsAccum);
    const nextPerf = `${fps} FPS · ${totalFighters} lutadores`;
    if (nextPerf !== lastPerfText) {
      perfBadge.textContent = nextPerf;
      lastPerfText = nextPerf;
    }
    fpsAccum = 0;
    fpsFrames = 0;
  }

  renderer.render(scene, camera);
}

requestAnimationFrame(animate);

window.addEventListener('beforeunload', () => {
  session.disconnect();
  arena.dispose();
  palette.dispose();
  ash.dispose();
  feedback.dispose();
  playerRig.dispose();
  dummyRig.dispose();
  for (const r of remoteRigs.values()) r.dispose();
  renderer.dispose();
});
