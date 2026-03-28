use crate::infra::sqlite::DbRegistry;
use crate::web::handlers;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use tower_http::trace::TraceLayer;

pub fn create_app(registry: DbRegistry) -> Router {
    let v1_routes = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/db/{name}/download", get(handlers::download_db))
        .route("/db/{name}/insert/csv", post(handlers::upload_csv))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024)); // Secure Standard: Limit file size to 5MB

    Router::new()
        .nest("/api/v1", v1_routes)
        .layer(TraceLayer::new_for_http())
        .with_state(registry)
}
