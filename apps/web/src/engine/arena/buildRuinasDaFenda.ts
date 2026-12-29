import * as THREE from 'three';
import arenaDataJson from '../../../../../data/arenas.json';
import type { DarkFantasyPalette } from '../materials/darkFantasyPalette';

export interface ArenaSpec {
  id: string;
  name: string;
  boundsRadius: number;
  wallSegments: number;
  wallRadius: number;
  wallThickness: number;
  wallBaseHeight: number;
  platforms: Array<{
    id: string;
    pos: number[];
    size: number[];
    role: string;
  }>;
  ramps: Array<{
    id: string;
    start: number[];
    end: number[];
    width: number;
    steep?: boolean;
    visualSteps?: number;
  }>;
  pillars: Array<{ pos: number[]; radius: number; height: number }>;
  lowWalls: Array<{ id: string; pos: number[]; size: number[]; yaw: number }>;
  arches: Array<{ pos: number[]; width: number; height: number; yaw: number }>;
  braziers: Array<{ pos: number[]; intensity: number; distance: number }>;
}

export const ARENA_SPEC: ArenaSpec = arenaDataJson as ArenaSpec;

export interface ArenaSurface {
  sampleHeight: (x: number, z: number) => number;
  updateFlicker: (timeSec: number) => void;
  group: THREE.Group;
  dispose: () => void;
}

/**
 * Agente Monolith — Constrói a arena detalhada "Ruínas da Fenda" 100% guiada por `data/arenas.json`
 * garantindo paridade espacial com o `rapier3d` do servidor.
 */
