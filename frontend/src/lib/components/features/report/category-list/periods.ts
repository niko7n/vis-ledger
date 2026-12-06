import type { MetricComparison } from '$lib/types/Report';

export type PatternKind = 'stripes' | 'dots';

export const PERIODS = [
	{ key: 'Typical', source: 'baseline', pattern: 'stripes' },
	{ key: 'Previous', source: 'previous', pattern: 'dots' },
	{ key: 'Current', source: 'current', pattern: null }
] as const satisfies readonly {
	key: string;
	source: 'baseline' | 'previous' | 'current';
	pattern: PatternKind | null;
}[];

export type PeriodKey = (typeof PERIODS)[number]['key'];

export const PERIOD_KEYS: PeriodKey[] = PERIODS.map((p) => p.key);

export type PeriodDatum = {
	period: PeriodKey;
	amount: number;
	pattern: PatternKind | null;
};

export const patternId = (uid: string, kind: PatternKind) => `${uid}-${kind}`;

export const patternUrl = (uid: string, kind: PatternKind | null) =>
	kind ? `url(#${patternId(uid, kind)})` : null;

export const toSeries = (item: { amount: MetricComparison }): PeriodDatum[] =>
	PERIODS.map((p) => ({
		period: p.key,
		amount: (item.amount[p.source]?.total_cents ?? 0) / 100,
		pattern: p.pattern
	}));
