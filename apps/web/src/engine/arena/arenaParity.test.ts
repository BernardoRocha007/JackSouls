import { describe, expect, it } from 'vitest';
import arenaSpec from '../../../../../data/arenas.json';
import { sampleArenaHeightFromSpec } from './buildRuinasDaFenda';

describe('Ruínas da Fenda — Paridade com arenas.json', () => {
  it('retorna altura 3.4m no topo do Santuário Norte e 0m após o vão de queda central', () => {
    expect(sampleArenaHeightFromSpec(arenaSpec, 0, -18.5)).toBeCloseTo(3.4, 2);
    expect(sampleArenaHeightFromSpec(arenaSpec, 0, -13.0)).toBeCloseTo(0.0, 2);
  });

  it('interpola altura corretamente no meio da rampa íngreme norte (-5.5, -11.85)', () => {
    const midY = sampleArenaHeightFromSpec(arenaSpec, -5.5, -11.85);
    expect(midY).toBeGreaterThan(1.4);
    expect(midY).toBeLessThan(2.0);
  });
});
