import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';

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

let cachedHollowPromise: Promise<THREE.Group> | null = null;

function loadHollowTemplate(): Promise<THREE.Group> {
  if (!cachedHollowPromise) {
    const loader = new GLTFLoader();
    cachedHollowPromise = loader
      .loadAsync('/models/hollow_base.glb')
      .then((gltf) => {
        const template = gltf.scene;
        template.traverse((obj) => {
          if (obj instanceof THREE.Mesh) {
            obj.castShadow = true;
            obj.receiveShadow = true;
          }
        });
        return template;
      })
      .catch((err) => {
        cachedHollowPromise = null;
        throw err;
      });
  }
  return cachedHollowPromise;
}

/**
 * Agente Vektor — Personagem Base do JackSouls.
 * Carrega `/models/hollow_base.glb` (1.75m, A-pose, 745 KB) com cache compartilhado,
 * mantendo as primitivas como fallback instantâneo enquanto o GLB baixa.
 */
export class BaseFighterRig {
  public readonly root = new THREE.Group();
  private readonly torso = new THREE.Group();
  private readonly visualAnchor = new THREE.Group();
  private readonly placeholderGroup = new THREE.Group();
  private readonly handR = new THREE.Group();
  private readonly handL = new THREE.Group();
  private readonly bodyMat: THREE.MeshStandardMaterial;
  private readonly hollowMaterials: THREE.MeshStandardMaterial[] = [];
  private readonly baseColor: THREE.Color;
  private readonly isEnemy: boolean;
  private readonly hpBarGroup = new THREE.Group();
  private readonly hpFillMesh: THREE.Mesh | null = null;
  private readonly geometries: THREE.BufferGeometry[] = [];
  private readonly materials: THREE.Material[] = [];
  private disposed = false;

  constructor(tintHex: number, showOverheadHp = false) {
    this.isEnemy = showOverheadHp;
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

    // Ancora para o corpo inteiro (permite inclinação/roll suave com GLB ou placeholder)
    this.root.add(this.visualAnchor);
    this.visualAnchor.add(this.torso);
    this.torso.add(this.placeholderGroup);

    // Placeholder instantâneo enquanto hollow_base.glb carrega
    const legsGeom = new THREE.CylinderGeometry(0.24, 0.2, 0.85, 6);
    const chestGeom = new THREE.BoxGeometry(0.62, 0.68, 0.32);
    const headGeom = new THREE.OctahedronGeometry(0.22, 1);
    this.geometries.push(legsGeom, chestGeom, headGeom);

    const legs = new THREE.Mesh(legsGeom, this.bodyMat);
    legs.position.y = 0.425;
    legs.castShadow = true;
    this.placeholderGroup.add(legs);

    const chest = new THREE.Mesh(chestGeom, this.bodyMat);
    chest.position.y = 1.2;
    chest.castShadow = true;
    this.placeholderGroup.add(chest);

    const head = new THREE.Mesh(headGeom, this.bodyMat);
    head.position.y = 1.62;
    head.castShadow = true;
    this.placeholderGroup.add(head);

    // Socket mão direita (Espada Longa Base)
    this.handR.position.set(-0.44, 1.06, 0.16);
    this.torso.add(this.handR);

    const bladeGeom = new THREE.BoxGeometry(0.08, 1.38, 0.04);
    const guardGeom = new THREE.BoxGeometry(0.32, 0.06, 0.08);
    this.geometries.push(bladeGeom, guardGeom);

    const blade = new THREE.Mesh(bladeGeom, steelMat);
    blade.position.set(0, 0.54, 0.22);
    blade.rotation.x = Math.PI * 0.32;
    blade.castShadow = true;
    this.handR.add(blade);

    const guard = new THREE.Mesh(guardGeom, shieldMat);
    guard.position.set(0, 0.04, 0.04);
    this.handR.add(guard);

    // Socket mão esquerda (Escudo Base)
    this.handL.position.set(0.44, 1.04, 0.22);
    this.torso.add(this.handL);

    const shieldGeom = new THREE.BoxGeometry(0.52, 0.7, 0.08);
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
      this.hpBarGroup.position.set(0, 2.15, 0);
      this.root.add(this.hpBarGroup);
    }

