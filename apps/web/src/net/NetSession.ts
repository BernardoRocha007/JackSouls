import { RemoteInterpolator, type RemoteFighterState } from './RemoteInterpolator';
import type { VisualCombatState } from '../engine/character/BaseFighterRig';

export type ModeCode = 0 | 1 | 2; // 0=1v1, 1=2v2, 2=FFA

export interface FighterView {
  id: number;
  teamId: number | null;
  x: number;
  y: number;
  z: number;
  yaw: number;
  hp: number;
  maxHp: number;
  stamina: number;
  maxStamina: number;
  state: VisualCombatState;
  stateTick: number;
  grounded: boolean;
}

export interface CombatEventView {
  Hit?: { attacker: number; target: number; damage: number; critical: boolean };
  Blocked?: { attacker: number; target: number; stamina_loss: number; chip_damage: number };
  GuardBroken?: { attacker: number; target: number };
  Parried?: { attacker: number; defender: number };
  Evaded?: { attacker: number; defender: number };
  FighterDied?: { victim: number; killer: number };
}

interface WasmPredictedClient {
  set_local_id(id: number): void;
  predict_local(
    seq: number,
    clientTick: bigint,
    moveX: number,
    moveZ: number,
    yaw: number,
    lockTarget: number,
    actionCode: number,
  ): string;
  ingest_server_packet(bytes: Uint8Array): string;
  free?(): void;
}

interface WasmModule {
  default: () => Promise<unknown>;
  PredictedClient: new (modeCode: number) => WasmPredictedClient;
  encode_join_room: (roomId: string, modeCode: number) => Uint8Array;
  encode_input_cmd: (
    seq: number,
    clientTick: bigint,
    moveX: number,
    moveZ: number,
    yaw: number,
    lockTarget: number,
    actionCode: number,
  ) => Uint8Array;
}

function mapServerFighter(raw: Record<string, unknown>): FighterView {
  return {
    id: Number(raw.id ?? 1),
    teamId: raw.team_id === null || raw.team_id === undefined ? null : Number(raw.team_id),
    x: Number(raw.x ?? 0),
    y: Number(raw.y ?? 0),
    z: Number(raw.z ?? 0),
    yaw: Number(raw.yaw ?? 0),
    hp: Number(raw.hp ?? 100),
    maxHp: Number(raw.max_hp ?? 100),
    stamina: Number(raw.stamina ?? 100),
    maxStamina: Number(raw.max_stamina ?? 100),
    state: String(raw.state ?? 'Idle') as VisualCombatState,
    stateTick: Number(raw.state_tick ?? 0),
    grounded: Boolean(raw.grounded ?? true),
  };
}

export class NetSession {
  public mode: ModeCode = 0;
  public roomId = 'duel_1';
  public localId = 1;
  public online = false;
  public wasmReady = false;
  public localFighter: FighterView = {
    id: 1,
    teamId: 1,
    x: -10,
    y: 0.2,
    z: 0,
    yaw: Math.PI * 0.5,
    hp: 100,
    maxHp: 100,
    stamina: 100,
    maxStamina: 100,
    state: 'Idle',
    stateTick: 0,
    grounded: true,
  };

  public readonly interpolator = new RemoteInterpolator(100);
  public onEvent: ((ev: CombatEventView) => void) | null = null;
  public onStatusChange: ((status: string) => void) | null = null;

  private ws: WebSocket | null = null;
  private wasm: WasmModule | null = null;
  private predicted: WasmPredictedClient | null = null;
  private seq = 0;
  private clientTick = 0n;
  private serverTick = 0;
  private connectTimer: number | null = null;

