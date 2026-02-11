//! API handlers for game and analytics endpoints

use super::models::{ErrorResponse, RollRequest};
use crate::error::ApiError;
use crate::repository::Repository;
use crate::services::{AnalyticsService, GameService};
use actix_web::{web, HttpResponse, Responder};

/// Handler: POST /api/games - Create a new game
pub async fn create_game(
    repo: web::Data<Repository>,
) -> Result<impl Responder, ApiError> {
    let game_service = GameService::new(repo.get_ref().clone());

    let game = game_service.create_game().await?;
    Ok(HttpResponse::Created().json(game))
}

/// Handler: GET /api/games/:id - Get a game by ID
pub async fn get_game(
    id: web::Path<String>,
    repo: web::Data<Repository>,
) -> Result<impl Responder, ApiError> {
    let game_service = GameService::new(repo.get_ref().clone());

    let game = game_service.get_game(&id).await?;
    Ok(HttpResponse::Ok().json(game))
}

/// Handler: POST /api/games/:id/roll - Record a roll
pub async fn record_roll(
    id: web::Path<String>,
    roll_request: web::Json<RollRequest>,
    repo: web::Data<Repository>,
) -> Result<impl Responder, ApiError> {
    let game_service = GameService::new(repo.get_ref().clone());

    let game = game_service.record_roll(&id, roll_request.pins).await?;
    Ok(HttpResponse::Ok().json(game))
}

/// Handler: GET /api/games - List all games with pagination
pub async fn list_games(
    query: web::Query<super::models::ListGamesQuery>,
    repo: web::Data<Repository>,
) -> Result<impl Responder, ApiError> {
    let game_service = GameService::new(repo.get_ref().clone());
    let complete_only = query.complete.unwrap_or(false);
    let limit = query.limit.map(|l| l as i64);
    let offset = query.offset.map(|o| o as i64);

    let games = game_service.list_games(complete_only, limit, offset).await?;
    Ok(HttpResponse::Ok().json(games))
}

/// Handler: GET /api/analytics - Get analytics with optional date filtering
pub async fn get_analytics(
    query: web::Query<super::models::AnalyticsQuery>,
    repo: web::Data<Repository>,
) -> impl Responder {
    let analytics_service = AnalyticsService::new(repo.get_ref().clone());

    // Parse date parameters
    let from_date = query.from.as_ref().and_then(|d| {
        chrono::DateTime::parse_from_rfc3339(d)
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .ok()
    });
    let to_date = query.to.as_ref().and_then(|d| {
        chrono::DateTime::parse_from_rfc3339(d)
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .ok()
    });

    match analytics_service.get_analytics(from_date, to_date).await {
        Ok(analytics) => HttpResponse::Ok().json(analytics),
        Err(e) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: e.to_string(),
            code: "INTERNAL_ERROR".to_string(),
        }),
    }
}

/// Handler: GET /api/analytics/frames - Get frame statistics
pub async fn get_frame_stats(repo: web::Data<Repository>) -> impl Responder {
    let analytics_service = AnalyticsService::new(repo.get_ref().clone());

    match analytics_service.get_frame_stats().await {
        Ok(stats) => HttpResponse::Ok().json(stats),
        Err(e) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: e.to_string(),
            code: "INTERNAL_ERROR".to_string(),
        }),
    }
}

/// Handler: DELETE /api/games/:id - Delete a game
pub async fn delete_game(
    id: web::Path<String>,
    repo: web::Data<Repository>,
) -> Result<impl Responder, ApiError> {
    repo.delete_game(&id).await.map_err(|e| {
        if matches!(e, sqlx::Error::RowNotFound) {
            ApiError::GameNotFound(id.into_inner())
        } else {
            ApiError::DatabaseError(e.to_string())
        }
    })?;
    Ok(HttpResponse::NoContent().finish())
}

/// Handler: GET /health - Health check
pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "bowling-game-backend"
    }))
}
