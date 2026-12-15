use axum::{Json, Router, http::StatusCode, routing::get};

use crate::{
    models::{HealtStatus, HealthState},
    state::AppState,
};

pub fn health_routes() -> Router<AppState> {
    Router::new().route("/health", get(health))
}
async fn health() -> Result<Json<HealtStatus>, StatusCode> {
    let result = HealtStatus {
        status: HealthState::Ok,
        version: "0.0.1".into(),
    };
    Ok(Json(result))
}
