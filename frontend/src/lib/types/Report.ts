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
	baseline: PeriodSummary | null;
	vs_previous: ComparisonDelta;
	vs_baseline: ComparisonDelta | null;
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
	cut_off_day: string | null;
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

export interface TagBreakdown {
	tag: string | null;
	amount: MetricComparison;
}

export interface CategoryBreakdown {
	category: string | null;
	flow: CashFlowDirection;
	amount: MetricComparison;
	tags: TagBreakdown[];
}

export interface CashFlowReport {
	meta: PeriodMeta;
	overall: OverallSummary;
	categories: CategoryBreakdown[];
}
