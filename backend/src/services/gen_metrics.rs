use crate::domain::{
    report::{
        CategoryMetrics, Comparison, DateWindow, Delta, Flow, ForecastInputs, MedianValues,
        MetricTxn, Overall, PeriodValue, TagMetrics,
    },
    transaction::TxnCategory,
};
use chrono::{Datelike, Days, Months, NaiveDate};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

// ==== Rolling Windows ====

/// Returns the count windows directly beofore the currrent.
/// - Whole calendar months, when a month is given.
/// - Otherwise step back by the same number of days.
pub fn previous_windows(current: DateWindow, count: u8) -> Vec<DateWindow> {
    let steps = 1..=u32::from(count);
    match month_span(current) {
        Some(months) => steps
            .map_while(|i| shift_months(current, months * i))
            .collect(),
        None => {
            let len = current.len_days() as u64;
            steps
                .map_while(|i| shift_days(current, len * u64::from(i)))
                .collect()
        }
    }
}

/// Number of months if `w` starts on the 1st and ends on the last day of a month.
fn month_span(w: DateWindow) -> Option<u32> {
    let ends_on_month_end = w.end.succ_opt()?.day() == 1;
    if w.start.day() != 1 || !ends_on_month_end {
        return None;
    }
    let months =
        (w.end.year() - w.start.year()) * 12 + w.end.month() as i32 - w.start.month() as i32 + 1;
    u32::try_from(months).ok()
}

fn shift_months(w: DateWindow, months: u32) -> Option<DateWindow> {
    let m = Months::new(months);
    Some(DateWindow {
        start: w.start.checked_sub_months(m)?,
        end: w.end.succ_opt()?.checked_sub_months(m)?.pred_opt()?,
    })
}

fn shift_days(w: DateWindow, days: u64) -> Option<DateWindow> {
    let d = Days::new(days);
    Some(DateWindow {
        start: w.start.checked_sub_days(d)?,
        end: w.end.checked_sub_days(d)?,
    })
}

/// How many windows (in order) are fully covered by data.
pub fn full_windows_available(earliest: Option<NaiveDate>, windows: &[DateWindow]) -> u8 {
    let Some(earliest) = earliest else { return 0 };
    windows.iter().take_while(|w| w.start >= earliest).count() as u8
}

// ==== Aggregation ====

#[derive(Debug, Default)]
pub struct WindowAgg {
    pub days: i64,
    pub income: i64,
    pub outflow: i64,
    /// income categories: signed sum; outflow categories: negated sum (positive)
    pub by_category: HashMap<(Option<TxnCategory>, Flow), i64>,
    pub by_tag: HashMap<String, i64>,
    pub tag_counts: HashMap<String, u32>,
    /// abs amount per txn, for the median
    pub sizes: Vec<i64>,
}

/// Picks the window's slice via binary search and aggregates it in one pass.
pub fn aggregate_window(window: DateWindow, txns: &[MetricTxn]) -> WindowAgg {
    let lo = txns.partition_point(|t| t.booking_date < window.start);
    let hi = txns
        .partition_point(|t| t.booking_date <= window.end)
        .max(lo);

    let mut agg = WindowAgg {
        days: window.len_days(),
        ..Default::default()
    };

    for t in &txns[lo..hi] {
        let amount = t.amount;
        if amount >= 0 {
            agg.income += amount;
        } else {
            agg.outflow -= amount;
        }
        agg.sizes.push(amount.abs());

        let flow = match t.category {
            Some(c) if c.is_income() => Flow::Income,
            Some(_) => Flow::Outflow,
            None if amount >= 0 => Flow::Income,
            None => Flow::Outflow,
        };

        // refunds in an outflow category reduce its total
        let value = if flow == Flow::Income {
            amount
        } else {
            -amount
        };
        *agg.by_category.entry((t.category, flow)).or_default() += value;

        for tag in t.tags.iter() {
            *agg.by_tag.entry(tag.clone()).or_default() += amount;
            *agg.tag_counts.entry(tag.clone()).or_default() += 1;
        }
    }
    agg
}

// ==== Sections ====
pub fn build_overall(cur: &WindowAgg, prev: &WindowAgg, base: &[WindowAgg]) -> Overall {
    Overall {
        income: compare(cur, prev, base, |w| w.income),
        outflow: compare(cur, prev, base, |w| w.outflow),
        net: compare(cur, prev, base, |w| w.income - w.outflow),
        median_txn_cents: MedianValues {
            current: median(cur.sizes.clone()),
            previous: median(prev.sizes.clone()),
            baseline: median(base.iter().flat_map(|w| w.sizes.iter().copied()).collect()),
        },
    }
}

/// All categories seen in any window, largest current amount first.
pub fn build_categories(
    cur: &WindowAgg,
    prev: &WindowAgg,
    base: &[WindowAgg],
) -> Vec<CategoryMetrics> {
    // Collecting all category names
    let keys: HashSet<(Option<TxnCategory>, Flow)> = all_windows(cur, prev, base)
        .flat_map(|w| w.by_category.keys().copied())
        .collect();

    let mut out: Vec<CategoryMetrics> = keys
        .into_iter()
        .map(|key| CategoryMetrics {
            category: key.0,
            flow: key.1,
            amount: compare(cur, prev, base, |w| {
                w.by_category.get(&key).copied().unwrap_or(0)
            }),
        })
        .collect();

    out.sort_by_key(|c| Reverse(c.amount.current.total_cents));
    out
}

