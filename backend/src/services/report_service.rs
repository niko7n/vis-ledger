use std::collections::BTreeMap;

use crate::{
    domain::transaction::{ReportAggregates, ReportTransaction},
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
    let transactions_euro = fetch_report_transactions_by_date_range(from, to, pool)
        .await
        .map_err(|e| {
            error!("DB Fetch Error: {}", e);
            e
        })?;

    let transactions_csv = ReportTransaction::into_csv_string(&transactions_euro).map_err(|e| {
        error!("CSV serialization error: {}", e);
        e
    })?;

    let json_agg_stats = serde_json::to_string(&build_aggregated_stats(transactions_euro)?)
        .map_err(|e| {
            error!("Stats building error: {}", e);
            e
        })?;

    let report =
        generate_financial_report(&transactions_csv, &json_agg_stats, &available_vis, think)
            .await
            .map_err(|e| {
                error!("Ollama API error: {}", e);
                e
            })?;

    Ok(report)
}

fn build_aggregated_stats(
    transactions: Vec<ReportTransaction>,
) -> Result<ReportAggregates, Box<dyn std::error::Error>> {
    let mut total_spend: f64 = 0.0;
    let mut total_income: f64 = 0.0;
    let mut agg_cat_expense = BTreeMap::new();
    let mut agg_cat_income = BTreeMap::new();

    for txn in transactions {
        let cat_str = txn
            .category
            .map(|c| format!("{:?}", c))
            .unwrap_or_else(|| "Uncategorized".to_string());

        if txn.amount > 0.0 {
            total_income += txn.amount;
            *agg_cat_income.entry(cat_str).or_insert(0.0) += txn.amount;
        } else {
            let abs_amount = txn.amount.abs();
            total_spend += abs_amount;
            *agg_cat_expense.entry(cat_str).or_insert(0.0) += abs_amount;
        }
    }

    let format_euro = |val: f64| format!("{:.2} €", val);

    let report_aggregates = ReportAggregates {
        total_spend_euros: format_euro(total_spend),
        total_income_euros: format_euro(total_income),
        spend_by_category_euros: agg_cat_expense
            .into_iter()
            .map(|(k, v)| (k, format_euro(v)))
            .collect(),
        income_by_category_euros: agg_cat_income
            .into_iter()
            .map(|(k, v)| (k, format_euro(v)))
            .collect(),
    };

    Ok(report_aggregates)
}
