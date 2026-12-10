use axum::{Json, Router, extract::State, http::StatusCode, routing::get};

use crate::{models::Reading, state::AppState};

pub fn sensor_routes() -> Router<AppState> {
    Router::new()
        .route("/latest", get(latest))
        .route("/", get(get_all_readings).post(create_reading))
}
async fn latest() -> Json<Reading> {
    let result: Reading = Reading::new("abc", 1.234);
    println!("{:?} ", result);
    Json(result)
}

#[axum::debug_handler]
async fn create_reading(State(state): State<AppState>, Json(reading): Json<Reading>) -> StatusCode {
    state.store.insert(reading);
    StatusCode::CREATED
}

#[axum::debug_handler]
async fn get_all_readings(State(state): State<AppState>) -> Json<Vec<Reading>> {
    Json(state.store.all())
}
