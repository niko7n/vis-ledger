use crate::{
    domain::transaction::ReportTransaction,
    infra::{ollama::generate_financial_report, sqlite::fetch_report_transactions_by_date_range},
};
use chrono::NaiveDate;
use sqlx::SqlitePool;
use tracing::{error, instrument};

#[instrument(skip(pool), err)]
pub async fn build_ai_report(
    from: &Option<NaiveDate>,
    to: &Option<NaiveDate>,
    think: bool,
    available_vis: Vec<String>,
    pool: &SqlitePool,
) -> Result<crate::domain::ollama::FinancialReport, Box<dyn std::error::Error>> {
    let transactions = fetch_report_transactions_by_date_range(from, to, pool)
        .await
        .map_err(|e| {
            error!("DB Fetch Error: {}", e);
            e
        })?;

    let transactions_csv = ReportTransaction::into_csv_string(&transactions).map_err(|e| {
        error!("CSV serialization error: {}", e);
        e
    })?;

    let report = generate_financial_report(&transactions_csv, &available_vis, think)
        .await
        .map_err(|e| {
            error!("Ollama API error: {}", e);
            e
        })?;

    Ok(report)
}
