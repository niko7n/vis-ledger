use axum::{Router, routing::{get, post}};
use crate::web::handlers;
use crate::infra::sqlite::DbRegistry;

pub fn create_app(registry: DbRegistry) -> Router {
    Router::new()
        .route("/health", get(handlers::health_check))
        // Example: /db/user123/transactions
        //.route("/db/:name/transactions", post(handlers::add_transaction))
        // Example: /db/user123/download
        .route("/db/{name}/download", get(handlers::download_db))
        .with_state(registry)
}
