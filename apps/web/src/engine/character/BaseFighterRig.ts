import * as THREE from 'three';

export type VisualCombatState =
  | 'Idle'
  | 'Move'
  | 'Airborne'
  | 'Roll'
  | 'AttackLight'
  | 'AttackLight2'
  | 'AttackHeavy'
  | 'Block'
  | 'Parry'
  | 'Hitstun'
  | 'GuardBreak'
  | 'Parried'
  | 'Dead';

/**
 * Agente Vektor — Personagem Base Seco (low-poly articulado com sockets hand_r e hand_l,
 * cues visuais de parry/hitstun/i-frame e barra de vida flutuante para inimigos).
 */
export class BaseFighterRig {
  public readonly root = new THREE.Group();
  private readonly torso = new THREE.Group();
  private readonly handR = new THREE.Group();
  private readonly handL = new THREE.Group();
  private readonly bodyMat: THREE.MeshStandardMaterial;
  private readonly baseColor: THREE.Color;
  private readonly hpBarGroup = new THREE.Group();
  private readonly hpFillMesh: THREE.Mesh | null = null;
  private readonly geometries: THREE.BufferGeometry[] = [];
  private readonly materials: THREE.Material[] = [];

  constructor(tintHex: number, showOverheadHp = false) {
    this.baseColor = new THREE.Color(tintHex);
    this.bodyMat = new THREE.MeshStandardMaterial({
      color: tintHex,
      roughness: 0.72,
      metalness: 0.18,
      flatShading: true,
    });
    const steelMat = new THREE.MeshStandardMaterial({
      color: 0xaab2bf,
      roughness: 0.35,
      metalness: 0.82,
      flatShading: true,
    });
    const shieldMat = new THREE.MeshStandardMaterial({
      color: 0x3f362c,
      roughness: 0.65,
      metalness: 0.45,
      flatShading: true,
    });
    this.materials.push(this.bodyMat, steelMat, shieldMat);

    // Pernas / base
    const legsGeom = new THREE.CylinderGeometry(0.28, 0.24, 0.85, 6);
    this.geometries.push(legsGeom);
    const legs = new THREE.Mesh(legsGeom, this.bodyMat);
    legs.position.y = 0.425;
    legs.castShadow = true;
    this.root.add(legs);

    // Torso + Cabeça
    this.torso.position.y = 0.85;
    this.root.add(this.torso);

    const chestGeom = new THREE.BoxGeometry(0.68, 0.72, 0.38);
    const headGeom = new THREE.OctahedronGeometry(0.24, 1);
    this.geometries.push(chestGeom, headGeom);

    const chest = new THREE.Mesh(chestGeom, this.bodyMat);
    chest.position.y = 0.36;
    chest.castShadow = true;
    this.torso.add(chest);

    const head = new THREE.Mesh(headGeom, this.bodyMat);
    head.position.y = 0.94;
    head.castShadow = true;
    this.torso.add(head);

    // Socket mão direita (Espada Longa Base)
    this.handR.position.set(-0.46, 0.44, 0.18);
    this.torso.add(this.handR);

    const bladeGeom = new THREE.BoxGeometry(0.08, 1.4, 0.04);
    const guardGeom = new THREE.BoxGeometry(0.32, 0.06, 0.08);
    this.geometries.push(bladeGeom, guardGeom);

    const blade = new THREE.Mesh(bladeGeom, steelMat);
    blade.position.set(0, 0.56, 0.2);
    blade.rotation.x = Math.PI * 0.32;
    blade.castShadow = true;
    this.handR.add(blade);

    const guard = new THREE.Mesh(guardGeom, shieldMat);
    guard.position.set(0, 0.04, 0.04);
    this.handR.add(guard);

    // Socket mão esquerda (Escudo Base)
    this.handL.position.set(0.46, 0.42, 0.24);
    this.torso.add(this.handL);

    const shieldGeom = new THREE.BoxGeometry(0.54, 0.72, 0.09);
    this.geometries.push(shieldGeom);
    const shield = new THREE.Mesh(shieldGeom, shieldMat);
    shield.castShadow = true;
    this.handL.add(shield);

    if (showOverheadHp) {
      const bgGeom = new THREE.PlaneGeometry(1.1, 0.11);
      const fillGeom = new THREE.PlaneGeometry(1.06, 0.08);
      const bgMat = new THREE.MeshBasicMaterial({ color: 0x111216, side: THREE.DoubleSide });
      const fillMat = new THREE.MeshBasicMaterial({ color: 0xb82929, side: THREE.DoubleSide });
      this.geometries.push(bgGeom, fillGeom);
      this.materials.push(bgMat, fillMat);

      const bg = new THREE.Mesh(bgGeom, bgMat);
      this.hpFillMesh = new THREE.Mesh(fillGeom, fillMat);
      this.hpFillMesh.position.z = 0.005;
      this.hpBarGroup.add(bg, this.hpFillMesh);
      this.hpBarGroup.position.set(0, 2.28, 0);
      this.root.add(this.hpBarGroup);
    }
  }

