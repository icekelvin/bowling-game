//! Game service for managing bowling game state and persistence

use crate::repository::{NewRoll, Repository};
use crate::services::{GameState, ScoringError};
use chrono::Utc;

/// Error types for game service operations
#[derive(Debug)]
pub enum GameServiceError {
    GameNotFound(String),
    GameAlreadyComplete(String),
    InvalidRoll(String),
    DatabaseError(String),
}

impl std::fmt::Display for GameServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameServiceError::GameNotFound(msg) => write!(f, "Game not found: {}", msg),
            GameServiceError::GameAlreadyComplete(msg) => {
                write!(f, "Game already complete: {}", msg)
            }
            GameServiceError::InvalidRoll(msg) => write!(f, "Invalid roll: {}", msg),
            GameServiceError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
        }
    }
}

impl From<sqlx::Error> for GameServiceError {
    fn from(err: sqlx::Error) -> Self {
        GameServiceError::DatabaseError(err.to_string())
    }
}

impl From<ScoringError> for GameServiceError {
    fn from(err: ScoringError) -> Self {
        match err {
            ScoringError::InvalidRollValue => {
                GameServiceError::InvalidRoll("Roll must be between 0 and 10".to_string())
            }
            ScoringError::RollExceedsAvailablePins => {
                GameServiceError::InvalidRoll("Roll exceeds available pins".to_string())
            }
            ScoringError::TooManyRolls => {
                GameServiceError::InvalidRoll("Too many rolls for game".to_string())
            }
            ScoringError::GameAlreadyComplete => {
                GameServiceError::GameAlreadyComplete("Game is already complete".to_string())
            }
        }
    }
}

/// Game service
pub struct GameService {
    repo: Repository,
}

impl GameService {
    /// Create a new game service
    pub fn new(repo: Repository) -> Self {
        Self { repo }
    }

    /// Create a new game
    pub async fn create_game(&self) -> Result<GameResponse, GameServiceError> {
        let db_game = self.repo.create_game().await?;
        Ok(GameResponse::from_db(db_game, &GameState::new()))
    }

    /// Get a game by ID with its current state
    pub async fn get_game(&self, id: &str) -> Result<GameResponse, GameServiceError> {
        let db_game: crate::repository::DbGame = self
            .repo
            .get_game_by_id(id)
            .await
            .map_err(|_| GameServiceError::GameNotFound(id.to_string()))?;

        // Reconstruct game state from rolls
        let rolls = self.repo.get_rolls_by_game(id).await?;
        let mut game_state = GameState::new();

        for roll in rolls {
            game_state
                .add_roll(roll.pins_knocked as u8)
                .map_err(|e| GameServiceError::InvalidRoll(e.to_string()))?;
        }

        Ok(GameResponse::from_db(db_game, &game_state))
    }

    /// Record a roll for a game
    pub async fn record_roll(&self, id: &str, pins: u8) -> Result<GameResponse, GameServiceError> {
        // Get current game
        let db_game: crate::repository::DbGame = self
            .repo
            .get_game_by_id(id)
            .await
            .map_err(|_| GameServiceError::GameNotFound(id.to_string()))?;

        if db_game.is_complete {
            return Err(GameServiceError::GameAlreadyComplete(id.to_string()));
        }

        // Reconstruct current state
        let rolls = self.repo.get_rolls_by_game(id).await?;
        let mut game_state = GameState::new();
        for roll in &rolls {
            game_state
                .add_roll(roll.pins_knocked as u8)
                .map_err(|e| GameServiceError::InvalidRoll(e.to_string()))?;
        }

        // Add the new roll
        game_state.add_roll(pins)?;

        // Determine frame and roll numbers
        let current_frame = game_state.current_frame_number();
        let frame_rolls = &game_state.frames[game_state.current_frame].rolls;
        let roll_number = frame_rolls.len() as i64;

        // Persist the roll
        let new_roll = NewRoll {
            game_id: id.to_string(),
            frame_number: current_frame as i64,
            roll_number,
            pins_knocked: pins as i64,
            created_at: Utc::now(),
        };
        self.repo.create_roll(new_roll).await?;

        // Check if game is complete
        if game_state.is_complete {
            let final_score = game_state.calculate_score();
            let update = crate::repository::UpdateGameCompletion {
                completed_at: Utc::now(),
                final_score: final_score as i64,
                is_complete: true,
            };
            let db_game = self.repo.update_game_completion(id, update).await?;
            Ok(GameResponse::from_db(db_game, &game_state))
        } else {
            // Refresh game from DB to get updated state
            let db_game = self.repo.get_game_by_id(id).await?;
            Ok(GameResponse::from_db(db_game, &game_state))
        }
    }

