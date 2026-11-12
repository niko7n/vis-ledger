use crate::infra::lancedb::LanceRegistry;
use crate::infra::sqlite::DbRegistry;
use crate::web::handlers;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::Request,
    routing::{get, post, put},
};
use tower_http::trace::TraceLayer;
use tracing::Span;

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
            "/{name}/tags",
            get(handlers::transactions_handlers::get_tags),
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
            get(handlers::transactions_handlers::find_similar_category_and_tags_handler),
        )
        .route(
            //TODO: Remove this route
            "/{name}/generate-report",
            post(handlers::report_handlers::get_report),
        )
        .route(
            "/{name}/report",
            get(handlers::report_handlers::get_report_metrics),
        )
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024)); // Secure Standard: Limit file size to 5MB

    let trace_layer = TraceLayer::new_for_http().on_request(|req: &Request<_>, _span: &Span| {
        tracing::info!(method = %req.method(), path = %req.uri(), "request");
    });

    Router::new()
        .nest("/api/", routes)
        .layer(trace_layer)
        .with_state(state)
}
