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

function createProceduralTexture(
  size: number,
  draw: (ctx: CanvasRenderingContext2D, size: number) => void,
  repeatX = 1,
  repeatY = 1,
): THREE.CanvasTexture {
  const canvas = document.createElement('canvas');
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext('2d')!;
  draw(ctx, size);
  const tex = new THREE.CanvasTexture(canvas);
  tex.wrapS = THREE.RepeatWrapping;
  tex.wrapT = THREE.RepeatWrapping;
  tex.repeat.set(repeatX, repeatY);
  tex.colorSpace = THREE.SRGBColorSpace;
  return tex;
}

/**
 * Agente Chroma — Paleta dark fantasy low-poly com texturas procedurais compactas
 * (sem downloads externos), leitura clara de silhueta e descarte explícito de GPU.
 */
export function createDarkFantasyPalette(): DarkFantasyPalette {
  const textures: THREE.Texture[] = [];

  const stoneTileTex = createProceduralTexture(
    256,
    (ctx, s) => {
      ctx.fillStyle = '#2c3038';
      ctx.fillRect(0, 0, s, s);
      const grid = 4;
      const cell = s / grid;
      for (let y = 0; y < grid; y++) {
        for (let x = 0; x < grid; x++) {
          const offset = y % 2 === 0 ? 0 : cell * 0.5;
          const tone = 40 + ((x * 13 + y * 29) % 14);
          ctx.fillStyle = `rgb(${tone}, ${tone + 3}, ${tone + 9})`;
          ctx.fillRect((x * cell + offset) % s, y * cell, cell - 3, cell - 3);
        }
      }
      // Fissuras e musgo sutil
      ctx.strokeStyle = 'rgba(18, 22, 20, 0.55)';
      ctx.lineWidth = 2;
      for (let i = 0; i < 18; i++) {
        const rx = (i * 53) % s;
        const ry = (i * 97) % s;
        ctx.beginPath();
        ctx.moveTo(rx, ry);
        ctx.lineTo(rx + ((i % 3) - 1) * 18, ry + 14);
        ctx.stroke();
      }
    },
    10,
    10,
  );
  textures.push(stoneTileTex);

  const graniteTex = createProceduralTexture(
    128,
    (ctx, s) => {
      ctx.fillStyle = '#474542';
      ctx.fillRect(0, 0, s, s);
      for (let i = 0; i < 220; i++) {
        const x = (i * 37) % s;
        const y = (i * 61) % s;
        const v = 58 + (i % 30);
        ctx.fillStyle = `rgba(${v}, ${v - 2}, ${v - 5}, 0.45)`;
        ctx.fillRect(x, y, 4, 4);
      }
    },
    2,
    2,
  );
  textures.push(graniteTex);

  const ironTex = createProceduralTexture(
    128,
    (ctx, s) => {
      ctx.fillStyle = '#242226';
      ctx.fillRect(0, 0, s, s);
      for (let i = 0; i < 90; i++) {
        const x = (i * 29) % s;
        const y = (i * 43) % s;
        ctx.fillStyle = i % 3 === 0 ? 'rgba(92, 52, 34, 0.35)' : 'rgba(65, 68, 76, 0.3)';
        ctx.fillRect(x, y, 8, 3);
      }
    },
    1,
    1,
  );
  textures.push(ironTex);

  const stoneFloor = new THREE.MeshStandardMaterial({
    map: stoneTileTex,
    color: 0xffffff,
    roughness: 0.92,
    metalness: 0.05,
    flatShading: true,
  });

  const stoneElevated = new THREE.MeshStandardMaterial({
    map: graniteTex,
    color: 0x9aa0aa,
    roughness: 0.88,
    metalness: 0.07,
    flatShading: true,
  });

  const stoneRamp = new THREE.MeshStandardMaterial({
    map: graniteTex,
    color: 0xb2a190,
    roughness: 0.9,
    metalness: 0.05,
    flatShading: true,
  });

  const stonePillar = new THREE.MeshStandardMaterial({
    map: graniteTex,
    color: 0xc8c0b4,
    roughness: 0.86,
    metalness: 0.08,
    flatShading: true,
  });

  const ironMetal = new THREE.MeshStandardMaterial({
    map: ironTex,
    color: 0x9e9aa2,
    roughness: 0.55,
    metalness: 0.78,
    flatShading: true,
  });

  const emberGlow = new THREE.MeshBasicMaterial({
    color: 0xff822e,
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
      for (const t of textures) t.dispose();
    },
  };
}

export function applyDarkFantasyAtmosphere(scene: THREE.Scene): void {
  scene.background = new THREE.Color(0x0d0f15);
  scene.fog = new THREE.FogExp2(0x0d0f15, 0.02);

  const hemi = new THREE.HemisphereLight(0x8899bb, 0x1e1a18, 0.65);
  scene.add(hemi);

  const moon = new THREE.DirectionalLight(0xb8ccf0, 1.25);
  moon.position.set(18, 34, -14);
  moon.castShadow = true;
  moon.shadow.mapSize.set(2048, 2048);
  moon.shadow.camera.near = 5;
  moon.shadow.camera.far = 92;
  const d = 32;
  moon.shadow.camera.left = -d;
  moon.shadow.camera.right = d;
  moon.shadow.camera.top = d;
  moon.shadow.camera.bottom = -d;
  moon.shadow.bias = -0.0005;
  scene.add(moon);
}

/**
 * Partículas de cinzas/brasas recicladas in-place (zero alocação por frame).
 */
export function createAshParticles(count = 120): {
  points: THREE.Points;
  update: (dt: number) => void;
  dispose: () => void;
} {
  const positions = new Float32Array(count * 3);
  const speeds = new Float32Array(count);

  for (let i = 0; i < count; i++) {
    positions[i * 3] = (((i * 73) % 100) / 100 - 0.5) * 44;
    positions[i * 3 + 1] = ((i * 29) % 100) / 10;
    positions[i * 3 + 2] = (((i * 41) % 100) / 100 - 0.5) * 44;
    speeds[i] = 0.55 + (i % 5) * 0.18;
  }

  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3));
  const material = new THREE.PointsMaterial({
    color: 0xffa65c,
    size: 0.11,
    transparent: true,
    opacity: 0.65,
    depthWrite: false,
  });

  const points = new THREE.Points(geometry, material);
  points.frustumCulled = false;

  return {
    points,
    update(dt: number) {
      const attr = geometry.getAttribute('position') as THREE.BufferAttribute;
      const arr = attr.array as Float32Array;
      for (let i = 0; i < count; i++) {
        const idx = i * 3;
        arr[idx + 1] += speeds[i] * dt;
        arr[idx] += Math.sin(arr[idx + 1] * 0.8 + i) * 0.25 * dt;
        if (arr[idx + 1] > 10.5) {
          arr[idx + 1] = 0.2;
        }
      }
      attr.needsUpdate = true;
    },
    dispose() {
      geometry.dispose();
      material.dispose();
    },
  };
}
