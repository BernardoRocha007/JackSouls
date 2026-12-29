use std::collections::VecDeque;

use jacksouls_core_sim::protocol::{
    HISTORY_BUFFER_TICKS, MAX_LAG_COMP_TICKS, StateSnapshot,
};

/// Calcula quantos ticks podem ser compensados com teto rígido de 150 ms (9 ticks @ 60 Hz).
pub fn compute_rewind_ticks(server_tick: u64, client_tick: u64) -> u64 {
    server_tick
        .saturating_sub(client_tick)
        .min(MAX_LAG_COMP_TICKS)
}

pub struct HistoryBuffer {
    frames: VecDeque<StateSnapshot>,
}

impl Default for HistoryBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl HistoryBuffer {
    pub fn new() -> Self {
        Self {
            frames: VecDeque::with_capacity(HISTORY_BUFFER_TICKS),
        }
    }

    pub fn push(&mut self, snap: StateSnapshot) {
        if self.frames.len() >= HISTORY_BUFFER_TICKS {
            self.frames.pop_front();
        }
        self.frames.push_back(snap);
    }

    pub fn get_tick(&self, tick: u64) -> Option<&StateSnapshot> {
        let back = self.frames.back()?;
        if tick > back.tick {
            return None;
        }
        let offset = back.tick - tick;
        let len = self.frames.len() as u64;
        if offset >= len {
            return None;
        }
        let idx = (len - 1 - offset) as usize;
        self.frames.get(idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lag_compensation_clamps_high_ping_at_150ms_9_ticks() {
        assert_eq!(compute_rewind_ticks(100, 96), 4);
        assert_eq!(compute_rewind_ticks(100, 60), 9);
        assert_eq!(compute_rewind_ticks(100, 120), 0);
    }
}
