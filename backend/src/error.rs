use actix_web::{error::ResponseError, http::StatusCode, HttpResponse};
use serde::Serialize;
use std::fmt;

#[derive(Debug)]
pub enum ApiError {
    GameNotFound(String),
    GameAlreadyComplete(String),
    InvalidRoll(String),
    DatabaseError(String),
    InternalError(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::GameNotFound(id) => write!(f, "Game not found: {}", id),
            ApiError::GameAlreadyComplete(msg) => write!(f, "Game is already complete: {}", msg),
            ApiError::InvalidRoll(msg) => write!(f, "Invalid roll: {}", msg),
            ApiError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            ApiError::InternalError(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        let (status, code) = match self {
            ApiError::GameNotFound(_) => (StatusCode::NOT_FOUND, "GAME_NOT_FOUND"),
            ApiError::GameAlreadyComplete(_) => (StatusCode::BAD_REQUEST, "GAME_ALREADY_COMPLETE"),
            ApiError::InvalidRoll(_) => (StatusCode::BAD_REQUEST, "INVALID_ROLL"),
            ApiError::DatabaseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR"),
            ApiError::InternalError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR"),
        };

        HttpResponse::build(status).json(ErrorResponse {
            error: self.to_string(),
            code: code.to_string(),
        })
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => ApiError::GameNotFound("resource".to_string()),
            _ => ApiError::DatabaseError(err.to_string()),
        }
    }
}

impl From<crate::services::GameServiceError> for ApiError {
    fn from(err: crate::services::GameServiceError) -> Self {
        match err {
            crate::services::GameServiceError::GameNotFound(id) => ApiError::GameNotFound(id),
            crate::services::GameServiceError::GameAlreadyComplete(msg) => {
                ApiError::GameAlreadyComplete(msg)
            }
            crate::services::GameServiceError::InvalidRoll(msg) => ApiError::InvalidRoll(msg),
            crate::services::GameServiceError::DatabaseError(msg) => ApiError::DatabaseError(msg),
        }
    }
}
