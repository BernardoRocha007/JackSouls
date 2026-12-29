use std::collections::{BTreeMap, VecDeque};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use jacksouls_core_sim::protocol::{
    ClientMessage, HISTORY_BUFFER_TICKS, InputCmd, PlayerId, ServerMessage, StateSnapshot,
    TICK_RATE_HZ,
};
use jacksouls_core_sim::SimulationWorld;
use tokio::sync::{broadcast, mpsc, Mutex};
use tokio::time::{interval, MissedTickBehavior};

struct RoomHandle {
    input_tx: mpsc::UnboundedSender<(PlayerId, InputCmd)>,
    join_tx: mpsc::UnboundedSender<(PlayerId, Option<u8>)>,
    leave_tx: mpsc::UnboundedSender<PlayerId>,
    snapshot_tx: broadcast::Sender<Vec<u8>>,
    next_id: Mutex<PlayerId>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let (input_tx, mut input_rx) = mpsc::unbounded_channel::<(PlayerId, InputCmd)>();
    let (join_tx, mut join_rx) = mpsc::unbounded_channel::<(PlayerId, Option<u8>)>();
    let (leave_tx, mut leave_rx) = mpsc::unbounded_channel::<PlayerId>();
    let (snapshot_tx, _) = broadcast::channel::<Vec<u8>>(64);

    let room = Arc::new(RoomHandle {
        input_tx,
        join_tx,
        leave_tx,
        snapshot_tx: snapshot_tx.clone(),
        next_id: Mutex::new(1),
    });

    // Loop autoritativo de 60 Hz da sala (zero I/O bloqueante)
    tokio::spawn(async move {
        let mut world = SimulationWorld::new();
        let mut latest_inputs: BTreeMap<PlayerId, InputCmd> = BTreeMap::new();
        let mut history: VecDeque<StateSnapshot> = VecDeque::with_capacity(HISTORY_BUFFER_TICKS);
        let mut ticker = interval(Duration::from_secs_f64(1.0 / (TICK_RATE_HZ as f64)));
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            ticker.tick().await;

            while let Ok((id, team_id)) = join_rx.try_recv() {
                let offset = ((id % 6) as f32 - 2.5) * 4.0;
                world.spawn_fighter(id, team_id, offset, 0.2, 0.0, 0.0);
            }
            while let Ok(id) = leave_rx.try_recv() {
                world.remove_fighter(id);
                latest_inputs.remove(&id);
            }
            while let Ok((id, cmd)) = input_rx.try_recv() {
                latest_inputs.insert(id, cmd);
            }

            let events = world.step(&latest_inputs);
            let snap = world.snapshot(0, events);

            if history.len() == HISTORY_BUFFER_TICKS {
                history.pop_front();
            }
            history.push_back(snap.clone());

            // Broadcast a 30 Hz (a cada 2 ticks) ou imediato se houver evento de combate
            if world.tick % 2 == 0 || !snap.events.is_empty() {
                if let Ok(bytes) = postcard::to_allocvec(&ServerMessage::Snapshot(snap)) {
                    let _ = snapshot_tx.send(bytes);
                }
            }
        }
    });

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .with_state(room);

    let addr = SocketAddr::from(([0, 0, 0, 0], 4000));
    tracing::info!("JackSouls server listening on ws://{addr}/ws");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade, State(room): State<Arc<RoomHandle>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, room))
}

async fn handle_socket(socket: WebSocket, room: Arc<RoomHandle>) {
    let player_id = {
        let mut guard = room.next_id.lock().await;
        let id = *guard;
        *guard += 1;
        id
    };

    let (mut sender, mut receiver) = socket.split();
    let mut snap_rx = room.snapshot_tx.subscribe();

    if let Ok(welcome) = postcard::to_allocvec(&ServerMessage::Welcome {
        player_id,
        arena_id: "ruinas_da_fenda".to_string(),
    }) {
        let _ = sender.send(Message::Binary(welcome.into())).await;
    }

    let _ = room.join_tx.send((player_id, None));

    let send_task = tokio::spawn(async move {
        while let Ok(bytes) = snap_rx.recv().await {
            if sender.send(Message::Binary(bytes.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(Message::Binary(data))) = receiver.next().await {
        if let Ok(ClientMessage::Input(cmd)) = postcard::from_bytes(&data) {
            let _ = room.input_tx.send((player_id, cmd));
        }
    }

    send_task.abort();
    let _ = room.leave_tx.send(player_id);
}