    // Carrega o modelo Hollow final e substitui o placeholder assim que pronto
    void loadHollowTemplate()
      .then((template) => {
        if (this.disposed) return;
        const clone = template.clone(true);
        clone.traverse((obj) => {
          if (obj instanceof THREE.Mesh) {
            const origMat = obj.material;
            if (origMat instanceof THREE.MeshStandardMaterial) {
              const m = origMat.clone();
              m.roughness = 0.82;
              m.metalness = 0.06;
              this.hollowMaterials.push(m);
              this.materials.push(m);
              obj.material = m;
            }
          }
        });
        this.placeholderGroup.visible = false;
        this.torso.add(clone);
      })
      .catch(() => {
        // Mantém placeholder se o GLB não estiver acessível
      });
  }

  public setHpRatio(ratio: number, camera: THREE.Camera): void {
    if (!this.hpFillMesh) return;
    const clamped = Math.max(0.001, Math.min(1, ratio));
    this.hpFillMesh.scale.x = clamped;
    this.hpFillMesh.position.x = (clamped - 1) * 0.53;
    this.hpBarGroup.lookAt(camera.position);
  }

  private setEmissive(hex: number): void {
    this.bodyMat.emissive.setHex(hex);
    for (const m of this.hollowMaterials) {
      m.emissive.setHex(hex);
      m.emissiveIntensity = hex === 0x000000 ? 0 : 0.45;
    }
  }

  public applyPose(state: VisualCombatState, stateTick: number): void {
    this.torso.rotation.set(0, 0, 0);
    this.torso.position.set(0, 0, 0);
    this.handR.rotation.set(0, 0, 0);
    this.handL.rotation.set(0, 0, 0);
    this.handR.position.set(-0.44, 1.06, 0.16);
    this.handL.position.set(0.44, 1.04, 0.22);
    this.bodyMat.color.copy(this.baseColor);
    this.setEmissive(this.isEnemy ? 0x1e0707 : 0x000000);

    switch (state) {
      case 'Roll': {
        const p = Math.min(1, stateTick / 28);
        this.torso.position.y = Math.sin(p * Math.PI) * 0.25;
        this.torso.rotation.x = p * Math.PI * 2;
        if (stateTick >= 2 && stateTick <= 16) {
          this.setEmissive(0x284066); // Cue sutil de i-frames
        }
        break;
      }
      case 'AttackLight': {
        const p = Math.min(1, stateTick / 30);
        const swing = Math.sin(p * Math.PI);
        this.torso.rotation.y = (0.5 - p) * 0.9;
        this.handR.rotation.x = -0.75 + swing * 2.25;
        break;
      }
      case 'AttackLight2': {
        const p = Math.min(1, stateTick / 30);
        const swing = Math.sin(p * Math.PI);
        this.torso.rotation.y = (p - 0.5) * 1.05;
        this.handR.rotation.x = -0.9 + swing * 2.4;
        this.handR.rotation.z = -0.45 * swing;
        break;
      }
      case 'AttackHeavy': {
        const p = Math.min(1, stateTick / 50);
        const windup =
          p < 0.45 ? -1.45 * (p / 0.45) : -1.45 + ((p - 0.45) / 0.55) * 3.1;
        this.torso.rotation.x = p > 0.45 ? 0.24 : -0.14;
        this.handR.rotation.x = windup;
        break;
      }
      case 'Block':
        this.handL.position.set(0.16, 1.16, 0.46);
        this.handL.rotation.y = -0.3;
        break;
      case 'Parry': {
        const p = Math.min(1, stateTick / 36);
        const sweep = Math.sin(p * Math.PI);
        this.handL.position.set(0.14 - sweep * 0.46, 1.18, 0.46);
        this.handL.rotation.y = -0.95 * sweep;
        if (stateTick >= 6 && stateTick < 16) {
          this.setEmissive(0x886b1a); // Cue dourado da janela ativa de parry
        }
        break;
      }
      case 'Hitstun':
        this.torso.rotation.x = -0.26;
        this.setEmissive(0x7a1818);
        break;
      case 'Parried':
      case 'GuardBreak':
        this.torso.rotation.x = -0.36;
        this.handR.rotation.z = -0.6;
        this.setEmissive(0x8c6312);
        break;
      case 'Dead':
        this.torso.rotation.x = -Math.PI * 0.48;
        this.torso.position.y = 0.16;
        break;
      case 'Move':
        this.torso.rotation.x = 0.06;
        break;
      case 'Airborne':
        this.torso.rotation.x = -0.12;
        break;
      default:
        break;
    }
  }

  public dispose(): void {
    this.disposed = true;
    for (const g of this.geometries) g.dispose();
    for (const m of this.materials) m.dispose();
  }
}
