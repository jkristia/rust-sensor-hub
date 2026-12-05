use axum::{Json, Router, routing::get, routing::post};

use crate::models::Reading;

pub fn sensor_routes() -> Router {
    Router::new()
        .route("/latest", get(latest))
        .route("/", post(create_readings))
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
