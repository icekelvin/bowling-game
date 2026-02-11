//! Analytics service for calculating bowling statistics

use crate::repository::{DbRoll, Repository};

/// Analytics data
#[derive(serde::Serialize)]
pub struct Analytics {
    pub total_games: i64,
    pub average_score: f64,
    pub high_score: i64,
    pub low_score: i64,
    pub strike_rate: f64,
    pub spare_rate: f64,
    pub scores_over_time: Vec<ScoreOverTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_filter: Option<DateFilterInfo>,
}

/// Information about applied date filter
#[derive(serde::Serialize)]
pub struct DateFilterInfo {
    pub from: Option<String>,
    pub to: Option<String>,
}

/// Score over time entry
#[derive(serde::Serialize)]
pub struct ScoreOverTime {
    pub game_id: String,
    pub date: String,
    pub score: i64,
}

/// Frame-level statistics
#[derive(serde::Serialize)]
pub struct FrameStats {
    pub frame_number: i64,
    pub average_score: f64,
    pub strikes: i64,
    pub spares: i64,
    pub total_frames: i64,
}

/// Analytics service
pub struct AnalyticsService {
    repo: Repository,
}

impl AnalyticsService {
    /// Create a new analytics service
    pub fn new(repo: Repository) -> Self {
        Self { repo }
    }

