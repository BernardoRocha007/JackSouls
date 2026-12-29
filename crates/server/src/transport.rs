use jacksouls_core_sim::protocol::PlayerId;

/// Abstração de transporte para desacoplar o loop de sala de WebSocket / WebTransport.
pub trait NetTransport: Send + Sync {
    fn broadcast_binary(&self, payload: Vec<u8>);
    fn send_binary(&self, target: PlayerId, payload: Vec<u8>);
}
