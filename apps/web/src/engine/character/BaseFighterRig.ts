import * as THREE from 'three';

export type VisualCombatState =
  | 'IDLE'
  | 'MOVE'
  | 'ROLL'
  | 'ATTACK_LIGHT'
  | 'ATTACK_HEAVY'
  | 'BLOCK'
  | 'PARRY'
  | 'AIRBORNE';

/**
 * Agente Vektor — Personagem Base Seco (low-poly articulado com sockets hand_r e hand_l).
 */
export class BaseFighterRig {
  public readonly root = new THREE.Group();
  private readonly torso = new THREE.Group();
  private readonly handR = new THREE.Group();
  private readonly handL = new THREE.Group();
  private readonly geometries: THREE.BufferGeometry[] = [];
  private readonly materials: THREE.Material[] = [];

  constructor(tintHex: number) {
    const bodyMat = new THREE.MeshStandardMaterial({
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
    this.materials.push(bodyMat, steelMat, shieldMat);

    // Pernas / base
    const legsGeom = new THREE.CylinderGeometry(0.28, 0.24, 0.85, 6);
    this.geometries.push(legsGeom);
    const legs = new THREE.Mesh(legsGeom, bodyMat);
    legs.position.y = 0.425;
    legs.castShadow = true;
    this.root.add(legs);

    // Torso + Cabeça
    this.torso.position.y = 0.85;
    this.root.add(this.torso);

    const chestGeom = new THREE.BoxGeometry(0.68, 0.72, 0.38);
    const headGeom = new THREE.OctahedronGeometry(0.24, 1);
    this.geometries.push(chestGeom, headGeom);

    const chest = new THREE.Mesh(chestGeom, bodyMat);
    chest.position.y = 0.36;
    chest.castShadow = true;
    this.torso.add(chest);

    const head = new THREE.Mesh(headGeom, bodyMat);
    head.position.y = 0.94;
    head.castShadow = true;
    this.torso.add(head);

    // Socket mão direita (Espada Longa Base)
    this.handR.position.set(-0.46, 0.44, 0.18);
    this.torso.add(this.handR);

    const bladeGeom = new THREE.BoxGeometry(0.08, 1.35, 0.04);
    const guardGeom = new THREE.BoxGeometry(0.32, 0.06, 0.08);
    this.geometries.push(bladeGeom, guardGeom);

    const blade = new THREE.Mesh(bladeGeom, steelMat);
    blade.position.set(0, 0.55, 0.2);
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
  }

  public applyPose(state: VisualCombatState, progress: number): void {
    this.torso.rotation.set(0, 0, 0);
    this.handR.rotation.set(0, 0, 0);
    this.handL.rotation.set(0, 0, 0);
    this.handL.position.set(0.46, 0.42, 0.24);

    switch (state) {
      case 'ROLL':
        this.torso.rotation.x = progress * Math.PI * 2;
        break;
      case 'ATTACK_LIGHT': {
        const swing = Math.sin(progress * Math.PI);
        this.torso.rotation.y = (0.5 - progress) * 1.1;
        this.handR.rotation.x = -0.7 + swing * 2.1;
        break;
      }
      case 'ATTACK_HEAVY': {
        const windup = progress < 0.45 ? -1.4 * (progress / 0.45) : -1.4 + ((progress - 0.45) / 0.55) * 3.0;
        this.torso.rotation.x = progress > 0.45 ? 0.28 : -0.18;
        this.handR.rotation.x = windup;
        break;
      }
      case 'BLOCK':
        this.handL.position.set(0.18, 0.48, 0.48);
        this.handL.rotation.y = -0.3;
        break;
      case 'PARRY': {
        const sweep = Math.sin(progress * Math.PI);
        this.handL.position.set(0.15 - sweep * 0.45, 0.5, 0.48);
        this.handL.rotation.y = -0.9 * sweep;
        break;
      }
      case 'MOVE':
        this.torso.rotation.x = 0.08;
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
