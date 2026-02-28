use std::collections::HashMap;
use uuid::Uuid;

/// Per-client effort accumulation.
#[derive(Debug, Default, Clone)]
pub struct ClientEffort {
    pub client_id: Uuid,
    pub total_wall_time_ms: i64,
    pub total_frames_encoded: i64,
    pub total_effort_score: f64,
    pub chunks_completed: u64,
}

/// Accumulates effort records in memory (backed by DB for persistence).
#[derive(Debug, Default)]
pub struct EffortAccumulator {
    records: HashMap<Uuid, ClientEffort>,
}

impl EffortAccumulator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(
        &mut self,
        client_id: Uuid,
        wall_time_ms: i64,
        frames_encoded: i64,
        effort_score: f64,
    ) {
        let entry = self.records.entry(client_id).or_insert_with(|| ClientEffort {
            client_id,
            ..Default::default()
        });
        entry.total_wall_time_ms += wall_time_ms;
        entry.total_frames_encoded += frames_encoded;
        entry.total_effort_score += effort_score;
        entry.chunks_completed += 1;
    }

    pub fn get(&self, client_id: &Uuid) -> Option<&ClientEffort> {
        self.records.get(client_id)
    }

    pub fn all(&self) -> impl Iterator<Item = &ClientEffort> {
        self.records.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_effort_accumulation() {
        let mut acc = EffortAccumulator::new();
        let client_id = Uuid::new_v4();

        acc.record(client_id, 10000, 480, 1.5);
        acc.record(client_id, 8000, 360, 1.2);

        let effort = acc.get(&client_id).unwrap();
        assert_eq!(effort.total_wall_time_ms, 18000);
        assert_eq!(effort.total_frames_encoded, 840);
        assert!((effort.total_effort_score - 2.7).abs() < 0.001);
        assert_eq!(effort.chunks_completed, 2);
    }

    #[test]
    fn test_unknown_client_returns_none() {
        let acc = EffortAccumulator::new();
        assert!(acc.get(&Uuid::new_v4()).is_none());
    }
}
