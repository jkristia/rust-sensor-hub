// Child module: loads src/routes/sensors.rs and other routes.
// Children live in the folder named after this module (routes.rs → routes/).
mod health;
mod sensors;
use std::sync::Arc;

use axum::Router;
use health::health_routes;
use sensors::sensor_routes;

use crate::{state::AppState, storage::MemoryStore};

// this becomes the main app
pub fn app() -> Router {
    //
    let store = Arc::new(MemoryStore::default());
    let state = AppState::new(store);
    Router::new()
        .merge(health_routes())
        .nest("/api/sensors", sensor_routes())
        .with_state(state)
}