  public setHpRatio(ratio: number, camera: THREE.Camera): void {
    if (!this.hpFillMesh) return;
    const clamped = Math.max(0.001, Math.min(1, ratio));
    this.hpFillMesh.scale.x = clamped;
    this.hpFillMesh.position.x = (clamped - 1) * 0.53;
    this.hpBarGroup.lookAt(camera.position);
  }

  public applyPose(state: VisualCombatState, stateTick: number): void {
    this.torso.rotation.set(0, 0, 0);
    this.torso.position.y = 0.85;
    this.handR.rotation.set(0, 0, 0);
    this.handL.rotation.set(0, 0, 0);
    this.handL.position.set(0.46, 0.42, 0.24);
    this.bodyMat.color.copy(this.baseColor);
    this.bodyMat.emissive.setHex(0x000000);

    switch (state) {
      case 'Roll': {
        const p = Math.min(1, stateTick / 28);
        this.torso.rotation.x = p * Math.PI * 2;
        if (stateTick >= 2 && stateTick <= 16) {
          this.bodyMat.emissive.setHex(0x1f2d42); // Cue visual sutil de i-frames
        }
        break;
      }
      case 'AttackLight': {
        const p = Math.min(1, stateTick / 30);
        const swing = Math.sin(p * Math.PI);
        this.torso.rotation.y = (0.5 - p) * 1.15;
        this.handR.rotation.x = -0.75 + swing * 2.25;
        break;
      }
      case 'AttackLight2': {
        const p = Math.min(1, stateTick / 30);
        const swing = Math.sin(p * Math.PI);
        this.torso.rotation.y = (p - 0.5) * 1.3;
        this.handR.rotation.x = -0.9 + swing * 2.4;
        this.handR.rotation.z = -0.45 * swing;
        break;
      }
      case 'AttackHeavy': {
        const p = Math.min(1, stateTick / 50);
        const windup = p < 0.45 ? -1.45 * (p / 0.45) : -1.45 + ((p - 0.45) / 0.55) * 3.1;
        this.torso.rotation.x = p > 0.45 ? 0.3 : -0.2;
        this.handR.rotation.x = windup;
        break;
      }
      case 'Block':
        this.handL.position.set(0.18, 0.48, 0.48);
        this.handL.rotation.y = -0.3;
        break;
      case 'Parry': {
        const p = Math.min(1, stateTick / 36);
        const sweep = Math.sin(p * Math.PI);
        this.handL.position.set(0.15 - sweep * 0.48, 0.5, 0.48);
        this.handL.rotation.y = -0.95 * sweep;
        if (stateTick >= 6 && stateTick < 16) {
          this.bodyMat.emissive.setHex(0x665018); // Cue dourado da janela ativa de parry
        }
        break;
      }
      case 'Hitstun':
        this.torso.rotation.x = -0.32;
        this.bodyMat.emissive.setHex(0x5a1414);
        break;
      case 'Parried':
      case 'GuardBreak':
        this.torso.rotation.x = -0.42;
        this.handR.rotation.z = -0.6;
        this.bodyMat.emissive.setHex(0x6b4b0e);
        break;
      case 'Dead':
        this.torso.rotation.x = -Math.PI * 0.48;
        this.torso.position.y = 0.25;
        break;
      case 'Move':
        this.torso.rotation.x = 0.08;
        break;
      case 'Airborne':
        this.torso.rotation.x = -0.14;
        break;
      default:
        break;
    }
  }

  public dispose(): void {
    for (const g of this.geometries) g.dispose();
    for (const m of this.materials) m.dispose();
  }
}
