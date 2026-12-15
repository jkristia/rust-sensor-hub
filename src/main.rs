mod errors;
mod extractors;
mod models;
mod routes;
mod state;
mod storage;
use routes::app;

#[tokio::main]
async fn main() {
    let app = app();
    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();
    println!("listening on localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
