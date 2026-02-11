//! API route definitions

use super::handlers;
use actix_web::web;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(
                web::scope("/games")
                    .route("", web::post().to(handlers::create_game))
                    .route("", web::get().to(handlers::list_games))
                    .route("/{id}", web::get().to(handlers::get_game))
                    .route("/{id}", web::delete().to(handlers::delete_game))
                    .route("/{id}/roll", web::post().to(handlers::record_roll)),
            )
            .service(
                web::scope("/analytics")
                    .route("", web::get().to(handlers::get_analytics))
                    .route("/frames", web::get().to(handlers::get_frame_stats)),
            ),
    )
    .route("/health", web::get().to(handlers::health));
}
