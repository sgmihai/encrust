use std::cmp::Ordering;
use std::collections::BinaryHeap;
use uuid::Uuid;

/// A schedulable chunk entry in the priority queue.
#[derive(Debug, Clone)]
pub struct QueueEntry {
    pub chunk_id: Uuid,
    pub job_id: Uuid,
    pub composite_score: f64,
    pub job_priority: i32,
    pub chunk_priority: i32,
    pub encoder_name: String,
    pub estimated_cost: f64,
    pub enqueued_at: std::time::Instant,
}

impl QueueEntry {
    pub fn new(
        chunk_id: Uuid,
        job_id: Uuid,
        job_priority: i32,
        chunk_priority: i32,
        encoder_name: impl Into<String>,
        estimated_cost: f64,
    ) -> Self {
        let composite_score = (job_priority as f64 * 0.7) + (chunk_priority as f64 * 0.3);
        Self {
            chunk_id,
            job_id,
            composite_score,
            job_priority,
            chunk_priority,
            encoder_name: encoder_name.into(),
            estimated_cost,
            enqueued_at: std::time::Instant::now(),
        }
    }
}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.chunk_id == other.chunk_id
    }
}

impl Eq for QueueEntry {}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Higher score = higher priority
        self.composite_score
            .partial_cmp(&other.composite_score)
            .unwrap_or(Ordering::Equal)
            // Tie-break: earlier enqueue time wins
            .then_with(|| other.enqueued_at.cmp(&self.enqueued_at))
    }
}

/// A priority queue for chunk scheduling.
#[derive(Debug, Default)]
pub struct ChunkPriorityQueue {
    heap: BinaryHeap<QueueEntry>,
}

impl ChunkPriorityQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, entry: QueueEntry) {
        self.heap.push(entry);
    }

    pub fn pop(&mut self) -> Option<QueueEntry> {
        self.heap.pop()
    }

    pub fn peek(&self) -> Option<&QueueEntry> {
        self.heap.peek()
    }

    pub fn len(&self) -> usize {
        self.heap.len()
    }

    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    /// Remove a specific chunk by ID (e.g., on job abort).
    pub fn remove(&mut self, chunk_id: &Uuid) {
        let entries: Vec<QueueEntry> = self.heap.drain().filter(|e| &e.chunk_id != chunk_id).collect();
        self.heap = entries.into_iter().collect();
    }

    /// Remove all chunks belonging to a job.
    pub fn remove_job(&mut self, job_id: &Uuid) {
        let entries: Vec<QueueEntry> = self.heap.drain().filter(|e| &e.job_id != job_id).collect();
        self.heap = entries.into_iter().collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_ordering() {
        let mut q = ChunkPriorityQueue::new();

        let low = QueueEntry::new(Uuid::new_v4(), Uuid::new_v4(), 25, 25, "ffmpeg", 1.0);
        let high = QueueEntry::new(Uuid::new_v4(), Uuid::new_v4(), 100, 100, "ffmpeg", 1.0);
        let mid = QueueEntry::new(Uuid::new_v4(), Uuid::new_v4(), 50, 50, "ffmpeg", 1.0);

        q.push(low);
        q.push(high);
        q.push(mid);

        let first = q.pop().unwrap();
        assert_eq!(first.job_priority, 100);

        let second = q.pop().unwrap();
        assert_eq!(second.job_priority, 50);

        let third = q.pop().unwrap();
        assert_eq!(third.job_priority, 25);
    }

    #[test]
    fn test_composite_score() {
        let entry = QueueEntry::new(Uuid::new_v4(), Uuid::new_v4(), 100, 0, "ffmpeg", 1.0);
        assert!((entry.composite_score - 70.0).abs() < 0.001);

        let entry2 = QueueEntry::new(Uuid::new_v4(), Uuid::new_v4(), 0, 100, "ffmpeg", 1.0);
        assert!((entry2.composite_score - 30.0).abs() < 0.001);
    }

    #[test]
    fn test_remove_job() {
        let mut q = ChunkPriorityQueue::new();
        let job_id = Uuid::new_v4();
        let other_job = Uuid::new_v4();

        q.push(QueueEntry::new(Uuid::new_v4(), job_id, 50, 50, "ffmpeg", 1.0));
        q.push(QueueEntry::new(Uuid::new_v4(), job_id, 50, 50, "ffmpeg", 1.0));
        q.push(QueueEntry::new(Uuid::new_v4(), other_job, 50, 50, "ffmpeg", 1.0));

        q.remove_job(&job_id);
        assert_eq!(q.len(), 1);
        assert_eq!(q.pop().unwrap().job_id, other_job);
    }
}
