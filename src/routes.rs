// Child module: loads src/routes/sensors.rs and other routes.
// Children live in the folder named after this module (routes.rs → routes/).
mod health;
mod sensors;
use axum::Router;
use health::health_routes;
use sensors::sensor_routes;

// this becomes the main app
pub fn app() -> Router {
    Router::new()
        .merge(health_routes())
        .nest("/api/sensors", sensor_routes())
}
