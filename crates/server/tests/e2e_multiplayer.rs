use futures_util::{SinkExt, StreamExt};
use jacksouls_core_sim::protocol::{
    ActionInput, ClientMessage, InputCmd, MatchMode, ServerMessage,
};
use jacksouls_server::build_app;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn two_clients_join_duel_and_exchange_binary_snapshots() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = build_app();

    let server_task = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let ws_url = format!("ws://{addr}/ws");
    let (mut ws_a, _) = tokio_tungstenite::connect_async(&ws_url).await.unwrap();
    let (mut ws_b, _) = tokio_tungstenite::connect_async(&ws_url).await.unwrap();

    let join = postcard::to_allocvec(&ClientMessage::JoinRoom {
        room_id: "test_duel".to_string(),
        mode: MatchMode::Duel1v1,
    })
    .unwrap();

    ws_a.send(Message::Binary(join.clone().into()))
        .await
        .unwrap();
    ws_b.send(Message::Binary(join.into())).await.unwrap();

    let welcome_a = match ws_a.next().await.unwrap().unwrap() {
        Message::Binary(b) => postcard::from_bytes::<ServerMessage>(&b).unwrap(),
        other => panic!("unexpected msg A: {other:?}"),
    };
    let welcome_b = match ws_b.next().await.unwrap().unwrap() {
        Message::Binary(b) => postcard::from_bytes::<ServerMessage>(&b).unwrap(),
        other => panic!("unexpected msg B: {other:?}"),
    };

    let (id_a, id_b) = match (welcome_a, welcome_b) {
        (
            ServerMessage::Welcome { player_id: a, .. },
            ServerMessage::Welcome { player_id: b, .. },
        ) => (a, b),
        _ => panic!("expected welcome messages"),
    };
    assert_ne!(id_a, id_b);

    let input_a = postcard::to_allocvec(&ClientMessage::Input(InputCmd {
        seq: 42,
        client_tick: 1,
        move_x: 1.0,
        move_z: 0.0,
        yaw: 1.57,
        lock_on_target: None,
        action: ActionInput::AttackLight,
    }))
    .unwrap();
    ws_a.send(Message::Binary(input_a.into())).await.unwrap();

    let mut saw_two_fighters = false;
    let mut saw_ack_42 = false;
    for _ in 0..30 {
        if let Some(Ok(Message::Binary(b))) = ws_a.next().await {
            if let Ok(ServerMessage::Snapshot(snap)) = postcard::from_bytes::<ServerMessage>(&b) {
                if snap.fighters.len() == 2 {
                    saw_two_fighters = true;
                }
                if snap.ack_for(id_a) >= 42 {
                    saw_ack_42 = true;
                }
                if saw_two_fighters && saw_ack_42 {
                    break;
                }
            }
        }
    }
    assert!(saw_two_fighters, "expected snapshot with 2 fighters");
    assert!(saw_ack_42, "expected ack >= 42 for player A");

    let health_url = format!("http://{addr}/health");
    let health: serde_json::Value = reqwest::get(&health_url)
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(health["status"], "ok");
    assert!(health["maxTickUs"].as_u64().unwrap() < 2000);

    server_task.abort();
}
