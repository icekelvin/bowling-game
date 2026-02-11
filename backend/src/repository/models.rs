//! Database models for games and rolls

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;

/// Database representation of a game
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DbGame {
    pub id: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub final_score: Option<i64>,
    pub is_complete: bool,
}

/// Database representation of a roll
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DbRoll {
    pub id: i64,
    pub game_id: String,
    pub frame_number: i64, // 1-10
    pub roll_number: i64,  // 1-3
    pub pins_knocked: i64, // 0-10
    pub created_at: DateTime<Utc>,
}

/// Input for creating a new game
#[derive(Debug)]
pub struct NewGame {
    pub id: String,
    pub started_at: DateTime<Utc>,
}

/// Input for creating a new roll
#[derive(Debug)]
pub struct NewRoll {
    pub game_id: String,
    pub frame_number: i64,
    pub roll_number: i64,
    pub pins_knocked: i64,
    pub created_at: DateTime<Utc>,
}

/// Input for updating a game when completed
#[derive(Debug)]
pub struct UpdateGameCompletion {
    pub completed_at: DateTime<Utc>,
    pub final_score: i64,
    pub is_complete: bool,
}
