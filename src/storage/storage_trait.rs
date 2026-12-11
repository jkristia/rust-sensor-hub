//  define the interface / trait for the storage

use crate::models::{Reading, SensorId};

// Send + Sync: every store must be safe to share across threads (axum gives each request a clone of the state)
pub trait ReadingStore: Send + Sync {
    // keep count even if not used
    fn insert(&self, sensor: Reading);
    fn all(&self) -> Vec<Reading>;
    fn get(&self, id: &SensorId) -> Option<Reading>;
}