    /// List all games with optional pagination
    pub async fn list_games(
        &self,
        complete_only: bool,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<GameSummary>, GameServiceError> {
        let db_games: Vec<crate::repository::DbGame> =
            self.repo.list_games(complete_only, limit, offset).await?;
        Ok(db_games.into_iter().map(GameSummary::from_db).collect())
    }
}

/// Response containing full game state
#[derive(serde::Serialize)]
pub struct GameResponse {
    pub id: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub final_score: Option<i64>,
    pub is_complete: bool,
    pub frames: Vec<FrameResponse>,
    pub current_frame: usize,
}

impl GameResponse {
    fn from_db(db_game: crate::repository::DbGame, state: &GameState) -> Self {
        Self {
            id: db_game.id,
            started_at: db_game.started_at.to_rfc3339(),
            completed_at: db_game
                .completed_at
                .map(|d: chrono::DateTime<chrono::Utc>| d.to_rfc3339()),
            final_score: db_game.final_score,
            is_complete: db_game.is_complete,
            frames: state
                .frames
                .iter()
                .map(FrameResponse::from_domain)
                .collect(),
            current_frame: state.current_frame,
        }
    }
}

/// Summary of a game for list views
#[derive(serde::Serialize)]
pub struct GameSummary {
    pub id: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub final_score: Option<i64>,
    pub is_complete: bool,
}

impl GameSummary {
    fn from_db(db_game: crate::repository::DbGame) -> Self {
        Self {
            id: db_game.id,
            started_at: db_game.started_at.to_rfc3339(),
            completed_at: db_game
                .completed_at
                .map(|d: chrono::DateTime<chrono::Utc>| d.to_rfc3339()),
            final_score: db_game.final_score,
            is_complete: db_game.is_complete,
        }
    }
}

/// Frame data for API responses
#[derive(serde::Serialize)]
pub struct FrameResponse {
    pub frame_number: usize,
    pub rolls: Vec<u8>,
    pub score: Option<u16>,
    pub is_strike: bool,
    pub is_spare: bool,
}

impl FrameResponse {
    fn from_domain(frame: &crate::services::Frame) -> Self {
        Self {
            frame_number: 0, // Will be set by caller
            rolls: frame.rolls.clone(),
            score: frame.score,
            is_strike: frame.is_strike(),
            is_spare: frame.is_spare(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    async fn create_test_service() -> GameService {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        let repo = Repository::new(pool.clone());
        repo.init_schema().await.unwrap();
        GameService::new(repo)
    }

    #[tokio::test]
    async fn test_create_game() {
        let service = create_test_service().await;
        let game = service.create_game().await.unwrap();
        assert!(!game.is_complete);
        assert_eq!(game.frames.len(), 10);
    }

    #[tokio::test]
    async fn test_record_roll() {
        let service = create_test_service().await;
        let game = service.create_game().await.unwrap();
        let game_id = game.id;

        let updated = service.record_roll(&game_id, 5).await.unwrap();
        assert_eq!(updated.frames[0].rolls, vec![5]);
    }

    #[tokio::test]
    async fn test_record_strike() {
        let service = create_test_service().await;
        let game = service.create_game().await.unwrap();
        let game_id = game.id;

        let updated = service.record_roll(&game_id, 10).await.unwrap();
        assert_eq!(updated.frames[0].rolls, vec![10]);
        assert_eq!(updated.current_frame, 1); // Moved to frame 2
    }

    #[tokio::test]
    async fn test_invalid_roll() {
        let service = create_test_service().await;
        let game = service.create_game().await.unwrap();
        let game_id = game.id;

        service.record_roll(&game_id, 6).await.unwrap();
        let result = service.record_roll(&game_id, 5).await;
        assert!(matches!(result, Err(GameServiceError::InvalidRoll(_))));
    }

    #[tokio::test]
    async fn test_complete_game() {
        let service = create_test_service().await;
        let game = service.create_game().await.unwrap();
        let game_id = game.id;

        // Roll all ones (20 rolls)
        for _ in 0..20 {
            let game = service.record_roll(&game_id, 1).await.unwrap();
            if game.is_complete {
                assert_eq!(game.final_score, Some(20));
                return;
            }
        }
        panic!("Game should be complete");
    }

    #[tokio::test]
    async fn test_get_game_reconstructs_state() {
        let service = create_test_service().await;
        let game = service.create_game().await.unwrap();
        let game_id = game.id.clone();

        service.record_roll(&game_id, 10).await.unwrap();
        service.record_roll(&game_id, 5).await.unwrap();
        service.record_roll(&game_id, 3).await.unwrap();

        let fetched = service.get_game(&game_id).await.unwrap();
        assert_eq!(fetched.frames[0].rolls, vec![10]);
        assert_eq!(fetched.frames[1].rolls, vec![5, 3]);
    }
}
