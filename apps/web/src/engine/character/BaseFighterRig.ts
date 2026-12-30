import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { clone as cloneSkinned } from 'three/examples/jsm/utils/SkeletonUtils.js';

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

export type WeaponStance = 'sword_shield' | 'great_sword';

interface RiggedTemplate {
  scene: THREE.Group;
  animations: THREE.AnimationClip[];
}

let cachedRiggedPromise: Promise<RiggedTemplate> | null = null;
let cachedSwordPromise: Promise<THREE.Group> | null = null;
let cachedShieldPromise: Promise<THREE.Group> | null = null;

function loadStaticPropTemplate(url: string): Promise<THREE.Group> {
  const loader = new GLTFLoader();
  return loader.loadAsync(url).then((gltf) => {
    gltf.scene.traverse((obj) => {
      if (obj instanceof THREE.Mesh) {
        obj.castShadow = true;
        obj.receiveShadow = true;
      }
    });
    return gltf.scene;
  });
}

function loadSwordTemplate(): Promise<THREE.Group> {
  if (!cachedSwordPromise) {
    cachedSwordPromise = loadStaticPropTemplate('/models/iron_longsword.glb?v=1').catch((err) => {
      cachedSwordPromise = null;
      throw err;
    });
  }
  return cachedSwordPromise;
}

function loadShieldTemplate(): Promise<THREE.Group> {
  if (!cachedShieldPromise) {
    cachedShieldPromise = loadStaticPropTemplate('/models/round_shield.glb?v=1').catch((err) => {
      cachedShieldPromise = null;
      throw err;
    });
  }
  return cachedShieldPromise;
}

function loadRiggedTemplate(): Promise<RiggedTemplate> {
  if (!cachedRiggedPromise) {
    const loader = new GLTFLoader();
    cachedRiggedPromise = loader
      .loadAsync('/models/hollow_rigged.glb?v=4')
      .then((gltf) => {
        gltf.scene.traverse((obj) => {
          if (obj instanceof THREE.Mesh) {
            obj.castShadow = true;
            obj.receiveShadow = true;
            if (obj instanceof THREE.SkinnedMesh) {
              obj.frustumCulled = false;
            }
          }
        });
        return {
          scene: gltf.scene,
          animations: gltf.animations,
        };
      })
      .catch((err) => {
        cachedRiggedPromise = null;
        throw err;
      });
  }
  return cachedRiggedPromise;
}

const LOOPING_STATES = new Set<VisualCombatState>(['Idle', 'Move', 'Block', 'Airborne']);

// Duração esperada na simulação 60 Hz (calibrada em Dark Souls 3) para sincronizar velocidade de ataques/roll/parry
const TARGET_DURATION_SEC: Partial<Record<VisualCombatState, number>> = {
  Roll: 34 / 60,
  AttackLight: 36 / 60,
  AttackLight2: 34 / 60,
  AttackHeavy: 56 / 60,
  Parry: 42 / 60,
  Hitstun: 22 / 60,
  GuardBreak: 45 / 60,
  Parried: 60 / 60,
};

function findHandBone(root: THREE.Object3D, side: 'Right' | 'Left'): THREE.Object3D | null {
  let found: THREE.Object3D | null = null;
  const target = `${side}Hand`;
  root.traverse((obj) => {
    if (found) return;
    if (obj.name.endsWith(target) || obj.name.includes(`${side}Hand`)) {
      if (!obj.name.includes('Thumb') && !obj.name.includes('Index') && !obj.name.includes('Middle') && !obj.name.includes('Ring') && !obj.name.includes('Pinky')) {
        found = obj;
      }
    }
  });
  return found;
}

function findForeArmBone(root: THREE.Object3D, side: 'Right' | 'Left'): THREE.Object3D | null {
  let found: THREE.Object3D | null = null;
  const target = `${side}ForeArm`;
  root.traverse((obj) => {
    if (found) return;
    if (obj.name.endsWith(target) || obj.name.includes(target)) {
      found = obj;
    }
  });
  return found;
}

/**
 * Agente Vektor — Personagem Base Rigado do JackSouls.
 * Carrega `/models/hollow_rigged.glb` (2.4 MB, 65 ossos, 23 animações Mixamo:
 * `ss_*` Espada+Escudo, `gs_*` Great Sword sem escudo e `Roll` In-Place).
 */
