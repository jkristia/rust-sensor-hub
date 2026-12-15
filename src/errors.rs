use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection},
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
    PathRejected(PathRejection),
    JsonRejected(JsonRejection),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message): (StatusCode, String) = match self {
            Self::SensorNotFound(id) => (StatusCode::NOT_FOUND, format!("Sensor '{id}' not found")),
            Self::PathRejected(rejection) => (rejection.status(), rejection.body_text()),
            Self::JsonRejected(rejection) => (rejection.status(), rejection.body_text()),
        };
        let body = ErrorBody { error: message };
        (status, Json(body)).into_response()
    }
}

impl From<PathRejection> for ApiError {
    fn from(value: PathRejection) -> Self {
        Self::PathRejected(value)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(value: JsonRejection) -> Self {
        Self::JsonRejected(value)
    }
}
