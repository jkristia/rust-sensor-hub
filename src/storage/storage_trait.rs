//  define the interface / trait for the storage

// Send + Sync: every store must be safe to share across threads (axum gives each request a clone of the state)
pub trait ReadingStore: Send + Sync {
    fn count(&self) -> i64;
}
