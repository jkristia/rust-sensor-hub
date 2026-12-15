use axum::{Json, Router, extract::State, http::StatusCode, routing::get};

use crate::{
    errors::ApiError,
    extractors::{ApiJson, ApiPath},
    models::{Reading, SensorId},
    state::AppState,
};

pub fn sensor_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all_readings).post(create_reading))
        .route("/{id}/latest", get(get_latest_reading))
}

#[axum::debug_handler]
async fn create_reading(
    State(state): State<AppState>,
    ApiJson(reading): ApiJson<Reading>,
) -> StatusCode {
    state.store.insert(reading);
    StatusCode::CREATED
}

#[axum::debug_handler]
async fn get_all_readings(State(state): State<AppState>) -> Json<Vec<Reading>> {
    Json(state.store.all())
}

#[axum::debug_handler]
async fn get_latest_reading(
    State(state): State<AppState>,
    ApiPath(sensor_id): ApiPath<SensorId>,
) -> Result<Json<Reading>, ApiError> {
    let reading = state
        .store.get(&sensor_id) // get Option<Reading> => reading or None
        .ok_or(ApiError::SensorNotFound(sensor_id)) // turn into Result<value, error>, Ok(reading), Err(err)
        ?; // return Err(err) early, success returns value
    Ok(Json(reading)) // value is guarenteed at this point
}
