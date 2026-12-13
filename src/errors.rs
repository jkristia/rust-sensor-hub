use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::models::SensorId;

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

pub enum ApiError {
    SensorNotFound(SensorId),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message): (StatusCode, String) = match self {
            ApiError::SensorNotFound(id) => (StatusCode::NOT_FOUND, format!("Sensor '{}' not found", id)),
        };
        let body = ErrorBody {
            error: message,
        };
        (status, Json(body)).into_response()
    }
}
