pub mod lag_comp;
pub mod room;
pub mod transport;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use jacksouls_core_sim::protocol::{
    ClientMessage, InputCmd, MatchMode, PlayerId, ServerMessage, TICK_RATE_HZ,
};
use serde::Serialize;
use tokio::sync::{broadcast, mpsc, RwLock};
use tokio::time::{interval, MissedTickBehavior};

use crate::room::MatchRoomCore;

const MAX_PACKET_BYTES: usize = 512;

pub struct RoomHandle {
    pub mode: MatchMode,
    input_tx: mpsc::UnboundedSender<(PlayerId, InputCmd)>,
    join_tx: mpsc::UnboundedSender<PlayerId>,
    leave_tx: mpsc::UnboundedSender<PlayerId>,
    snapshot_tx: broadcast::Sender<Vec<u8>>,
    avg_tick_us: Arc<AtomicU64>,
    max_tick_us: Arc<AtomicU64>,
}

pub struct AppState {
    rooms: RwLock<BTreeMap<String, Arc<RoomHandle>>>,
    next_player_id: AtomicU32,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            rooms: RwLock::new(BTreeMap::new()),
            next_player_id: AtomicU32::new(1),
        }
    }

    async fn get_or_create_room(&self, room_id: String, mode: MatchMode) -> Arc<RoomHandle> {
        {
            let read = self.rooms.read().await;
            if let Some(existing) = read.get(&room_id) {
                return existing.clone();
            }
        }

        let mut write = self.rooms.write().await;
        if let Some(existing) = write.get(&room_id) {
            return existing.clone();
        }

        let (input_tx, mut input_rx) = mpsc::unbounded_channel::<(PlayerId, InputCmd)>();
        let (join_tx, mut join_rx) = mpsc::unbounded_channel::<PlayerId>();
        let (leave_tx, mut leave_rx) = mpsc::unbounded_channel::<PlayerId>();
        let (snapshot_tx, _) = broadcast::channel::<Vec<u8>>(64);
        let avg_tick_us = Arc::new(AtomicU64::new(0));
        let max_tick_us = Arc::new(AtomicU64::new(0));

        let handle = Arc::new(RoomHandle {
            mode,
            input_tx,
            join_tx,
            leave_tx,
            snapshot_tx: snapshot_tx.clone(),
            avg_tick_us: avg_tick_us.clone(),
            max_tick_us: max_tick_us.clone(),
        });

        let rid = room_id.clone();
        tokio::spawn(async move {
            let mut core = MatchRoomCore::new(rid, mode);
            let mut ticker = interval(Duration::from_secs_f64(1.0 / (TICK_RATE_HZ as f64)));
            ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

            loop {
                ticker.tick().await;

                while let Ok(id) = join_rx.try_recv() {
                    core.add_player(id);
                }
                while let Ok(id) = leave_rx.try_recv() {
                    core.remove_player(id);
                }
                while let Ok((id, cmd)) = input_rx.try_recv() {
                    core.submit_input(id, cmd);
                }

                if core.player_count() == 0 {
                    continue;
                }

                let (snap, events) = core.tick_once();
                avg_tick_us.store(core.avg_tick_us().round() as u64, Ordering::Relaxed);
                max_tick_us.store(core.max_tick_us as u64, Ordering::Relaxed);

                // Broadcast a 30 Hz (a cada 2 ticks) ou imediato se houver evento de combate
                if core.world.tick % 2 == 0 || !events.is_empty() {
                    if let Ok(bytes) = postcard::to_allocvec(&ServerMessage::Snapshot(snap)) {
                        let _ = snapshot_tx.send(bytes);
                    }
                }
            }
        });

        write.insert(room_id, handle.clone());
        handle
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HealthResponse {
    status: &'static str,
    active_rooms: usize,
    avg_tick_us: u64,
    max_tick_us: u64,
}

pub fn build_app() -> Router {
    let state = Arc::new(AppState::new());
    Router::new()
        .route("/health", get(health_handler))
        .route("/ws", get(ws_handler))
        .with_state(state)
}

async fn health_handler(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let rooms = state.rooms.read().await;
    let mut sum_avg = 0_u64;
    let mut max_us = 0_u64;
    for r in rooms.values() {
        sum_avg += r.avg_tick_us.load(Ordering::Relaxed);
        max_us = max_us.max(r.max_tick_us.load(Ordering::Relaxed));
    }
    let avg_us = if rooms.is_empty() {
        0
    } else {
        sum_avg / rooms.len() as u64
    };
    Json(HealthResponse {
        status: "ok",
        active_rooms: rooms.len(),
        avg_tick_us: avg_us,
        max_tick_us: max_us,
    })
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

fn is_valid_room_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 24
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let player_id = state.next_player_id.fetch_add(1, Ordering::Relaxed);
    let (mut sender, mut receiver) = socket.split();

    let mut active_room: Option<Arc<RoomHandle>> = None;
    let mut send_task: Option<tokio::task::JoinHandle<()>> = None;

    while let Some(Ok(Message::Binary(data))) = receiver.next().await {
        if data.len() > MAX_PACKET_BYTES {
            continue;
        }
        let Ok(msg) = postcard::from_bytes::<ClientMessage>(&data) else {
            continue;
        };

        match msg {
            ClientMessage::JoinRoom { room_id, mode } => {
                if !is_valid_room_id(&room_id) {
                    continue;
                }
                let room = state.get_or_create_room(room_id, mode).await;
                let mut rx = room.snapshot_tx.subscribe();
                let _ = room.join_tx.send(player_id);

                if let Ok(welcome) = postcard::to_allocvec(&ServerMessage::Welcome {
                    player_id,
                    arena_id: "ruinas_da_fenda".to_string(),
                    mode: room.mode,
                }) {
                    let _ = sender.send(Message::Binary(welcome.into())).await;
                }

                let mut tx_clone = sender;
                send_task = Some(tokio::spawn(async move {
                    while let Ok(bytes) = rx.recv().await {
                        if tx_clone.send(Message::Binary(bytes.into())).await.is_err() {
                            break;
                        }
                    }
                }));

                active_room = Some(room);
                break;
            }
            ClientMessage::Input(_) => {}
        }
    }

    if let Some(room) = active_room {
        while let Some(Ok(Message::Binary(data))) = receiver.next().await {
            if data.len() > MAX_PACKET_BYTES {
                continue;
            }
            if let Ok(ClientMessage::Input(cmd)) = postcard::from_bytes::<ClientMessage>(&data) {
                let _ = room.input_tx.send((player_id, cmd));
            }
        }
        let _ = room.leave_tx.send(player_id);
    }

    if let Some(task) = send_task {
        task.abort();
    }
}
