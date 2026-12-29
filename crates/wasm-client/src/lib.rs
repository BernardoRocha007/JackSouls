use std::collections::BTreeMap;

use jacksouls_core_sim::protocol::InputCmd;
use jacksouls_core_sim::SimulationWorld;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct PredictedClient {
    local_id: u32,
    world: SimulationWorld,
}

#[wasm_bindgen]
impl PredictedClient {
    #[wasm_bindgen(constructor)]
    pub fn new(local_id: u32, x: f32, y: f32, z: f32, yaw: f32) -> Self {
        let mut world = SimulationWorld::new();
        world.spawn_fighter(local_id, None, x, y, z, yaw);
        Self { local_id, world }
    }

    pub fn step_encoded(&mut self, input_bytes: &[u8]) -> Result<Vec<u8>, JsValue> {
        let cmd: InputCmd = postcard::from_bytes(input_bytes)
            .map_err(|e| JsValue::from_str(&format!("decode input: {e}")))?;
        let mut map = BTreeMap::new();
        map.insert(self.local_id, cmd);
        let events = self.world.step(&map);
        let snap = self.world.snapshot(cmd.seq, events);
        postcard::to_allocvec(&snap).map_err(|e| JsValue::from_str(&format!("encode snap: {e}")))
    }
}
