import * as THREE from 'three';
import type { DarkFantasyPalette } from '../materials/darkFantasyPalette';

export interface ArenaSurface {
  sampleHeight: (x: number, z: number) => number;
  group: THREE.Group;
  dispose: () => void;
}

interface RampSpec {
  start: [number, number, number];
  end: [number, number, number];
  width: number;
  visualSteps?: number;
}

interface PlatformSpec {
  pos: [number, number, number];
  size: [number, number, number];
  role: 'floor' | 'elevated' | 'dais';
}

const PLATFORMS: PlatformSpec[] = [
  { pos: [0, -0.5, 0], size: [58, 1, 58], role: 'floor' },
  { pos: [0, 1.7, -18.5], size: [18, 3.4, 9], role: 'elevated' },
  { pos: [0, 1.1, 18.5], size: [16, 2.2, 8], role: 'elevated' },
  { pos: [18.5, 1.25, 0], size: [8, 2.5, 14], role: 'elevated' },
  { pos: [-18.5, 0.85, 0], size: [8, 1.7, 14], role: 'elevated' },
  { pos: [0, 0.22, 0], size: [8.5, 0.44, 8.5], role: 'dais' },
];

const RAMPS: RampSpec[] = [
  { start: [-5.5, 0, -9.5], end: [-5.5, 3.4, -14.2], width: 4.2 },
  { start: [5.5, 0, -9.5], end: [5.5, 3.4, -14.2], width: 4.2 },
  { start: [0, 0, 10.2], end: [0, 2.2, 14.5], width: 5.4, visualSteps: 8 },
  { start: [9.8, 0, 0], end: [14.5, 2.5, 0], width: 4.6 },
  { start: [-10.0, 0, 0], end: [-14.5, 1.7, 0], width: 4.8, visualSteps: 6 },
];

const PILLARS: Array<{ pos: [number, number, number]; radius: number; height: number }> = [
  { pos: [-8.5, 0, -8.5], radius: 1.1, height: 6.4 },
  { pos: [8.5, 0, -8.5], radius: 1.1, height: 5.1 },
  { pos: [-8.5, 0, 8.5], radius: 1.1, height: 4.2 },
  { pos: [8.5, 0, 8.5], radius: 1.1, height: 6.8 },
  { pos: [-7.2, 3.4, -18.5], radius: 0.9, height: 4.6 },
  { pos: [7.2, 3.4, -18.5], radius: 0.9, height: 3.8 },
];

const BRAZIERS: Array<{ pos: [number, number, number]; intensity: number; distance: number }> = [
  { pos: [-4.4, 0.44, -4.4], intensity: 18, distance: 16 },
  { pos: [4.4, 0.44, -4.4], intensity: 18, distance: 16 },
  { pos: [-4.4, 0.44, 4.4], intensity: 18, distance: 16 },
  { pos: [4.4, 0.44, 4.4], intensity: 18, distance: 16 },
  { pos: [0, 3.4, -20.5], intensity: 28, distance: 24 },
  { pos: [0, 2.2, 20.5], intensity: 22, distance: 20 },
];

/**
 * Agente Monolith — Constrói a arena detalhada "Ruínas da Fenda"
 * (pátio plano, estágio central, rampas íngremes, escadas, plataformas, pilares e braseiros).
 */
