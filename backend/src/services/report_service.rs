use crate::{
    domain::report::{DateWindow, MetricsReport, ReportMeta},
    infra::sqlite::{fetch_earliest_booking_date, fetch_metric_transactions},
    services::gen_metrics::{self},
};

use chrono::{Local, NaiveDate};
use sqlx::SqlitePool;
use tracing::instrument;

// TODO: Make dynamic for other currencies
const CURRENCY: &str = "EUR";
const BASELINE_INCLUDES_PREVIOUS: bool = true;

#[instrument(skip(pool), err)]
pub async fn build_metrics_report(
    from: NaiveDate,
    to: NaiveDate,
    k: u8,
    pool: &SqlitePool,
) -> Result<MetricsReport, sqlx::Error> {
    let current = DateWindow {
        start: from,
        end: to,
    };
    let today = Local::now().date_naive();

    // Window layout
    let prev_windows = gen_metrics::previous_windows(current, k.max(1));
    let previous = prev_windows[0];

    // History availability check
    let earliest = fetch_earliest_booking_date(pool).await?;
    let k_used = gen_metrics::full_windows_available(earliest, &prev_windows).min(k);
    let baseline_windows = prev_windows[..k_used as usize].to_vec();

    // One fetch over the whole range, sorted ASC
    let fetch_from = prev_windows.last().map_or(from, |w| w.start);
    let txns = fetch_metric_transactions(fetch_from, to, pool).await?;

    // Aggregate
    let cur_effective = DateWindow {
        start: from,
        end: to.min(today).max(from),
    };
    let cur = gen_metrics::aggregate_window(cur_effective, &txns);
    let prev = gen_metrics::aggregate_window(previous, &txns);
    let base: Vec<_> = baseline_windows
        .iter()
        .map(|w| gen_metrics::aggregate_window(*w, &txns))
        .collect();

    Ok(MetricsReport {
        meta: ReportMeta {
            current,
            previous,
            baseline_windows,
            length_days: current.len_days(),
            currency: CURRENCY,
            k_requested: k,
            k_used,
            baseline_includes_previous: BASELINE_INCLUDES_PREVIOUS,
            incomplete: to > today,
            cut_off_day: (to > today).then_some(cur_effective.end),
        },
        overall: gen_metrics::build_overall(&cur, &prev, &base),
        categories: gen_metrics::build_categories(&cur, &prev, &base),
        tags: gen_metrics::build_tags(&cur, &prev, &base),
        tags_in_period: gen_metrics::build_tag_list(&cur),
    })
}

// #[instrument(skip(pool), err)]
// pub async fn build_ai_report(
//     from: &Option<NaiveDate>,
//     to: &Option<NaiveDate>,
//     think: bool,
//     available_vis: Vec<String>,
//     pool: &SqlitePool,
// ) -> Result<crate::domain::ollama::FinancialReport, Box<dyn std::error::Error>> {
//     let transactions_euro = fetch_report_transactions_by_date_range(from, to, pool)
//         .await
//         .map_err(|e| {
//             error!("DB Fetch Error: {}", e);
//             e
//         })?;
//
//     let transactions_csv = ReportTransaction::into_csv_string(&transactions_euro).map_err(|e| {
//         error!("CSV serialization error: {}", e);
//         e
//     })?;
//
//     let json_agg_stats = serde_json::to_string(&build_aggregated_stats(transactions_euro)?)
//         .map_err(|e| {
//             error!("Stats building error: {}", e);
//             e
//         })?;
//
//     let report =
//         generate_financial_report(&transactions_csv, &json_agg_stats, &available_vis, think)
//             .await
//             .map_err(|e| {
//                 error!("Ollama API error: {}", e);
//                 e
//             })?;
//
//     Ok(report)
// }
//
// #[deprecated(note = "Will be part of the refactor removal")]
// fn build_aggregated_stats(
//     transactions: Vec<ReportTransaction>,
// ) -> Result<ReportAggregates, Box<dyn std::error::Error>> {
//     let mut total_spend: f64 = 0.0;
//     let mut total_income: f64 = 0.0;
//     let mut agg_cat_expense = BTreeMap::new();
//     let mut agg_cat_income = BTreeMap::new();
//
//     for txn in transactions {
//         let cat_str = txn
//             .category
//             .map(|c| format!("{:?}", c))
//             .unwrap_or_else(|| "Uncategorized".to_string());
//
//         if txn.amount > 0.0 {
//             total_income += txn.amount;
//             *agg_cat_income.entry(cat_str).or_insert(0.0) += txn.amount;
//         } else {
//             let abs_amount = txn.amount.abs();
//             total_spend += abs_amount;
//             *agg_cat_expense.entry(cat_str).or_insert(0.0) += abs_amount;
//         }
//     }
//
//     let format_euro = |val: f64| format!("{:.2} €", val);
//
//     let report_aggregates = ReportAggregates {
//         total_spend_euros: format_euro(total_spend),
//         total_income_euros: format_euro(total_income),
//         spend_by_category_euros: agg_cat_expense
//             .into_iter()
//             .map(|(k, v)| (k, format_euro(v)))
//             .collect(),
//         income_by_category_euros: agg_cat_income
//             .into_iter()
//             .map(|(k, v)| (k, format_euro(v)))
//             .collect(),
//     };
//
//     Ok(report_aggregates)
// }
