use std::collections::HashSet;
use uuid::Uuid;

/// The state of a reassembly operation for a job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReassemblyState {
    /// Waiting for all chunks to complete
    Waiting,
    /// All chunks done, reassembly in progress
    InProgress,
    /// Reassembly complete
    Complete,
    /// Reassembly failed
    Failed(String),
}

/// Tracks reassembly state for a single job.
pub struct ReassemblyStateMachine {
    pub job_id: Uuid,
    pub total_chunks: usize,
    pub completed_chunks: HashSet<Uuid>,
    pub state: ReassemblyState,
}

impl ReassemblyStateMachine {
    pub fn new(job_id: Uuid, total_chunks: usize) -> Self {
        Self {
            job_id,
            total_chunks,
            completed_chunks: HashSet::new(),
            state: ReassemblyState::Waiting,
        }
    }

    /// Mark a chunk as complete. Returns true if all chunks are now done.
    pub fn mark_chunk_complete(&mut self, chunk_id: Uuid) -> bool {
        self.completed_chunks.insert(chunk_id);
        self.all_complete()
    }

    /// Returns true if all chunks have been completed.
    pub fn all_complete(&self) -> bool {
        self.completed_chunks.len() >= self.total_chunks
    }

    /// Transition to in-progress state.
    pub fn start_reassembly(&mut self) {
        if self.all_complete() {
            self.state = ReassemblyState::InProgress;
        }
    }

    /// Mark reassembly as complete.
    pub fn complete(&mut self) {
        self.state = ReassemblyState::Complete;
    }

    /// Mark reassembly as failed.
    pub fn fail(&mut self, reason: impl Into<String>) {
        self.state = ReassemblyState::Failed(reason.into());
    }

    pub fn progress_pct(&self) -> f64 {
        if self.total_chunks == 0 {
            return 100.0;
        }
        (self.completed_chunks.len() as f64 / self.total_chunks as f64) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_machine_progression() {
        let job_id = Uuid::new_v4();
        let mut sm = ReassemblyStateMachine::new(job_id, 3);

        assert_eq!(sm.state, ReassemblyState::Waiting);
        assert!((sm.progress_pct() - 0.0).abs() < 0.001);

        let c1 = Uuid::new_v4();
        let c2 = Uuid::new_v4();
        let c3 = Uuid::new_v4();

        assert!(!sm.mark_chunk_complete(c1));
        assert!(!sm.mark_chunk_complete(c2));
        assert!(sm.mark_chunk_complete(c3)); // All done

        assert!((sm.progress_pct() - 100.0).abs() < 0.001);

        sm.start_reassembly();
        assert_eq!(sm.state, ReassemblyState::InProgress);

        sm.complete();
        assert_eq!(sm.state, ReassemblyState::Complete);
    }

    #[test]
    fn test_failure_state() {
        let job_id = Uuid::new_v4();
        let mut sm = ReassemblyStateMachine::new(job_id, 1);
        sm.mark_chunk_complete(Uuid::new_v4());
        sm.start_reassembly();
        sm.fail("ffmpeg concat failed");
        assert!(matches!(sm.state, ReassemblyState::Failed(_)));
    }
}
