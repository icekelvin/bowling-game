//! API request and response models

use serde::{Deserialize, Serialize};

/// Request to record a roll
#[derive(Debug, Deserialize)]
pub struct RollRequest {
    pub pins: u8,
}

/// Response for roll validation errors
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: String,
}

/// Query parameters for listing games
#[derive(Debug, Deserialize)]
pub struct ListGamesQuery {
    pub complete: Option<bool>,
    pub limit: Option<u64>,
    pub offset: Option<u64>,
}

/// Query parameters for analytics
#[derive(Debug, Deserialize)]
pub struct AnalyticsQuery {
    pub from: Option<String>,
    pub to: Option<String>,
}
