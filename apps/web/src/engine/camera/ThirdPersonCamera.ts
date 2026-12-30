import * as THREE from 'three';

export interface LockCandidate {
  id: number;
  x: number;
  y: number;
  z: number;
  hp: number;
}

/**
 * Agente Vektor — Câmera em terceira pessoa com PointerLock, Lock-On inteligente,
 * suavização independente de framerate (zero trepidação) e proteção contra clipping.
 */
export class ThirdPersonCamera {
  public yaw = 0;
  public pitch = 0.24;
  public lockTargetId: number | null = null;

  private readonly targetVec = new THREE.Vector3();
  private readonly smoothTargetVec = new THREE.Vector3();
  private readonly desiredVec = new THREE.Vector3();
  private initialized = false;

  public handleMouseMove(dx: number, dy: number): void {
    if (this.lockTargetId !== null) return;
    this.yaw -= dx * 0.004;
    this.pitch = THREE.MathUtils.clamp(this.pitch + dy * 0.003, -0.15, 0.92);
  }

  public toggleLockOn(
    playerX: number,
    playerZ: number,
    candidates: LockCandidate[],
    maxRange = 22,
  ): number | null {
    if (this.lockTargetId !== null) {
      this.lockTargetId = null;
      return null;
    }

    let bestId: number | null = null;
    let bestDistSq = maxRange * maxRange;
    for (const c of candidates) {
      if (c.hp <= 0) continue;
      const dx = c.x - playerX;
      const dz = c.z - playerZ;
      const dSq = dx * dx + dz * dz;
      if (dSq < bestDistSq) {
        bestDistSq = dSq;
        bestId = c.id;
      }
    }
    this.lockTargetId = bestId;
    return bestId;
  }

  public update(
    camera: THREE.PerspectiveCamera,
    playerX: number,
    playerY: number,
    playerZ: number,
    lockTarget: LockCandidate | null,
    sampleHeight: (x: number, z: number) => number,
    shakeOffset: THREE.Vector3,
    dt = 1 / 60,
  ): void {
    const clampedDt = Math.min(Math.max(dt, 0.001), 0.05);
    const yawAlpha = 1 - Math.exp(-10 * clampedDt);
    const posAlpha = 1 - Math.exp(-14 * clampedDt);
    const targetAlpha = 1 - Math.exp(-18 * clampedDt);

    if (lockTarget && lockTarget.hp > 0) {
      const toTargetYaw = Math.atan2(playerX - lockTarget.x, playerZ - lockTarget.z);
      let diff = ((toTargetYaw - this.yaw + Math.PI) % (Math.PI * 2)) - Math.PI;
      if (diff < -Math.PI) diff += Math.PI * 2;
      this.yaw += diff * yawAlpha;
      this.targetVec.set(
        (playerX + lockTarget.x * 0.35) / 1.35,
        playerY + 1.55,
        (playerZ + lockTarget.z * 0.35) / 1.35,
      );
    } else {
      if (this.lockTargetId !== null) this.lockTargetId = null;
      this.targetVec.set(playerX, playerY + 1.6, playerZ);
    }

    const dist = 6.8;
    const horiz = Math.cos(this.pitch) * dist;
    const cx = playerX + Math.sin(this.yaw) * horiz;
    const cz = playerZ + Math.cos(this.yaw) * horiz;
    const rawY = playerY + 2.3 + Math.sin(this.pitch) * dist;
    const minY = sampleHeight(cx, cz) + 1.1;

    this.desiredVec.set(cx, Math.max(rawY, minY), cz);

    if (!this.initialized) {
      camera.position.copy(this.desiredVec);
      this.smoothTargetVec.copy(this.targetVec);
      this.initialized = true;
    } else {
      camera.position.lerp(this.desiredVec, posAlpha);
      this.smoothTargetVec.lerp(this.targetVec, targetAlpha);
    }

    // Aplica shake sem acumular no vetor base suavizado
    camera.position.add(shakeOffset);
    camera.lookAt(this.smoothTargetVec);
    camera.position.sub(shakeOffset);
  }
}
