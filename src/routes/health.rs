use axum::{Json, Router, routing::get};

use crate::{models::Reading, state::AppState};

pub fn health_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/ping", get(ping))
}
async fn health() -> Json<Reading> {
    let result: Reading = Reading::new("yes i am alive", 1.234);
    Json(result)
}
async fn ping() -> &'static str {
    "ping to pong"
}
