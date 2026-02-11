use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use repository::Repository;
use sqlx::SqlitePool;

mod api;
mod error;
mod repository;
mod services;

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Get database URL from environment or use default
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite::memory:".to_string());

    // Create database connection pool
    let pool = SqlitePool::connect(&database_url).await?;

    // Run migrations
    sqlx::query(include_str!("../migrations/schema.sql"))
        .execute(&pool)
        .await?;

    // Create repository
    let repo = Repository::new(pool);

    // Get server configuration
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .unwrap_or(8080);

    println!("Server starting at http://{}:{}", host, port);

    // Start HTTP server
    HttpServer::new(move || {
        let cors = Cors::permissive();

        App::new()
            .app_data(web::Data::new(repo.clone()))
            .wrap(cors)
            .configure(api::configure_routes)
    })
    .bind((host.as_str(), port))?
    .run()
    .await?;

    Ok(())
}