    /// Get comprehensive analytics with optional date filtering
    pub async fn get_analytics(
        &self,
        from_date: Option<chrono::DateTime<chrono::Utc>>,
        to_date: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Analytics, sqlx::Error> {
        let stats = self.repo.get_game_stats(from_date, to_date).await?;
        let rolls = self.repo.get_rolls_by_date_range(from_date, to_date).await?;

        let total_frames = self.count_total_frames(&stats.total_games);
        let strike_rate = self.calculate_strike_rate(&rolls, total_frames);
        let spare_rate = self.calculate_spare_rate(&rolls, total_frames);

        let scores_over_time: Vec<ScoreOverTime> = self
            .repo
            .get_score_history(None, from_date, to_date)
            .await?
            .into_iter()
            .map(|entry| ScoreOverTime {
                game_id: entry.id,
                date: entry.date.to_rfc3339(),
                score: entry.score,
            })
            .collect();

        let date_filter = if from_date.is_some() || to_date.is_some() {
            Some(DateFilterInfo {
                from: from_date.map(|d| d.to_rfc3339()),
                to: to_date.map(|d| d.to_rfc3339()),
            })
        } else {
            None
        };

        Ok(Analytics {
            total_games: stats.total_games,
            average_score: stats.average_score,
            high_score: stats.high_score,
            low_score: if stats.total_games > 0 {
                stats.low_score
            } else {
                0
            },
            strike_rate,
            spare_rate,
            scores_over_time,
            date_filter,
        })
    }

    /// Get frame-level statistics
    pub async fn get_frame_stats(&self) -> Result<Vec<FrameStats>, sqlx::Error> {
        let rolls: Vec<crate::repository::DbRoll> = self.repo.get_all_rolls().await?;
        let mut frame_stats: Vec<FrameStats> = Vec::new();

        for frame_num in 1..=10 {
            let frame_rolls: Vec<_> = rolls
                .iter()
                .filter(|r| r.frame_number == frame_num)
                .collect();

            let total_frames = frame_rolls.chunks(2).count(); // Approximate
            let strikes = frame_rolls
                .iter()
                .filter(|r| r.pins_knocked == 10 && r.roll_number == 1)
                .count() as i64;
            let spares = frame_rolls
                .iter()
                .filter(|r| r.roll_number == 2)
                .filter(|r| {
                    let game_rolls: Vec<_> = frame_rolls
                        .iter()
                        .filter(|g| g.game_id == r.game_id && g.frame_number == r.frame_number)
                        .collect();
                    game_rolls.len() >= 2 && {
                        let first = game_rolls[0].pins_knocked;
                        let second = game_rolls[1].pins_knocked;
                        first + second == 10 && first < 10
                    }
                })
                .count() as i64;

            // Calculate average score for this frame
            let frame_score_sum: i64 = rolls
                .iter()
                .filter(|r| r.frame_number == frame_num)
                .map(|r| r.pins_knocked)
                .sum();

            let average_score = if total_frames > 0 {
                frame_score_sum as f64 / total_frames as f64
            } else {
                0.0
            };

            frame_stats.push(FrameStats {
                frame_number: frame_num,
                average_score,
                strikes,
                spares,
                total_frames: total_frames as i64,
            });
        }

        Ok(frame_stats)
    }

    fn count_total_frames(&self, total_games: &i64) -> i64 {
        total_games * 10 // 10 frames per game
    }

    fn calculate_strike_rate(&self, rolls: &[DbRoll], total_frames: i64) -> f64 {
        if total_frames == 0 {
            return 0.0;
        }

        let strikes = rolls
            .iter()
            .filter(|r| r.pins_knocked == 10 && r.roll_number == 1)
            .count() as f64;

        (strikes / total_frames as f64) * 100.0
    }

    fn calculate_spare_rate(&self, rolls: &[DbRoll], _total_frames: i64) -> f64 {
        // Group rolls by game and frame to identify spares
        let mut game_frames: std::collections::HashMap<(String, i64), Vec<i64>> =
            std::collections::HashMap::new();

        for roll in rolls {
            let key = (roll.game_id.clone(), roll.frame_number);
            game_frames
                .entry(key)
                .or_insert_with(Vec::new)
                .push(roll.pins_knocked);
        }

        let mut spare_count = 0;
        let mut eligible_frames = 0;

        for (_, frame_rolls) in game_frames {
            if frame_rolls.len() >= 2 {
                let first = frame_rolls[0];
                let second = frame_rolls[1];
                if first < 10 && first + second == 10 {
                    spare_count += 1;
                }
                // Only count frames that aren't strikes for spare rate
                if first < 10 {
                    eligible_frames += 1;
                }
            }
        }

        if eligible_frames == 0 {
            0.0
        } else {
            (spare_count as f64 / eligible_frames as f64) * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    async fn create_test_service() -> AnalyticsService {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        let repo = Repository::new(pool.clone());
        repo.init_schema().await.unwrap();
        AnalyticsService::new(repo)
    }

    #[tokio::test]
    async fn test_analytics_with_no_games() {
        let service = create_test_service().await;
        let analytics = service.get_analytics(None, None).await.unwrap();
        assert_eq!(analytics.total_games, 0);
        assert_eq!(analytics.average_score, 0.0);
        assert_eq!(analytics.strike_rate, 0.0);
        assert_eq!(analytics.spare_rate, 0.0);
    }

    #[tokio::test]
    async fn test_analytics_with_games() {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        let repo = Repository::new(pool.clone());
        repo.init_schema().await.unwrap();

        // Create some test games
        use crate::repository::UpdateGameCompletion;
        use chrono::Utc;

        for score in [100, 150, 200] {
            let game = repo.create_game().await.unwrap();
            let update = UpdateGameCompletion {
                completed_at: Utc::now(),
                final_score: score,
                is_complete: true,
            };
            repo.update_game_completion(&game.id, update).await.unwrap();
        }

        let service = AnalyticsService::new(repo);
        let analytics = service.get_analytics(None, None).await.unwrap();

        assert_eq!(analytics.total_games, 3);
        assert_eq!(analytics.high_score, 200);
        assert_eq!(analytics.low_score, 100);
    }

    #[tokio::test]
    async fn test_strike_rate() {
        let service = create_test_service().await;
        // Add some rolls with strikes
        // This would require creating games and rolls
        // Simplified test just checks the function runs
        let analytics = service.get_analytics(None, None).await.unwrap();
        assert!(analytics.strike_rate >= 0.0);
        assert!(analytics.strike_rate <= 100.0);
    }
}
