use chrono::NaiveDate;
use serde::Serialize;
use sqlx::{FromRow, types::Json};

use super::transaction::TxnCategory;

/// Minimal transaction row for metric calculation.
#[derive(Debug, Clone, FromRow)]
pub struct MetricTxn {
    pub booking_date: NaiveDate,
    pub amount: i64,
    pub category: Option<TxnCategory>,
    pub tags: Json<Vec<String>>,
}

// ==== Building Blocks ====

/// Inclusive date range [start, end]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DateWindow {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl DateWindow {
    pub fn len_days(&self) -> i64 {
        (self.end - self.start).num_days() + 1
    }
}

/// Direction of money flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Flow {
    Income,
    Outflow,
}

/// A value for one period: total and normalised per-day rate.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct PeriodValue {
    pub total_cents: i64,
    pub per_day_cents: f64,
}

/// Difference between the current value and a reference value.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Delta {
    pub abs_cents: i64,
    pub pct: Option<f64>,
}

/// Current vs. previous vs. baseline for a single metric.
#[derive(Debug, Clone, Serialize)]
pub struct Comparison {
    pub current: PeriodValue,
    pub previous: PeriodValue,
    pub baseline: Option<PeriodValue>,
    pub vs_previous: Delta,
    pub vs_baseline: Option<Delta>,
}

// ==== Sections ====

#[derive(Debug, Clone, Serialize)]
pub struct ReportMeta {
    pub current: DateWindow,
    pub previous: DateWindow,
    pub baseline_windows: Vec<DateWindow>,
    pub length_days: i64,
    pub currency: &'static str,
    pub k_requested: u8,
    pub k_used: u8,
    pub baseline_includes_previous: bool,
    /// true if `current.end` lies in the future
    pub incomplete: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CategoryMetrics {
    pub category: Option<TxnCategory>,
    pub flow: Flow,
    // Absolute -> Outflow positive
    pub amount: Comparison,
}

/// Plain per-tag sum.
#[derive(Debug, Clone, Serialize)]
pub struct TagMetrics {
    pub tag: String,
    pub amount: Comparison,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct MedianValues {
    pub current: Option<i64>,
    pub previous: Option<i64>,
    pub baseline: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Overall {
    pub income: Comparison,
    pub outflow: Comparison,
    pub net: Comparison,
    pub median_txn_cents: MedianValues,
}

/// Inputs for the X-month projection, taken from the k baseline windows.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct ForecastInputs {
    pub windows_used: u8,
    pub net_per_day_mean: f64,
    pub net_per_day_median: f64,
    pub net_per_day_min: f64,
    pub net_per_day_max: f64,
}

// ==== Main Struct ====

#[derive(Debug, Clone, Serialize)]
pub struct MetricsReport {
    pub meta: ReportMeta,
    pub overall: Overall,
    pub categories: Vec<CategoryMetrics>,
    pub tags: Vec<TagMetrics>,
    /// All tags used in the current period, most frequent first
    pub tags_in_period: Vec<String>,
    pub forecast: Option<ForecastInputs>,
}
