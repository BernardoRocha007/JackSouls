import * as THREE from 'three';

export interface DarkFantasyPalette {
  stoneFloor: THREE.MeshStandardMaterial;
  stoneElevated: THREE.MeshStandardMaterial;
  stoneRamp: THREE.MeshStandardMaterial;
  stonePillar: THREE.MeshStandardMaterial;
  ironMetal: THREE.MeshStandardMaterial;
  emberGlow: THREE.MeshBasicMaterial;
  dispose: () => void;
}

/**
 * Agente Chroma — Paleta dark fantasy low-poly com leitura clara de silhueta e baixo custo de GPU.
 */
export function createDarkFantasyPalette(): DarkFantasyPalette {
  const stoneFloor = new THREE.MeshStandardMaterial({
    color: 0x2a2d34,
    roughness: 0.92,
    metalness: 0.06,
    flatShading: true,
  });

  const stoneElevated = new THREE.MeshStandardMaterial({
    color: 0x363942,
    roughness: 0.88,
    metalness: 0.08,
    flatShading: true,
  });

  const stoneRamp = new THREE.MeshStandardMaterial({
    color: 0x413d39,
    roughness: 0.9,
    metalness: 0.05,
    flatShading: true,
  });

  const stonePillar = new THREE.MeshStandardMaterial({
    color: 0x4b4843,
    roughness: 0.85,
    metalness: 0.08,
    flatShading: true,
  });

  const ironMetal = new THREE.MeshStandardMaterial({
    color: 0x222024,
    roughness: 0.55,
    metalness: 0.72,
    flatShading: true,
  });

  const emberGlow = new THREE.MeshBasicMaterial({
    color: 0xff7b29,
  });

  return {
    stoneFloor,
    stoneElevated,
    stoneRamp,
    stonePillar,
    ironMetal,
    emberGlow,
    dispose() {
      stoneFloor.dispose();
      stoneElevated.dispose();
      stoneRamp.dispose();
      stonePillar.dispose();
      ironMetal.dispose();
      emberGlow.dispose();
    },
  };
}

export function applyDarkFantasyAtmosphere(scene: THREE.Scene): void {
  scene.background = new THREE.Color(0x0d0f15);
  scene.fog = new THREE.FogExp2(0x0d0f15, 0.022);

  const hemi = new THREE.HemisphereLight(0x7c8ca8, 0x1b1918, 0.55);
  scene.add(hemi);

  const moon = new THREE.DirectionalLight(0xaec4e8, 1.15);
  moon.position.set(18, 32, -14);
  moon.castShadow = true;
  moon.shadow.mapSize.set(2048, 2048);
  moon.shadow.camera.near = 5;
  moon.shadow.camera.far = 90;
  const d = 32;
  moon.shadow.camera.left = -d;
  moon.shadow.camera.right = d;
  moon.shadow.camera.top = d;
  moon.shadow.camera.bottom = -d;
  moon.shadow.bias = -0.0005;
  scene.add(moon);
}
