use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};

use crate::{
    models::{Reading, SensorId},
    state::AppState,
};

pub fn sensor_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all_readings).post(create_reading))
        .route("/{id}/latest", get(get_latest_reading))
}

#[axum::debug_handler]
async fn create_reading(State(state): State<AppState>, Json(reading): Json<Reading>) -> StatusCode {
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
    Path(id): Path<String>,
) -> Result<Json<Reading>, StatusCode> {
    // SensorId::new returns a Result, and to get to the error string we need to use 'match'
    let sensor_id = match SensorId::new(&id) {
        Ok(_id) => _id,
        Err(e) => {
            println!("invalid sensor id: {e}");
            return Err(StatusCode::BAD_REQUEST);
        }
    };
    // another option if not interested in the error string
    // let Ok(sensor_id) = SensorId::new(&id) else {
    //     return Err(StatusCode::BAD_REQUEST);
    // };
    let reading = state.store.get(&sensor_id);
    match reading {
        Some(r) => Ok(Json(r)),
        None => Err(StatusCode::NOT_FOUND),
    }
}
