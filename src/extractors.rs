use axum::extract::{FromRequestParts, Path};

use crate::errors::ApiError;

#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(ApiError))]
pub struct ApiPath<T>(pub T);
