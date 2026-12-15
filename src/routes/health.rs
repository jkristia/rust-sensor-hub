use axum::{Json, Router, routing::get};

use crate::{
    models::{HealthState, HealthStatus, VERSION},
    state::AppState,
};

pub fn health_routes() -> Router<AppState> {
    Router::new().route("/health", get(health))
}
async fn health() -> Json<HealthStatus> {
    let result = HealthStatus {
        status: HealthState::Ok,
        version: VERSION.into(),
    };
    Json(result)
}
