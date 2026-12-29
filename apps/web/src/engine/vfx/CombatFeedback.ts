import * as THREE from 'three';

export type FeedbackKind = 'HIT' | 'CRITICAL' | 'BLOCK' | 'PARRY' | 'GUARD_BREAK';

interface Spark {
  vx: number;
  vy: number;
  vz: number;
  life: number;
}

const SPARK_COUNT = 18;

/**
 * Agente Chroma + Vektor — Hitstop, camera shake e explosão reciclada de faíscas (zero GC).
 */
export class CombatFeedback {
  public readonly group = new THREE.Group();
  public readonly shakeOffset = new THREE.Vector3();

  private hitstopMs = 0;
  private shakeStrength = 0;
  private readonly positions = new Float32Array(SPARK_COUNT * 3);
  private readonly sparks: Spark[] = [];
  private readonly geometry = new THREE.BufferGeometry();
  private readonly material = new THREE.PointsMaterial({
    color: 0xffaa44,
    size: 0.22,
    transparent: true,
    opacity: 0.95,
    depthWrite: false,
  });
  private readonly points: THREE.Points;

  constructor() {
    for (let i = 0; i < SPARK_COUNT; i++) {
      this.sparks.push({ vx: 0, vy: 0, vz: 0, life: 0 });
      this.positions[i * 3 + 1] = -99;
    }
    this.geometry.setAttribute('position', new THREE.BufferAttribute(this.positions, 3));
    this.points = new THREE.Points(this.geometry, this.material);
    this.points.frustumCulled = false;
    this.group.add(this.points);
  }

  public isHitstopActive(): boolean {
    return this.hitstopMs > 0;
  }

  public trigger(kind: FeedbackKind, x: number, y: number, z: number): void {
    switch (kind) {
      case 'PARRY':
        this.hitstopMs = 95;
        this.shakeStrength = 0.28;
        this.material.color.setHex(0xffe07d);
        break;
      case 'GUARD_BREAK':
        this.hitstopMs = 95;
        this.shakeStrength = 0.34;
        this.material.color.setHex(0xffb347);
        break;
      case 'CRITICAL':
        this.hitstopMs = 85;
        this.shakeStrength = 0.32;
        this.material.color.setHex(0xff3b2f);
        break;
      case 'BLOCK':
        this.hitstopMs = 55;
        this.shakeStrength = 0.14;
        this.material.color.setHex(0x9bd2ff);
        break;
      case 'HIT':
        this.hitstopMs = 55;
        this.shakeStrength = 0.18;
        this.material.color.setHex(0xff5a36);
        break;
    }

    for (let i = 0; i < SPARK_COUNT; i++) {
      const angle = (i / SPARK_COUNT) * Math.PI * 2 + Math.random() * 0.35;
      const speed = 3.2 + Math.random() * 4.5;
      this.sparks[i] = {
        vx: Math.cos(angle) * speed,
        vy: 1.5 + Math.random() * 4.2,
        vz: Math.sin(angle) * speed,
        life: 0.32 + Math.random() * 0.16,
      };
      this.positions[i * 3] = x;
      this.positions[i * 3 + 1] = y + 1.1;
      this.positions[i * 3 + 2] = z;
    }
    this.geometry.getAttribute('position').needsUpdate = true;
  }

  public update(dt: number): void {
    if (this.hitstopMs > 0) {
      this.hitstopMs = Math.max(0, this.hitstopMs - dt * 1000);
    }

    if (this.shakeStrength > 0.004) {
      this.shakeOffset.set(
        (Math.random() - 0.5) * this.shakeStrength,
        (Math.random() - 0.5) * this.shakeStrength,
        (Math.random() - 0.5) * this.shakeStrength,
      );
      this.shakeStrength *= Math.max(0, 1 - dt * 14);
    } else {
      this.shakeStrength = 0;
      this.shakeOffset.set(0, 0, 0);
    }

    let dirty = false;
    for (let i = 0; i < SPARK_COUNT; i++) {
      const s = this.sparks[i];
      if (s.life <= 0) continue;
      dirty = true;
      s.life -= dt;
      s.vy -= 12 * dt;
      const idx = i * 3;
      this.positions[idx] += s.vx * dt;
      this.positions[idx + 1] += s.vy * dt;
      this.positions[idx + 2] += s.vz * dt;
      if (s.life <= 0) {
        this.positions[idx + 1] = -99;
      }
    }
    if (dirty) {
      this.geometry.getAttribute('position').needsUpdate = true;
    }
  }

  public dispose(): void {
    this.geometry.dispose();
    this.material.dispose();
  }
}
