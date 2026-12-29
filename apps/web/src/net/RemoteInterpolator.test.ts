import { describe, expect, it } from 'vitest';
import { RemoteInterpolator, shortAngleLerp } from './RemoteInterpolator';

describe('RemoteInterpolator', () => {
  it('faz interpolação angular pelo menor arco ao cruzar PI/-PI', () => {
    const mid = shortAngleLerp(3.0, -3.0, 0.5);
    expect(Math.abs(mid)).toBeGreaterThan(3.05);
  });

  it('interpola posição 100ms no passado entre dois snapshots do servidor', () => {
    const interp = new RemoteInterpolator(100);
    interp.push(1000, [
      { id: 2, x: 0, y: 0, z: 0, yaw: 0, hp: 100, maxHp: 100, state: 'Move', stateTick: 1 },
    ]);
    interp.push(1100, [
      { id: 2, x: 10, y: 2, z: 0, yaw: 1, hp: 100, maxHp: 100, state: 'Move', stateTick: 7 },
    ]);

    const sampled = interp.sample(1150).get(2)!;
    expect(sampled.x).toBeCloseTo(5.0, 2);
    expect(sampled.y).toBeCloseTo(1.0, 2);
  });
});
