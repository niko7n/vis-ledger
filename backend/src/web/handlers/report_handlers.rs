use crate::{
    domain::error::ApiError, parser::parser::deserialize_url_date,
    services::report_service::build_metrics_report, web::routes::AppState,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    response::IntoResponse,
};
use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ReportMetricsQuery {
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub to: Option<NaiveDate>,
    pub baseline_k: Option<u8>,
}

#[derive(Deserialize)]
pub struct ReportRequestLegacy {
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub to: Option<NaiveDate>,
    pub think: bool,
    pub available_vis: Vec<String>,
}

#[deprecated(note = "LLM-only report, replaced by get_report_metrics")]
pub async fn get_report(
    Path(db_name): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<ReportRequestLegacy>,
) -> Result<impl IntoResponse, ApiError> {
    // let pool = state
    //     .db_registry
    //     .get_or_create(&db_name)
    //     .await
    //     .map_err(log_db_err)?;

    // let report = build_ai_report(
    //     &payload.from,
    //     &payload.to,
    //     payload.think,
    //     payload.available_vis,
    //     &pool,
    // )
    // .await
    // .map_err(|e| {
    //     tracing::error!("Report generation failed: {}", e);
    //     ApiError::InternalError
    // })?;

    // Ok(Json(report))
    Ok(ApiError::NotFound)
}

pub async fn get_report_metrics(
    Path(db_name): Path<String>,
    State(state): State<AppState>,
    Query(q): Query<ReportMetricsQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let (Some(from), Some(to)) = (q.from, q.to) else {
        return Err(ApiError::InvalidInput(
            "`from` and `to` are required".into(),
        ));
    };
    if from > to {
        return Err(ApiError::InvalidInput("`from` must be before `to`".into()));
    }
    let k = q.baseline_k.unwrap_or(3).clamp(1, 6);

    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    let report = build_metrics_report(from, to, k, &pool)
        .await
        .map_err(|e| {
            tracing::error!("Metrics report failed: {e}");
            ApiError::InternalError
        })?;

    Ok(Json(report))
}

// === Helpers ===

fn log_db_err(e: impl std::fmt::Display) -> ApiError {
    tracing::error!("Database pool error: {e}");
    ApiError::InternalError
}
