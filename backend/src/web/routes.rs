use axum::{Router, routing::get};
use crate::web::handlers;

pub fn create_app() -> Router {
    Router::new()
        .route("/health", get(handlers::health_check))
}
