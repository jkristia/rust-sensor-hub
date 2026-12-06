use axum::{Json, Router, extract::State, routing::get};

use crate::{models::Reading, state::AppState};

pub fn sensor_routes() -> Router<AppState> {
    Router::new()
        .route("/latest", get(latest))
        .route("/", get(get_readings).post(create_readings))
}
async fn latest() -> Json<Reading> {
    let result: Reading = Reading::new("abc", 1.234);
    println!("{:?} ", result);
    Json(result)
}

#[axum::debug_handler]
async fn create_readings(Json(reading): Json<Reading>) -> &'static str {
    println!("create_readings {:?}", reading);
    "alrity"
}

#[axum::debug_handler]
async fn get_readings(State(state): State<AppState>) -> String {
    //  for now simply return the lengh for the store

    let len = state.store.count();
    println!("get_readings len = {len}");
    Json(len).to_string()
}
