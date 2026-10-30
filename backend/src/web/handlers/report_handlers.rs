use crate::{
    domain::error::ApiError, parser::parser::deserialize_url_date,
    services::report_service::build_ai_report, web::routes::AppState,
};
use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};
use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ReportRequest {
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub to: Option<NaiveDate>,
    pub think: bool,
    pub available_vis: Vec<String>,
}

pub async fn get_report(
    Path(db_name): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<ReportRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    let report = build_ai_report(
        &payload.from,
        &payload.to,
        payload.think,
        payload.available_vis,
        &pool,
    )
    .await
    .map_err(|e| {
        tracing::error!("Report generation failed: {}", e);
        ApiError::InternalError
    })?;

    Ok(Json(report))
}

// === Helpers ===

fn log_db_err(e: impl std::fmt::Display) -> ApiError {
    tracing::error!("Database pool error: {e}");
    ApiError::InternalError
}
