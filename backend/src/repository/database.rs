//! Database connection and repository layer

use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use super::models::{DbGame, DbRoll, NewGame, NewRoll, UpdateGameCompletion};

/// Database repository
#[derive(Clone)]
pub struct Repository {
    pool: SqlitePool,
}

impl Repository {
    /// Create a new repository from a connection pool
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Initialize the database schema
    pub async fn init_schema(&self) -> Result<(), sqlx::Error> {
        let schema = include_str!("../../migrations/schema.sql");
        sqlx::query(schema).execute(&self.pool).await?;
        Ok(())
    }

    // ==================== Games ====================

    /// Create a new game
    pub async fn create_game(&self) -> Result<DbGame, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let new_game = NewGame {
            id: id.clone(),
            started_at: now,
        };

        sqlx::query(
            "INSERT INTO games (id, started_at, is_complete)
             VALUES (?1, ?2, 0)",
        )
        .bind(&new_game.id)
        .bind(&new_game.started_at)
        .execute(&self.pool)
        .await?;

        self.get_game_by_id(&id).await
    }

    /// Get a game by ID
    pub async fn get_game_by_id(&self, id: &str) -> Result<DbGame, sqlx::Error> {
        sqlx::query_as::<_, DbGame>(
            "SELECT id, started_at, completed_at, final_score, is_complete
             FROM games WHERE id = ?1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    /// List all games, optionally filtered by completion status with pagination
    pub async fn list_games(
        &self,
        complete_only: bool,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<DbGame>, sqlx::Error> {
        let limit = limit.unwrap_or(100);
        let offset = offset.unwrap_or(0);

        let query = if complete_only {
            "SELECT id, started_at, completed_at, final_score, is_complete
             FROM games WHERE is_complete = 1
             ORDER BY completed_at DESC
             LIMIT ?1 OFFSET ?2"
        } else {
            "SELECT id, started_at, completed_at, final_score, is_complete
             FROM games
             ORDER BY COALESCE(completed_at, started_at) DESC
             LIMIT ?1 OFFSET ?2"
        };

        sqlx::query_as::<_, DbGame>(query)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
    }

    /// Update game completion status
    pub async fn update_game_completion(
        &self,
        id: &str,
        update: UpdateGameCompletion,
    ) -> Result<DbGame, sqlx::Error> {
        sqlx::query(
            "UPDATE games
             SET completed_at = ?1, final_score = ?2, is_complete = ?3
             WHERE id = ?4",
        )
        .bind(&update.completed_at)
        .bind(update.final_score)
        .bind(update.is_complete)
        .bind(id)
        .execute(&self.pool)
        .await?;

        self.get_game_by_id(id).await
    }

    /// Delete a game (cascades to rolls)
    pub async fn delete_game(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM games WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // ==================== Rolls ====================

    /// Create a new roll
    pub async fn create_roll(&self, new_roll: NewRoll) -> Result<DbRoll, sqlx::Error> {
        let result = sqlx::query(
            "INSERT INTO rolls (game_id, frame_number, roll_number, pins_knocked, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(&new_roll.game_id)
        .bind(new_roll.frame_number)
        .bind(new_roll.roll_number)
        .bind(new_roll.pins_knocked)
        .bind(&new_roll.created_at)
        .execute(&self.pool)
        .await?;

        let id = result.last_insert_rowid();

        // Fetch the inserted roll by ID
        sqlx::query_as::<_, DbRoll>(
            "SELECT id, game_id, frame_number, roll_number, pins_knocked, created_at
             FROM rolls WHERE id = ?1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    /// Get all rolls for a game
    pub async fn get_rolls_by_game(&self, game_id: &str) -> Result<Vec<DbRoll>, sqlx::Error> {
        sqlx::query_as::<_, DbRoll>(
            "SELECT id, game_id, frame_number, roll_number, pins_knocked, created_at
             FROM rolls
             WHERE game_id = ?1
             ORDER BY frame_number, roll_number",
        )
        .bind(game_id)
        .fetch_all(&self.pool)
        .await
    }

    /// Get statistics about games, optionally filtered by date range
    pub async fn get_game_stats(
        &self,
        from_date: Option<chrono::DateTime<chrono::Utc>>,
        to_date: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<GameStats, sqlx::Error> {
        let query = match (from_date, to_date) {
            (Some(from), Some(to)) => {
                format!(
                    "SELECT
                        COUNT(*) as total_games,
                        COALESCE(AVG(final_score), 0) as average_score,
                        COALESCE(MAX(final_score), 0) as high_score,
                        COALESCE(MIN(final_score), 0) as low_score
                     FROM games WHERE is_complete = 1
                     AND completed_at >= '{}' AND completed_at <= '{}'",
                    from.to_rfc3339(),
                    to.to_rfc3339()
                )
            }
            (Some(from), None) => {
                format!(
                    "SELECT
                        COUNT(*) as total_games,
                        COALESCE(AVG(final_score), 0) as average_score,
                        COALESCE(MAX(final_score), 0) as high_score,
                        COALESCE(MIN(final_score), 0) as low_score
                     FROM games WHERE is_complete = 1
                     AND completed_at >= '{}'",
                    from.to_rfc3339()
                )
            }
            (None, Some(to)) => {
                format!(
                    "SELECT
                        COUNT(*) as total_games,
                        COALESCE(AVG(final_score), 0) as average_score,
                        COALESCE(MAX(final_score), 0) as high_score,
                        COALESCE(MIN(final_score), 0) as low_score
                     FROM games WHERE is_complete = 1
                     AND completed_at <= '{}'",
                    to.to_rfc3339()
                )
            }
            (None, None) => {
                "SELECT
                    COUNT(*) as total_games,
                    COALESCE(AVG(final_score), 0) as average_score,
                    COALESCE(MAX(final_score), 0) as high_score,
                    COALESCE(MIN(final_score), 0) as low_score
                 FROM games WHERE is_complete = 1"
                    .to_string()
            }
        };

        let row = sqlx::query(&query).fetch_one(&self.pool).await?;

        Ok(GameStats {
            total_games: row.try_get("total_games").unwrap_or(0),
            average_score: row.try_get("average_score").unwrap_or(0.0),
            high_score: row.try_get("high_score").unwrap_or(0),
            low_score: row.try_get("low_score").unwrap_or(0),
        })
    }

    /// Get score history for trends, optionally filtered by date range
    pub async fn get_score_history(
        &self,
        limit: Option<i64>,
        from_date: Option<chrono::DateTime<chrono::Utc>>,
        to_date: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Vec<ScoreHistoryEntry>, sqlx::Error> {
        let limit = limit.unwrap_or(100);

        let query = match (from_date, to_date) {
            (Some(from), Some(to)) => format!(
                "SELECT id, completed_at as date, final_score as score
                 FROM games
                 WHERE is_complete = 1
                 AND completed_at >= '{}' AND completed_at <= '{}'
                 ORDER BY completed_at ASC
                 LIMIT {}",
                from.to_rfc3339(),
                to.to_rfc3339(),
                limit
            ),
            (Some(from), None) => format!(
                "SELECT id, completed_at as date, final_score as score
                 FROM games
                 WHERE is_complete = 1
                 AND completed_at >= '{}'
                 ORDER BY completed_at ASC
                 LIMIT {}",
                from.to_rfc3339(),
                limit
            ),
            (None, Some(to)) => format!(
                "SELECT id, completed_at as date, final_score as score
                 FROM games
                 WHERE is_complete = 1
                 AND completed_at <= '{}'
                 ORDER BY completed_at ASC
                 LIMIT {}",
                to.to_rfc3339(),
                limit
            ),
            (None, None) => format!(
                "SELECT id, completed_at as date, final_score as score
                 FROM games
                 WHERE is_complete = 1
                 ORDER BY completed_at ASC
                 LIMIT {}",
                limit
            ),
        };

        sqlx::query_as::<_, ScoreHistoryEntry>(&query)
            .fetch_all(&self.pool)
            .await
    }

    /// Get all rolls for analytics (strike/spare calculations)
    pub async fn get_all_rolls(&self) -> Result<Vec<DbRoll>, sqlx::Error> {
        sqlx::query_as::<_, DbRoll>(
            "SELECT id, game_id, frame_number, roll_number, pins_knocked, created_at
             FROM rolls
             ORDER BY game_id, frame_number, roll_number",
        )
        .fetch_all(&self.pool)
        .await
    }

    /// Get rolls for games completed within a date range
    pub async fn get_rolls_by_date_range(
        &self,
        from_date: Option<chrono::DateTime<chrono::Utc>>,
        to_date: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Vec<DbRoll>, sqlx::Error> {
        let query = match (from_date, to_date) {
            (Some(from), Some(to)) => format!(
                "SELECT r.id, r.game_id, r.frame_number, r.roll_number, r.pins_knocked, r.created_at
                 FROM rolls r
                 JOIN games g ON r.game_id = g.id
                 WHERE g.is_complete = 1
                 AND g.completed_at >= '{}' AND g.completed_at <= '{}'
                 ORDER BY r.game_id, r.frame_number, r.roll_number",
                from.to_rfc3339(),
                to.to_rfc3339()
            ),
            (Some(from), None) => format!(
                "SELECT r.id, r.game_id, r.frame_number, r.roll_number, r.pins_knocked, r.created_at
                 FROM rolls r
                 JOIN games g ON r.game_id = g.id
                 WHERE g.is_complete = 1
                 AND g.completed_at >= '{}'
                 ORDER BY r.game_id, r.frame_number, r.roll_number",
                from.to_rfc3339()
            ),
            (None, Some(to)) => format!(
                "SELECT r.id, r.game_id, r.frame_number, r.roll_number, r.pins_knocked, r.created_at
                 FROM rolls r
                 JOIN games g ON r.game_id = g.id
                 WHERE g.is_complete = 1
                 AND g.completed_at <= '{}'
                 ORDER BY r.game_id, r.frame_number, r.roll_number",
                to.to_rfc3339()
            ),
            (None, None) => {
                "SELECT id, game_id, frame_number, roll_number, pins_knocked, created_at
                 FROM rolls
                 ORDER BY game_id, frame_number, roll_number"
                    .to_string()
            }
        };

        sqlx::query_as::<_, DbRoll>(&query)
            .fetch_all(&self.pool)
            .await
    }
}

/// Statistics summary for games
#[derive(Debug)]
pub struct GameStats {
    pub total_games: i64,
    pub average_score: f64,
    pub high_score: i64,
    pub low_score: i64,
}

/// Entry for score history
#[derive(Debug, sqlx::FromRow)]
pub struct ScoreHistoryEntry {
    pub id: String,
    pub date: chrono::DateTime<chrono::Utc>,
    pub score: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn create_test_pool() -> SqlitePool {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        let repo = Repository::new(pool.clone());
        repo.init_schema().await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_create_game() {
        let pool = create_test_pool().await;
        let repo = Repository::new(pool);

        let game = repo.create_game().await.unwrap();
        assert!(!game.is_complete);
        assert!(game.completed_at.is_none());
        assert!(game.final_score.is_none());
    }

    #[tokio::test]
    async fn test_get_game_by_id() {
        let pool = create_test_pool().await;
        let repo = Repository::new(pool);

        let created = repo.create_game().await.unwrap();
        let fetched = repo.get_game_by_id(&created.id).await.unwrap();
        assert_eq!(created.id, fetched.id);
    }

    #[tokio::test]
    async fn test_create_and_get_rolls() {
        let pool = create_test_pool().await;
        let repo = Repository::new(pool);

        let game = repo.create_game().await.unwrap();

        let new_roll = NewRoll {
            game_id: game.id.clone(),
            frame_number: 1,
            roll_number: 1,
            pins_knocked: 7,
            created_at: Utc::now(),
        };

        let created = repo.create_roll(new_roll).await.unwrap();
        assert_eq!(created.pins_knocked, 7);
        assert_eq!(created.frame_number, 1);

        let rolls = repo.get_rolls_by_game(&game.id).await.unwrap();
        assert_eq!(rolls.len(), 1);
        assert_eq!(rolls[0].pins_knocked, 7);
    }

    #[tokio::test]
    async fn test_update_game_completion() {
        let pool = create_test_pool().await;
        let repo = Repository::new(pool);

        let game = repo.create_game().await.unwrap();

        let update = UpdateGameCompletion {
            completed_at: Utc::now(),
            final_score: 150,
            is_complete: true,
        };

        let updated = repo.update_game_completion(&game.id, update).await.unwrap();
        assert!(updated.is_complete);
        assert_eq!(updated.final_score, Some(150));
        assert!(updated.completed_at.is_some());
    }

    #[tokio::test]
    async fn test_delete_game_cascades_to_rolls() {
        let pool = create_test_pool().await;
        let repo = Repository::new(pool);

        let game = repo.create_game().await.unwrap();

        let new_roll = NewRoll {
            game_id: game.id.clone(),
            frame_number: 1,
            roll_number: 1,
            pins_knocked: 5,
            created_at: Utc::now(),
        };
        repo.create_roll(new_roll).await.unwrap();

        repo.delete_game(&game.id).await.unwrap();

        let result = repo.get_game_by_id(&game.id).await;
        assert!(result.is_err());

        let rolls = repo.get_rolls_by_game(&game.id).await.unwrap();
        assert_eq!(rolls.len(), 0);
    }

    #[tokio::test]
    async fn test_list_games() {
        let pool = create_test_pool().await;
        let repo = Repository::new(pool);

        repo.create_game().await.unwrap();
        repo.create_game().await.unwrap();

        let games = repo.list_games(false, None, None).await.unwrap();
        assert_eq!(games.len(), 2);
    }

    #[tokio::test]
    async fn test_get_game_stats() {
        let pool = create_test_pool().await;
        let repo = Repository::new(pool);

        // Create and complete some games
        for score in [100, 150, 200] {
            let game = repo.create_game().await.unwrap();
            let update = UpdateGameCompletion {
                completed_at: Utc::now(),
                final_score: score,
                is_complete: true,
            };
            repo.update_game_completion(&game.id, update).await.unwrap();
        }

        let stats = repo.get_game_stats(None, None).await.unwrap();
        assert_eq!(stats.total_games, 3);
        assert_eq!(stats.high_score, 200);
        assert_eq!(stats.low_score, 100);
    }
}