export function buildRuinasDaFenda(palette: DarkFantasyPalette): ArenaSurface {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];

  for (const p of PLATFORMS) {
    const geom = new THREE.BoxGeometry(p.size[0], p.size[1], p.size[2]);
    geometries.push(geom);
    const mat = p.role === 'floor' ? palette.stoneFloor : palette.stoneElevated;
    const mesh = new THREE.Mesh(geom, mat);
    mesh.position.set(p.pos[0], p.pos[1], p.pos[2]);
    mesh.receiveShadow = true;
    mesh.castShadow = p.role !== 'floor';
    group.add(mesh);
  }

  for (const r of RAMPS) {
    const rampMesh = buildRampVisual(r, palette.stoneRamp, geometries);
    group.add(rampMesh);
  }

  for (const pil of PILLARS) {
    const geom = new THREE.CylinderGeometry(pil.radius * 0.9, pil.radius, pil.height, 7);
    geometries.push(geom);
    const mesh = new THREE.Mesh(geom, palette.stonePillar);
    mesh.position.set(pil.pos[0], pil.pos[1] + pil.height * 0.5, pil.pos[2]);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    group.add(mesh);
  }

  // Muralha perimetral em ruínas (12 segmentos octogonais/circulares)
  const wallCount = 16;
  const wallRadius = 27.5;
  for (let i = 0; i < wallCount; i++) {
    const angle = (i / wallCount) * Math.PI * 2;
    const height = 4.5 + ((i * 7) % 4) * 1.1;
    const geom = new THREE.BoxGeometry(9.6, height, 1.6);
    geometries.push(geom);
    const wall = new THREE.Mesh(geom, palette.stonePillar);
    wall.position.set(Math.sin(angle) * wallRadius, height * 0.5, Math.cos(angle) * wallRadius);
    wall.rotation.y = angle;
    wall.castShadow = true;
    wall.receiveShadow = true;
    group.add(wall);
  }

  // Braseiros com luz quente dark fantasy
  const bowlGeom = new THREE.CylinderGeometry(0.55, 0.3, 0.7, 6);
  const flameGeom = new THREE.OctahedronGeometry(0.32, 0);
  geometries.push(bowlGeom, flameGeom);

  for (const b of BRAZIERS) {
    const bowl = new THREE.Mesh(bowlGeom, palette.ironMetal);
    bowl.position.set(b.pos[0], b.pos[1] + 0.35, b.pos[2]);
    bowl.castShadow = true;
    group.add(bowl);

    const flame = new THREE.Mesh(flameGeom, palette.emberGlow);
    flame.position.set(b.pos[0], b.pos[1] + 0.9, b.pos[2]);
    group.add(flame);

    const light = new THREE.PointLight(0xff7f2e, b.intensity, b.distance, 1.8);
    light.position.set(b.pos[0], b.pos[1] + 1.4, b.pos[2]);
    group.add(light);
  }

  return {
    group,
    sampleHeight: sampleArenaHeight,
    dispose() {
      for (const g of geometries) {
        g.dispose();
      }
    },
  };
}

function buildRampVisual(
  r: RampSpec,
  material: THREE.Material,
  geometries: THREE.BufferGeometry[],
): THREE.Group {
  const holder = new THREE.Group();
  const dx = r.end[0] - r.start[0];
  const dy = r.end[1] - r.start[1];
  const dz = r.end[2] - r.start[2];
  const horiz = Math.hypot(dx, dz);
  const yaw = Math.atan2(dx, dz);

  if (r.visualSteps && r.visualSteps > 1) {
    for (let i = 0; i < r.visualSteps; i++) {
      const t = (i + 0.5) / r.visualSteps;
      const stepH = ((i + 1) / r.visualSteps) * dy;
      const stepLen = horiz / r.visualSteps;
      const geom = new THREE.BoxGeometry(r.width, stepH, stepLen + 0.05);
      geometries.push(geom);
      const step = new THREE.Mesh(geom, material);
      step.position.set(r.start[0] + dx * t, r.start[1] + stepH * 0.5, r.start[2] + dz * t);
      step.rotation.y = yaw;
      step.castShadow = true;
      step.receiveShadow = true;
      holder.add(step);
    }
    return holder;
  }

  const slopeLen = Math.hypot(horiz, dy);
  const pitch = Math.atan2(dy, horiz);
  const geom = new THREE.BoxGeometry(r.width, 0.35, slopeLen);
  geometries.push(geom);
  const slab = new THREE.Mesh(geom, material);
  slab.position.set(
    (r.start[0] + r.end[0]) * 0.5,
    (r.start[1] + r.end[1]) * 0.5 - 0.14,
    (r.start[2] + r.end[2]) * 0.5,
  );
  slab.rotation.order = 'YXZ';
  slab.rotation.y = yaw;
  slab.rotation.x = -pitch;
  slab.castShadow = true;
  slab.receiveShadow = true;
  holder.add(slab);
  return holder;
}

/**
 * Amostrador leve de altura local para o modo offline de teste (pareado com o collider Rust).
 */
function sampleArenaHeight(x: number, z: number): number {
  let maxY = 0;
  for (const p of PLATFORMS) {
    const top = p.pos[1] + p.size[1] * 0.5;
    if (
      Math.abs(x - p.pos[0]) <= p.size[0] * 0.5 &&
      Math.abs(z - p.pos[2]) <= p.size[2] * 0.5
    ) {
      if (top > maxY) maxY = top;
    }
  }
  for (const r of RAMPS) {
    const dx = r.end[0] - r.start[0];
    const dz = r.end[2] - r.start[2];
    const lenSq = dx * dx + dz * dz;
    const len = Math.sqrt(lenSq);
    const rx = x - r.start[0];
    const rz = z - r.start[2];
    const t = (rx * dx + rz * dz) / lenSq;
    if (t >= -0.02 && t <= 1.02) {
      const side = Math.abs((-dz * rx + dx * rz) / len);
      if (side <= r.width * 0.52) {
        const y = r.start[1] + (r.end[1] - r.start[1]) * Math.min(1, Math.max(0, t));
        if (y > maxY) maxY = y;
      }
    }
  }
  return maxY;
}
