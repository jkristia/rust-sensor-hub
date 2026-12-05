use axum::Json;
use axum::{Router, routing::get};
use serde::Serialize;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(hello))
        .route("/ping", get(pong))
        .nest("/api/sensor", sensor_routes());
    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();
    println!("listening on localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
async fn hello() -> &'static str {
    "yo yo"
}
async fn pong() -> &'static str {
    "pong"
}

#[derive(Serialize)]
struct Reading {
    sensor: String,
    value: f64,
}

fn sensor_routes() -> Router {
    Router::new().route("/latest", get(latest))
}
async fn latest() -> Json<Reading> {
    let result: Reading = Reading {
        sensor: "abc".to_string(),
        value: 1.23,
    };
    Json(result)
}
