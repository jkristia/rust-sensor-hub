use std::sync::Arc;

use crate::storage::ReadingStore;

// Arc - thread safe reference counter
// each request will get a clone of this store
#[derive(Clone)]
pub struct AppState {
    pub store: Arc<dyn ReadingStore>,
}

impl AppState {
    // add a 'constructor' for AppState
    pub fn new(store: Arc<dyn ReadingStore>) -> Self {
        AppState { store }
    }
}
