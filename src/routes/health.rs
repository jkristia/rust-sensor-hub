use axum::{Json, Router, http::StatusCode, routing::get};

use crate::{
    models::{Reading, SensorId},
    state::AppState,
};

pub fn health_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/ping", get(ping))
}
async fn health() -> Result<Json<Reading>, StatusCode> {
    let Ok(id) = SensorId::new("yes_i_am-alive") else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let result: Reading = Reading::new(&id, 1.234);
    Ok(Json(result))
}
async fn ping() -> &'static str {
    "ping to pong"
}