/// All tags seen in any window, largest absolute current amount first.
pub fn build_tags(cur: &WindowAgg, prev: &WindowAgg, base: &[WindowAgg]) -> Vec<TagMetrics> {
    let keys: HashSet<&String> = all_windows(cur, prev, base)
        .flat_map(|w| w.by_tag.keys())
        .collect();

    let mut out: Vec<TagMetrics> = keys
        .into_iter()
        .map(|tag| TagMetrics {
            tag: tag.clone(),
            amount: compare(cur, prev, base, |w| w.by_tag.get(tag).copied().unwrap_or(0)),
        })
        .collect();

    out.sort_by_key(|t| Reverse(t.amount.current.total_cents.abs()));
    out
}

/// Tags used in the current period, most frequent first (ties: by name).
pub fn build_tag_list(cur: &WindowAgg) -> Vec<String> {
    let mut tags: Vec<(&String, &u32)> = cur.tag_counts.iter().collect();
    tags.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    tags.into_iter().map(|(t, _)| t.clone()).collect()
}

/// Net per day of each baseline window → mean / median / min / max.
pub fn build_forecast(base: &[WindowAgg]) -> Option<ForecastInputs> {
    if base.is_empty() {
        return None;
    }
    let mut rates: Vec<f64> = base
        .iter()
        .map(|w| (w.income - w.outflow) as f64 / w.days.max(1) as f64)
        .collect();
    rates.sort_by(f64::total_cmp);

    let n = rates.len();
    let median = if n % 2 == 1 {
        rates[n / 2]
    } else {
        (rates[n / 2 - 1] + rates[n / 2]) / 2.0
    };

    Some(ForecastInputs {
        windows_used: n as u8,
        net_per_day_mean: rates.iter().sum::<f64>() / n as f64,
        net_per_day_median: median,
        net_per_day_min: rates[0],
        net_per_day_max: rates[n - 1],
    })
}

// ==== Helper ====

fn period_value(total: i64, days: i64) -> PeriodValue {
    PeriodValue {
        total_cents: total,
        per_day_cents: total as f64 / days.max(1) as f64,
    }
}

fn delta(current: i64, reference: i64) -> Delta {
    let diff = current - reference;
    Delta {
        abs_cents: diff,
        pct: (reference != 0).then(|| diff as f64 / reference.abs() as f64 * 100.0),
    }
}

// TODO: Checke ich noch nicht
/// Builds a Comparison for any metric picked out of a WindowAgg by `value`.
/// Baseline = average window: mean total, per-day over all baseline days.
fn compare(
    cur: &WindowAgg,
    prev: &WindowAgg,
    base: &[WindowAgg],
    value: impl Fn(&WindowAgg) -> i64,
) -> Comparison {
    let current = period_value(value(cur), cur.days);
    let previous = period_value(value(prev), prev.days);

    let baseline = (!base.is_empty()).then(|| {
        let total: i64 = base.iter().map(&value).sum();
        let days: i64 = base.iter().map(|w| w.days).sum();
        PeriodValue {
            total_cents: (total as f64 / base.len() as f64).round() as i64,
            per_day_cents: total as f64 / days.max(1) as f64,
        }
    });

    Comparison {
        vs_previous: delta(current.total_cents, previous.total_cents),
        vs_baseline: baseline.map(|b| delta(current.total_cents, b.total_cents)),
        current,
        previous,
        baseline,
    }
}

fn median(mut v: Vec<i64>) -> Option<i64> {
    if v.is_empty() {
        return None;
    }
    let mid = v.len() / 2;
    Some(*v.select_nth_unstable(mid).1)
}

fn all_windows<'a>(
    cur: &'a WindowAgg,
    prev: &'a WindowAgg,
    base: &'a [WindowAgg],
) -> impl Iterator<Item = &'a WindowAgg> {
    [cur, prev].into_iter().chain(base)
}

// ==== Tests ====

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn window(s: NaiveDate, e: NaiveDate) -> DateWindow {
        DateWindow { start: s, end: e }
    }

    #[test]
    fn month_windows_stay_on_calendar_months() {
        let cur = window(d(2026, 3, 1), d(2026, 3, 31));
        let prev = previous_windows(cur, 3);
        assert_eq!(prev[0], window(d(2026, 2, 1), d(2026, 2, 28)));
        assert_eq!(prev[1], window(d(2026, 1, 1), d(2026, 1, 31)));
        assert_eq!(prev[2], window(d(2025, 12, 1), d(2025, 12, 31)));
    }

    #[test]
    fn month_windows_stay_on_calendar_months_leap_year() {
        let cur = window(d(2024, 3, 1), d(2024, 3, 31));
        let prev = previous_windows(cur, 3);
        assert_eq!(prev[0], window(d(2024, 2, 1), d(2024, 2, 29)));
        assert_eq!(prev[1], window(d(2024, 1, 1), d(2024, 1, 31)));
        assert_eq!(prev[2], window(d(2023, 12, 1), d(2023, 12, 31)));
    }

    #[test]
    fn multi_month_windows() {
        let cur = window(d(2026, 7, 1), d(2026, 9, 30));
        assert_eq!(
            previous_windows(cur, 1)[0],
            window(d(2026, 4, 1), d(2026, 6, 30))
        );
    }

    #[test]
    fn custom_range_uses_same_day_length() {
        let cur = window(d(2026, 10, 3), d(2026, 11, 1)); // 30 days
        let prev = previous_windows(cur, 1);
        assert_eq!(prev[0], window(d(2026, 9, 3), d(2026, 10, 2)));
        assert_eq!(prev[0].len_days(), 30);
    }

    #[test]
    fn delta_pct_none_on_zero() {
        assert!(delta(500, 0).pct.is_none());
    }
}
