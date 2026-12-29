use std::net::SocketAddr;

use jacksouls_server::build_app;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let app = build_app();
    let addr = SocketAddr::from(([0, 0, 0, 0], 4000));
    tracing::info!("JackSouls server listening on ws://{addr}/ws");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