export class BaseFighterRig {
  public readonly root = new THREE.Group();
  private readonly torso = new THREE.Group();
  private readonly placeholderGroup = new THREE.Group();
  private readonly weaponGroup = new THREE.Group();
  private readonly shieldGroup = new THREE.Group();
  private readonly bodyMat: THREE.MeshStandardMaterial;
  private readonly hollowMaterials: THREE.MeshStandardMaterial[] = [];
  private readonly baseColor: THREE.Color;
  private readonly isEnemy: boolean;
  private readonly hpBarGroup = new THREE.Group();
  private readonly hpFillMesh: THREE.Mesh | null = null;
  private readonly geometries: THREE.BufferGeometry[] = [];
  private readonly materials: THREE.Material[] = [];

  private mixer: THREE.AnimationMixer | null = null;
  private actions = new Map<string, THREE.AnimationAction>();
  private activeActionKey: string | null = null;
  private stance: WeaponStance = 'sword_shield';
  private weaponBaseScale = 1;
  private riggedReady = false;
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
      color: 0xb4bcc8,
      roughness: 0.32,
      metalness: 0.85,
      flatShading: true,
    });
    const shieldMat = new THREE.MeshStandardMaterial({
      color: 0x3f362c,
      roughness: 0.65,
      metalness: 0.45,
      flatShading: true,
    });
    this.materials.push(this.bodyMat, steelMat, shieldMat);

    this.root.add(this.torso);
    this.torso.add(this.placeholderGroup);

    // Placeholder instantâneo enquanto hollow_rigged.glb carrega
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

    // Espada Longa Base (será acoplada ao osso RightHand com fio voltado para frente)
    const bladeGeom = new THREE.BoxGeometry(0.024, 1.15, 0.062);
    const guardGeom = new THREE.BoxGeometry(0.062, 0.045, 0.28);
    const hiltGeom = new THREE.CylinderGeometry(0.022, 0.026, 0.22, 6);
    this.geometries.push(bladeGeom, guardGeom, hiltGeom);

    const blade = new THREE.Mesh(bladeGeom, steelMat);
    blade.position.set(0, 0.66, 0);
    blade.castShadow = true;
    this.weaponGroup.add(blade);

    const guard = new THREE.Mesh(guardGeom, shieldMat);
    guard.position.set(0, 0.09, 0);
    this.weaponGroup.add(guard);

    const hilt = new THREE.Mesh(hiltGeom, shieldMat);
    hilt.position.set(0, -0.02, 0);
    this.weaponGroup.add(hilt);
    const fallbackSwordMeshes: THREE.Object3D[] = [blade, guard, hilt];

    // Escudo Base (fallback instantâneo até round_shield.glb carregar)
    const shieldGeom = new THREE.BoxGeometry(0.42, 0.56, 0.045);
    this.geometries.push(shieldGeom);
    const shield = new THREE.Mesh(shieldGeom, shieldMat);
    shield.castShadow = true;
    this.shieldGroup.add(shield);
    const fallbackShieldMeshes: THREE.Object3D[] = [shield];

    // Carrega os modelos MeshCrafter3D (iron_longsword.glb + round_shield.glb)
    void loadSwordTemplate()
      .then((tpl) => {
        if (this.disposed) return;
        const swordModel = tpl.clone(true);
        swordModel.traverse((obj) => {
          if (obj instanceof THREE.Mesh) {
            obj.castShadow = true;
            obj.receiveShadow = true;
          }
        });
        // Mapeia GLB Y-up (ponta em y=0, punho em y=0.845, fios em +-X) para o frame de weaponGroup
        // (+Y = ponta da lâmina, origem no centro do punho, fios em +-Z)
        const basis = new THREE.Matrix4().makeBasis(
          new THREE.Vector3(0, 0, 1),
          new THREE.Vector3(0, -1, 0),
          new THREE.Vector3(1, 0, 0),
        );
        basis.setPosition(0, 0.845 * 1.08, 0);
        swordModel.matrixAutoUpdate = false;
        swordModel.matrix.copy(basis).scale(new THREE.Vector3(1.08, 1.08, 1.08));
        for (const m of fallbackSwordMeshes) m.visible = false;
        this.weaponGroup.add(swordModel);
      })
      .catch(() => {
        // Mantém fallback box se indisponível
      });

    void loadShieldTemplate()
      .then((tpl) => {
        if (this.disposed) return;
        const shieldModel = tpl.clone(true);
        shieldModel.traverse((obj) => {
          if (obj instanceof THREE.Mesh) {
            obj.castShadow = true;
            obj.receiveShadow = true;
          }
        });
        // Mapeia GLB Y-up (centro em y=0.29, calota +Z, alça +X, tira -X) para shieldGroup
        // (alça em +Y na mão esquerda, tira em -Y no antebraço, calota frontal em +Z)
        shieldModel.rotation.set(0, 0, Math.PI * 0.5);
        shieldModel.position.set(0.29, 0, 0);
        for (const m of fallbackShieldMeshes) m.visible = false;
        this.shieldGroup.add(shieldModel);
      })
      .catch(() => {
        // Mantém fallback box se indisponível
      });

    // Posição temporária no placeholder
    this.weaponGroup.position.set(-0.44, 1.06, 0.16);
    this.shieldGroup.position.set(0.44, 1.04, 0.22);
    this.placeholderGroup.add(this.weaponGroup, this.shieldGroup);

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

    void loadRiggedTemplate()
      .then(({ scene, animations }) => {
        if (this.disposed) return;
        const clone = cloneSkinned(scene) as THREE.Group;
        clone.traverse((obj) => {
          if (obj instanceof THREE.Mesh) {
            obj.castShadow = true;
            obj.receiveShadow = true;
            if (obj instanceof THREE.SkinnedMesh) {
              obj.frustumCulled = false;
            }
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

        // Prender espada na mão direita (RightHand) e escudo no antebraço esquerdo (LeftForeArm).
        // Calibrado visualmente no Blender: +X do RightHand sai pelo polegar (direção natural da lâmina)
        // e -Z do LeftForeArm aponta para o lado externo do antebraço (zero clipping na perna).
        clone.updateMatrixWorld(true);
        const worldScale = new THREE.Vector3();
        const rightHand = findHandBone(clone, 'Right');
        const leftForeArm = findForeArmBone(clone, 'Left') ?? findHandBone(clone, 'Left');
        if (rightHand) {
          rightHand.getWorldScale(worldScale);
          const invR = worldScale.x > 0.0001 ? 1 / worldScale.x : 100;
          this.weaponGroup.position.set(0, 0.08 * invR, 0.02 * invR);
          this.weaponGroup.rotation.set(0, 0, -Math.PI * (82 / 180));
          this.weaponBaseScale = invR;
          rightHand.add(this.weaponGroup);
        }
        if (leftForeArm) {
          leftForeArm.getWorldScale(worldScale);
          const invL = worldScale.x > 0.0001 ? 1 / worldScale.x : 100;
          this.shieldGroup.position.set(0, 0.14 * invL, -0.055 * invL);
          this.shieldGroup.rotation.set(0, Math.PI, 0);
          this.shieldGroup.scale.setScalar(invL);
          leftForeArm.add(this.shieldGroup);
        }

        // Registrar as 23 animações no AnimationMixer
        const mixer = new THREE.AnimationMixer(clone);
        this.mixer = mixer;
        for (const clip of animations) {
          const action = mixer.clipAction(clip);
          this.actions.set(clip.name, action);
        }

        this.riggedReady = true;
        this.applyStanceVisibility();
        this.activeActionKey = null;
        this.playClipForState('Idle', 0, false);
      })
      .catch(() => {
        // Mantém placeholder se o GLB não estiver acessível
      });
  }

  public getStance(): WeaponStance {
    return this.stance;
  }

  public setStance(stance: WeaponStance): void {
    if (this.stance === stance) return;
    this.stance = stance;
    this.applyStanceVisibility();
    // Força troca imediata para o conjunto ss_ ou gs_
    this.activeActionKey = null;
  }

  private applyStanceVisibility(): void {
    const isTwoHand = this.stance === 'great_sword';
    this.shieldGroup.visible = !isTwoHand;
    const s = this.weaponBaseScale;
    this.weaponGroup.scale.set(
      (isTwoHand ? 1.35 : 1.0) * s,
      (isTwoHand ? 1.32 : 1.0) * s,
      (isTwoHand ? 1.35 : 1.0) * s,
    );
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
      m.emissiveIntensity = hex === 0x000000 ? 0 : 0.4;
    }
  }

  private clipKeyForState(state: VisualCombatState, isMoving: boolean): string {
    if (state === 'Roll') return 'Roll';
    const prefix = this.stance === 'great_sword' ? 'gs_' : 'ss_';
    if (state === 'Block' && isMoving) {
      const moveKey = `${prefix}BlockMove`;
      if (this.actions.has(moveKey)) return moveKey;
    }
    const mapped = state === 'GuardBreak' ? 'Parried' : state;
    return `${prefix}${mapped}`;
  }

  private playClipForState(state: VisualCombatState, stateTick: number, isMoving: boolean): void {
    if (!this.mixer) return;
    const key = this.clipKeyForState(state, isMoving);
    if (this.activeActionKey === key) return;

    const next = this.actions.get(key) ?? this.actions.get('ss_Idle');
    if (!next) return;

    const prev = this.activeActionKey ? this.actions.get(this.activeActionKey) : null;
    const isLoop = LOOPING_STATES.has(state);
    next.setLoop(isLoop ? THREE.LoopRepeat : THREE.LoopOnce, isLoop ? Infinity : 1);
    next.clampWhenFinished = !isLoop;

    // Ajusta velocidade do clipe para casar com os ticks autoritativos da simulação
    const targetSec = TARGET_DURATION_SEC[state];
    const clipDur = next.getClip().duration;
    if (targetSec && clipDur > 0.05) {
      next.timeScale = Math.min(4.0, Math.max(0.5, clipDur / targetSec));
    } else if (state === 'Idle') {
      // Respiração/movimento calmo de idle (~10s por ciclo completo)
      next.timeScale = 0.72;
    } else {
      next.timeScale = 1.0;
    }

    const fadeSec = isLoop ? 0.14 : 0.05;
    next.reset();
    if (!isLoop && stateTick > 0) {
      next.time = Math.min(clipDur * 0.92, (stateTick / 60) * next.timeScale);
    }
    next.fadeIn(fadeSec).play();
    if (prev && prev !== next) {
      prev.fadeOut(fadeSec);
    }
    this.activeActionKey = key;
  }

  public update(dt: number): void {
    if (this.mixer) {
      this.mixer.update(dt);
    }
  }

  public applyPose(state: VisualCombatState, stateTick: number, isMoving = false): void {
    this.bodyMat.color.copy(this.baseColor);
    this.setEmissive(this.isEnemy ? 0x1e0707 : 0x000000);

    // Feedbacks visuais sutis sobre o modelo rigado (calibrados em Dark Souls 3)
    if (state === 'Roll' && stateTick <= 13) {
      this.setEmissive(0x284066);
    } else if (state === 'Parry' && stateTick >= 9 && stateTick < 18) {
      this.setEmissive(0x886b1a);
    } else if (state === 'Hitstun') {
      this.setEmissive(0x7a1818);
    } else if (state === 'Parried' || state === 'GuardBreak') {
      this.setEmissive(0x8c6312);
    }

    if (this.riggedReady) {
      this.torso.rotation.set(0, 0, 0);
      this.torso.position.set(0, 0, 0);
      this.playClipForState(state, stateTick, isMoving);
      return;
    }

    // Fallback procedural caso o GLB ainda esteja carregando
    this.torso.rotation.set(0, 0, 0);
    this.torso.position.set(0, 0, 0);
    if (state === 'Roll') {
      const p = Math.min(1, stateTick / 28);
      this.torso.position.y = Math.sin(p * Math.PI) * 0.25;
      this.torso.rotation.x = p * Math.PI * 2;
    } else if (state === 'Dead') {
      this.torso.rotation.x = -Math.PI * 0.48;
      this.torso.position.y = 0.16;
    } else if (state === 'Move') {
      this.torso.rotation.x = 0.06;
    }
  }

  public dispose(): void {
    this.disposed = true;
    this.mixer?.stopAllAction();
    for (const g of this.geometries) g.dispose();
    for (const m of this.materials) m.dispose();
  }
}
