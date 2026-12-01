export interface DateRange {
	start: string; // ISO date string, e.g. "2026-10-01"
	end: string; // ISO date string, e.g. "2026-10-31"
}

export interface PeriodSummary {
	total_cents: number;
	per_day_cents: number;
}

export interface ComparisonDelta {
	abs_cents: number;
	pct: number | null;
}

export interface MetricComparison {
	current: PeriodSummary;
	previous: PeriodSummary;
	baseline: PeriodSummary;
	vs_previous: ComparisonDelta;
	vs_baseline: ComparisonDelta;
}

export interface PeriodMeta {
	current: DateRange;
	previous: DateRange;
	baseline_windows: DateRange[];
	length_days: number;
	currency: string;
	k_requested: number;
	k_used: number;
	baseline_includes_previous: boolean;
	incomplete: boolean;
}

export interface OverallSummary {
	income: MetricComparison;
	outflow: MetricComparison;
	net: MetricComparison;
	median_txn_cents: {
		current: number;
		previous: number;
		baseline: number;
	};
}

export type CashFlowDirection = 'income' | 'outflow';

export interface CategoryBreakdown {
	category: string | null;
	flow: CashFlowDirection;
	amount: MetricComparison;
}

// TODO: Add the others
//
export interface NetForecast {
	windows_used: number;
	net_per_day_mean: number;
	net_per_day_median: number;
	net_per_day_min: number;
	net_per_day_max: number;
}

export interface CashFlowReport {
	meta: PeriodMeta;
	overall: OverallSummary;
	categories: CategoryBreakdown[];
	// tags: TagBreakdown[];
	tags_in_period: string[];
	forecast: NetForecast;
}
