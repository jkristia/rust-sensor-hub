// Child module: loads src/routes/sensors.rs.
// Children live in the folder named after this module (routes.rs → routes/).
mod health;
mod sensors;
use axum::Router;
use health::health_routes;
use sensors::sensor_routes;

pub fn router() -> Router {
    Router::new()
        .merge(health_routes())
        .nest("/api/sensors", sensor_routes())
}
