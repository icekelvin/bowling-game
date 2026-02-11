// Library exports for testing and binaries
pub mod api;
pub mod error;
pub mod repository;
pub mod services;
pub use services::scoring::calculate_score;
