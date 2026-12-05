mod models;
mod routes;
use axum::{Router, routing::get};
use routes::router;

#[tokio::main]
async fn main() {
    let app = Router::new().merge(router());
    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();
    println!("listening on localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
