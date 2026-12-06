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
    })
}
