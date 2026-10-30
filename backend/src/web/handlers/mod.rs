pub mod transactions_handlers;
pub mod report_handlers;
pub mod database_handlers;

use axum::{
    Json,
    response::IntoResponse,
};
use serde_json::json;

pub async fn health_check() -> impl IntoResponse {
    Json(json!({ "status": "ok", "message": "Server is running" }))
}
