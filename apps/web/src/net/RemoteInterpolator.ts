export interface RemoteFighterState {
  id: number;
  x: number;
  y: number;
  z: number;
  yaw: number;
  hp: number;
  maxHp: number;
  state: string;
  stateTick: number;
}

interface SnapshotFrame {
  timeMs: number;
  fighters: Map<number, RemoteFighterState>;
}

/**
 * Interpola ângulos em radianos sempre pelo menor arco (evita giro de 350° em PI / -PI).
 */
export function shortAngleLerp(a: number, b: number, t: number): number {
  let diff = ((b - a + Math.PI) % (Math.PI * 2)) - Math.PI;
  if (diff < -Math.PI) diff += Math.PI * 2;
  return a + diff * t;
}

export class RemoteInterpolator {
  private readonly buffer: SnapshotFrame[] = [];
  private readonly delayMs: number;

  constructor(delayMs = 100) {
    this.delayMs = delayMs;
  }

  public clear(): void {
    this.buffer.length = 0;
  }

  public push(timeMs: number, fighters: RemoteFighterState[]): void {
    const map = new Map<number, RemoteFighterState>();
    for (const f of fighters) {
      map.set(f.id, f);
    }
    this.buffer.push({ timeMs, fighters: map });
    while (this.buffer.length > 20) {
      this.buffer.shift();
    }
  }

  public sample(renderTimeMs: number): Map<number, RemoteFighterState> {
    const out = new Map<number, RemoteFighterState>();
    if (this.buffer.length === 0) return out;

    const targetTime = renderTimeMs - this.delayMs;

    if (targetTime <= this.buffer[0].timeMs) {
      for (const [id, f] of this.buffer[0].fighters) out.set(id, { ...f });
      return out;
    }

    const last = this.buffer[this.buffer.length - 1];
    if (targetTime >= last.timeMs) {
      for (const [id, f] of last.fighters) out.set(id, { ...f });
      return out;
    }

    let prev = this.buffer[0];
    let next = last;
    for (let i = 0; i < this.buffer.length - 1; i++) {
      const a = this.buffer[i];
      const b = this.buffer[i + 1];
      if (targetTime >= a.timeMs && targetTime <= b.timeMs) {
        prev = a;
        next = b;
        break;
      }
    }

    const span = Math.max(1, next.timeMs - prev.timeMs);
    const t = Math.min(1, Math.max(0, (targetTime - prev.timeMs) / span));

    for (const [id, nb] of next.fighters) {
      const pa = prev.fighters.get(id);
      if (!pa) {
        out.set(id, { ...nb });
      } else {
        out.set(id, {
          ...nb,
          x: pa.x + (nb.x - pa.x) * t,
          y: pa.y + (nb.y - pa.y) * t,
          z: pa.z + (nb.z - pa.z) * t,
          yaw: shortAngleLerp(pa.yaw, nb.yaw, t),
        });
      }
    }

    return out;
  }
}