  public async connect(mode: ModeCode): Promise<void> {
    this.disconnect();
    this.mode = mode;
    this.roomId = mode === 0 ? 'duel_1' : mode === 1 ? 'team_2v2' : 'arena_ffa';
    this.interpolator.clear();
    this.seq = 0;
    this.clientTick = 0n;

    if (!this.wasm) {
      try {
        const modPath = '../wasm-pkg/jacksouls_wasm_client.js';
        const loaded = (await import(/* @vite-ignore */ modPath)) as WasmModule;
        await loaded.default();
        this.wasm = loaded;
        this.wasmReady = true;
      } catch {
        this.wasmReady = false;
        this.onStatusChange?.('TREINO LOCAL');
        return;
      }
    }

    this.predicted?.free?.();
    this.predicted = new this.wasm.PredictedClient(mode);
    this.predicted.set_local_id(this.localId);

    const proto = window.location.protocol === 'https:' ? 'wss' : 'ws';
    const wsUrl = `${proto}://${window.location.host}/ws`;
    const ws = new WebSocket(wsUrl);
    ws.binaryType = 'arraybuffer';
    this.ws = ws;

    this.connectTimer = window.setTimeout(() => {
      if (!this.online) {
        this.onStatusChange?.('TREINO WASM');
      }
    }, 1500);

    ws.onopen = () => {
      if (!this.wasm || this.ws !== ws) return;
      this.online = true;
      if (this.connectTimer !== null) {
        clearTimeout(this.connectTimer);
        this.connectTimer = null;
      }
      const joinBytes = this.wasm.encode_join_room(this.roomId, mode);
      ws.send(joinBytes);
      this.onStatusChange?.('ONLINE · 60Hz');
    };

    ws.onmessage = (ev) => {
      if (!this.predicted || !(ev.data instanceof ArrayBuffer)) return;
      try {
        const json = this.predicted.ingest_server_packet(new Uint8Array(ev.data));
        const parsed = JSON.parse(json) as {
          kind: string;
          playerId?: number;
          predictedLocal?: Record<string, unknown> | null;
          serverSnapshot?: {
            tick: number;
            fighters: Array<Record<string, unknown>>;
            events: CombatEventView[];
          };
        };

        if (parsed.kind === 'welcome' && parsed.playerId !== undefined) {
          this.localId = parsed.playerId;
          this.predicted.set_local_id(this.localId);
        } else if (parsed.kind === 'snapshot' && parsed.serverSnapshot) {
          this.serverTick = parsed.serverSnapshot.tick;
          if (parsed.predictedLocal) {
            this.localFighter = mapServerFighter(parsed.predictedLocal);
          }

          const remotes: RemoteFighterState[] = [];
          for (const raw of parsed.serverSnapshot.fighters) {
            const f = mapServerFighter(raw);
            if (f.id === this.localId) {
              if (!parsed.predictedLocal) this.localFighter = f;
            } else {
              remotes.push({
                id: f.id,
                x: f.x,
                y: f.y,
                z: f.z,
                yaw: f.yaw,
                hp: f.hp,
                maxHp: f.maxHp,
                state: f.state,
                stateTick: f.stateTick,
              });
            }
          }
          this.interpolator.push(performance.now(), remotes);

          for (const cev of parsed.serverSnapshot.events) {
            this.onEvent?.(cev);
          }
        }
      } catch {
        // Pacote malformado ignorado silenciosamente
      }
    };

    ws.onclose = () => {
      if (this.ws === ws) {
        this.online = false;
        this.onStatusChange?.(this.wasmReady ? 'TREINO WASM' : 'TREINO LOCAL');
      }
    };

    ws.onerror = () => {
      if (this.ws === ws) {
        this.online = false;
        this.onStatusChange?.(this.wasmReady ? 'TREINO WASM' : 'TREINO LOCAL');
      }
    };
  }

  public stepInput(
    moveX: number,
    moveZ: number,
    yaw: number,
    lockTarget: number,
    actionCode: number,
  ): boolean {
    if (!this.predicted || !this.wasm) return false;
    this.seq += 1;
    this.clientTick = this.online ? BigInt(this.serverTick) : this.clientTick + 1n;

    const json = this.predicted.predict_local(
      this.seq,
      this.clientTick,
      moveX,
      moveZ,
      yaw,
      lockTarget,
      actionCode,
    );
    const local = JSON.parse(json) as Record<string, unknown> | null;
    if (local) {
      this.localFighter = mapServerFighter(local);
    }

    if (this.online && this.ws && this.ws.readyState === WebSocket.OPEN) {
      const packet = this.wasm.encode_input_cmd(
        this.seq,
        this.clientTick,
        moveX,
        moveZ,
        yaw,
        lockTarget,
        actionCode,
      );
      this.ws.send(packet);
    }
    return true;
  }

  public disconnect(): void {
    if (this.connectTimer !== null) {
      clearTimeout(this.connectTimer);
      this.connectTimer = null;
    }
    if (this.ws) {
      const old = this.ws;
      this.ws = null;
      old.close();
    }
    this.online = false;
  }
}