export function buildRuinasDaFenda(
  palette: DarkFantasyPalette,
  spec: ArenaSpec = ARENA_SPEC,
): ArenaSurface {
  const group = new THREE.Group();
  const geometries: THREE.BufferGeometry[] = [];
  const brazierLights: Array<{ light: THREE.PointLight; baseIntensity: number; phase: number }> = [];
  const flames: Array<{ mesh: THREE.Mesh; baseY: number; phase: number }> = [];

  for (const p of spec.platforms) {
    const geom = new THREE.BoxGeometry(p.size[0], p.size[1], p.size[2]);
    geometries.push(geom);
    const mat = p.role === 'floor' ? palette.stoneFloor : palette.stoneElevated;
    const mesh = new THREE.Mesh(geom, mat);
    mesh.position.set(p.pos[0], p.pos[1], p.pos[2]);
    mesh.receiveShadow = true;
    mesh.castShadow = p.role !== 'floor';
    group.add(mesh);
  }

  // 64 lajes decorativas em relevo via InstancedMesh (apenas 1 draw call!)
  const tileGeom = new THREE.BoxGeometry(1.7, 0.04, 1.7);
  geometries.push(tileGeom);
  const instancedTiles = new THREE.InstancedMesh(tileGeom, palette.stoneElevated, 64);
  instancedTiles.receiveShadow = true;
  const dummy = new THREE.Object3D();
  for (let i = 0; i < 64; i++) {
    const row = Math.floor(i / 8);
    const col = i % 8;
    const tx = (col - 3.5) * 4.6 + ((row % 2) * 0.45 - 0.22);
    const tz = (row - 3.5) * 4.6;
    const top = sampleArenaHeightFromSpec(spec, tx, tz);
    if (top > 0.5 || (Math.abs(tx) < 4.5 && Math.abs(tz) < 4.5)) {
      dummy.position.set(0, -10, 0);
      dummy.scale.set(0.001, 0.001, 0.001);
    } else {
      dummy.position.set(tx, 0.02, tz);
      dummy.rotation.set(0, ((i * 19) % 10) * 0.06, 0);
      dummy.scale.set(0.85 + (i % 3) * 0.14, 1, 0.85 + ((i + 1) % 3) * 0.14);
    }
    dummy.updateMatrix();
    instancedTiles.setMatrixAt(i, dummy.matrix);
  }
  instancedTiles.instanceMatrix.needsUpdate = true;
  group.add(instancedTiles);

  for (const r of spec.ramps) {
    group.add(buildRampVisual(r, palette.stoneRamp, geometries));
  }

  // Pilares com base quadrada e capitel quebrado
  const baseGeom = new THREE.BoxGeometry(2.6, 0.45, 2.6);
  geometries.push(baseGeom);
  for (const pil of spec.pillars) {
    const shaftGeom = new THREE.CylinderGeometry(pil.radius * 0.88, pil.radius, pil.height, 7);
    geometries.push(shaftGeom);
    const shaft = new THREE.Mesh(shaftGeom, palette.stonePillar);
    shaft.position.set(pil.pos[0], pil.pos[1] + pil.height * 0.5, pil.pos[2]);
    shaft.castShadow = true;
    shaft.receiveShadow = true;
    group.add(shaft);

    const base = new THREE.Mesh(baseGeom, palette.stoneElevated);
    base.position.set(pil.pos[0], pil.pos[1] + 0.22, pil.pos[2]);
    base.scale.setScalar(pil.radius / 1.1);
    base.receiveShadow = true;
    base.castShadow = true;
    group.add(base);
  }

  // Muretas baixas de cobertura tática
  for (const w of spec.lowWalls) {
    const geom = new THREE.BoxGeometry(w.size[0], w.size[1], w.size[2]);
    geometries.push(geom);
    const wall = new THREE.Mesh(geom, palette.stonePillar);
    wall.position.set(w.pos[0], w.pos[1], w.pos[2]);
    wall.rotation.y = w.yaw;
    wall.castShadow = true;
    wall.receiveShadow = true;
    group.add(wall);
  }

  // Arcos góticos quebrados em ruínas
  for (const arch of spec.arches) {
    const archGroup = new THREE.Group();
    archGroup.position.set(arch.pos[0], arch.pos[1], arch.pos[2]);
    archGroup.rotation.y = arch.yaw;

    const colGeom = new THREE.BoxGeometry(1.1, arch.height, 1.1);
    const lintelGeom = new THREE.BoxGeometry(arch.width + 1.8, 1.0, 1.25);
    geometries.push(colGeom, lintelGeom);

    const left = new THREE.Mesh(colGeom, palette.stonePillar);
    left.position.set(-arch.width * 0.5, arch.height * 0.5, 0);
    left.castShadow = true;
    left.receiveShadow = true;
    archGroup.add(left);

    const right = new THREE.Mesh(colGeom, palette.stonePillar);
    right.position.set(arch.width * 0.5, arch.height * 0.5, 0);
    right.castShadow = true;
    right.receiveShadow = true;
    archGroup.add(right);

    const lintel = new THREE.Mesh(lintelGeom, palette.stoneElevated);
    lintel.position.set(0, arch.height + 0.35, 0);
    lintel.rotation.z = 0.03;
    lintel.castShadow = true;
    archGroup.add(lintel);
    group.add(archGroup);
  }

  // Muralha perimetral com ameias irregulares
  const wallCount = spec.wallSegments;
  const wallRadius = spec.wallRadius;
  const segWidth = Math.tan(Math.PI / wallCount) * wallRadius * 2 + 1.0;
  for (let i = 0; i < wallCount; i++) {
    const angle = (i / wallCount) * Math.PI * 2;
    const height = spec.wallBaseHeight + ((i * 7) % 4) * 1.05;
    const geom = new THREE.BoxGeometry(segWidth, height, spec.wallThickness);
    geometries.push(geom);
    const wall = new THREE.Mesh(geom, palette.stonePillar);
    wall.position.set(Math.sin(angle) * wallRadius, height * 0.5, Math.cos(angle) * wallRadius);
    wall.rotation.y = angle;
    wall.castShadow = true;
    wall.receiveShadow = true;
    group.add(wall);
  }

  // Braseiros com luz quente pulsante
  const bowlGeom = new THREE.CylinderGeometry(0.55, 0.3, 0.7, 6);
  const flameGeom = new THREE.OctahedronGeometry(0.32, 0);
  geometries.push(bowlGeom, flameGeom);

  spec.braziers.forEach((b, idx) => {
    const bowl = new THREE.Mesh(bowlGeom, palette.ironMetal);
    bowl.position.set(b.pos[0], b.pos[1] + 0.35, b.pos[2]);
    bowl.castShadow = true;
    group.add(bowl);

    const flame = new THREE.Mesh(flameGeom, palette.emberGlow);
    flame.position.set(b.pos[0], b.pos[1] + 0.9, b.pos[2]);
    group.add(flame);
    flames.push({ mesh: flame, baseY: b.pos[1] + 0.9, phase: idx * 1.7 });

    const light = new THREE.PointLight(0xff7f2e, b.intensity, b.distance, 1.8);
    light.position.set(b.pos[0], b.pos[1] + 1.45, b.pos[2]);
    group.add(light);
    brazierLights.push({ light, baseIntensity: b.intensity, phase: idx * 1.7 });
  });

  return {
    group,
    sampleHeight: (x, z) => sampleArenaHeightFromSpec(spec, x, z),
    updateFlicker(timeSec: number) {
      for (const item of brazierLights) {
        item.light.intensity =
          item.baseIntensity +
          Math.sin(timeSec * 8.3 + item.phase) * 2.6 +
          Math.sin(timeSec * 14.1 + item.phase * 2.0) * 1.1;
      }
      for (const f of flames) {
        const s = 0.9 + Math.sin(timeSec * 10.5 + f.phase) * 0.14;
        f.mesh.scale.set(s, s * 1.2, s);
        f.mesh.position.y = f.baseY + Math.sin(timeSec * 7.2 + f.phase) * 0.04;
        f.mesh.rotation.y = timeSec * 1.4 + f.phase;
      }
    },
    dispose() {
      for (const g of geometries) g.dispose();
    },
  };
}

function buildRampVisual(
  r: ArenaSpec['ramps'][number],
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

  // Guias laterais baixas em rampas íngremes
  const railGeom = new THREE.BoxGeometry(0.28, 0.65, slopeLen);
  geometries.push(railGeom);
  for (const side of [-1, 1]) {
    const rail = new THREE.Mesh(railGeom, material);
    rail.position.set(side * (r.width * 0.5 - 0.1), 0.28, 0);
    rail.castShadow = true;
    slab.add(rail);
  }
  return holder;
}

/**
 * Amostrador puro de altura (sem dependência de DOM/WebGL) para paridade e testes Vitest.
 */
export function sampleArenaHeightFromSpec(spec: ArenaSpec, x: number, z: number): number {
  let maxY = 0;
  for (const p of spec.platforms) {
    const top = p.pos[1] + p.size[1] * 0.5;
    if (Math.abs(x - p.pos[0]) <= p.size[0] * 0.5 && Math.abs(z - p.pos[2]) <= p.size[2] * 0.5) {
      if (top > maxY) maxY = top;
    }
  }
  for (const r of spec.ramps) {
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
