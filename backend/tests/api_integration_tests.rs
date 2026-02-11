//! API Integration Tests
//!
//! Run with: cargo test

use actix_web::{test, App};
use bowling_game_backend::api::configure_routes;
use bowling_game_backend::repository::Repository;
use sqlx::SqlitePool;

async fn setup_test_repo() -> Repository {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    let repo = Repository::new(pool);
    repo.init_schema().await.unwrap();
    repo
}

#[actix_web::test]
async fn test_health_endpoint() {
    let app = test::init_service(App::new().configure(configure_routes)).await;

    let req = test::TestRequest::get().uri("/health").to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_create_game_endpoint() {
    let repo = setup_test_repo().await;

    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(repo))
            .configure(configure_routes),
    )
    .await;

    let req = test::TestRequest::post().uri("/api/games").to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
    assert_eq!(resp.status(), 201);
}

#[actix_web::test]
async fn test_get_game_endpoint() {
    let repo = setup_test_repo().await;

    // First create a game
    let game = repo.create_game().await.unwrap();

    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(repo))
            .configure(configure_routes),
    )
    .await;

    let req = test::TestRequest::get()
        .uri(&format!("/api/games/{}", game.id))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_record_roll_endpoint() {
    let repo = setup_test_repo().await;

    // First create a game
    let game = repo.create_game().await.unwrap();

    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(repo))
            .configure(configure_routes),
    )
    .await;

    let req = test::TestRequest::post()
        .uri(&format!("/api/games/{}/roll", game.id))
        .set_json(serde_json::json!({"pins": 5}))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_analytics_endpoint() {
    let repo = setup_test_repo().await;

    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(repo))
            .configure(configure_routes),
    )
    .await;

    let req = test::TestRequest::get().uri("/api/analytics").to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_list_games_endpoint() {
    let repo = setup_test_repo().await;

    // Create a few games
    repo.create_game().await.unwrap();
    repo.create_game().await.unwrap();

    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(repo))
            .configure(configure_routes),
    )
    .await;

    let req = test::TestRequest::get().uri("/api/games").to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_delete_game_endpoint() {
    let repo = setup_test_repo().await;

    // First create a game
    let game = repo.create_game().await.unwrap();

    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(repo))
            .configure(configure_routes),
    )
    .await;

    let req = test::TestRequest::delete()
        .uri(&format!("/api/games/{}", game.id))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 204);
}
