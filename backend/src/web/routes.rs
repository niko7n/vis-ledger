use crate::infra::lancedb::LanceRegistry;
use crate::infra::sqlite::DbRegistry;
use crate::web::handlers;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post, put},
};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub db_registry: DbRegistry,
    pub lance_registry: LanceRegistry,
}

pub fn create_app(state: AppState) -> Router {
    let routes = Router::new()
        .route("/health", get(handlers::health_check))
        .route(
            "/{name}/db/download",
            get(handlers::database_handlers::download_db),
        )
        .route(
            "/{name}/transactions",
            get(handlers::transactions_handlers::get_transactions),
        )
        .route(
            "/{name}/transactions/untagged",
            get(handlers::transactions_handlers::get_untagged_transactions),
        )
        .route(
            "/{name}/transactions/upload",
            post(handlers::transactions_handlers::upload_csv),
        )
        .route(
            "/{name}/transactions/{tx_id}/tags",
            put(handlers::transactions_handlers::update_transaction_tags_handler),
        )
        .route(
            "/{name}/transactions/{tx_id}/category",
            put(handlers::transactions_handlers::update_transaction_category_handler),
        )
        .route(
            "/{name}/transactions/{tx_id}/similar-tags",
            get(handlers::transactions_handlers::find_similar_tags_handler),
        )
        .route(
            "/{name}/generate-report",
            post(handlers::report_handlers::get_report),
        )
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024)); // Secure Standard: Limit file size to 5MB

    Router::new()
        .nest("/api/", routes)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
