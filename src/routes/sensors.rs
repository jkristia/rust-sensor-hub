use axum::{Json, Router, routing::get};

use crate::models::Reading;

pub fn sensor_routes() -> Router {
    Router::new().route("/latest", get(latest))
}
async fn latest() -> Json<Reading> {
    let result: Reading = Reading::new("abc", 1.234);
    println!("{:?} ", result);
    Json(result)
}
