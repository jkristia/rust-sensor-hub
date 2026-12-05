use axum::Json;
use axum::{Router, routing::get};
use serde::Serialize;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(hello))
        .route("/ping", get(pong))
        .nest("/api/sensors", sensor_routes());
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

#[derive(Debug, Serialize)]
struct Reading {
    sensor: String,
    value: f64,
}

impl Reading {
    fn new(sensor: &str, value: f64) -> Self {
        let reading: Reading = Reading {
            sensor: sensor.to_string(),
            value,
        };
        reading // instead of return reading;
    }
}

fn sensor_routes() -> Router {
    Router::new().route("/latest", get(latest))
}
async fn latest() -> Json<Reading> {
    let result: Reading = Reading::new("abc", 1.234);
    println!("{:?} ", result);
    Json(result)
}
