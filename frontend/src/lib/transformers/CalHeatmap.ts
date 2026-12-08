import type { CalHeatmapDatum } from '$lib/types/Visualizations';
import type { Transaction } from '$lib/types/Transaction';

const DAY_MS = 1000 * 60 * 60 * 24;

// 'YYYY-MM-DD...' -> UTC midnight timestamp (NaN if unparsable)
const toUtcDay = (s: string): number => {
	const [y, m, d] = s.split('T')[0].split('-').map(Number);
	return Date.UTC(y, m - 1, d);
};

type DayBucket = { amount: number; tags: Set<string>; categories: Set<string> };

// Monday = 0 … Sunday = 6
const mondayIndex = (utcMs: number): number => (new Date(utcMs).getUTCDay() + 6) % 7;

// Always just the last 365 days
export const transformToCalHeatmap = (data: Transaction[], expense: boolean): CalHeatmapDatum[] => {
	if (!data || data.length === 0) return [];

	const dailyTotals = new Map<number, DayBucket>();
	for (const tx of data) {
		if (expense ? tx.amount >= 0 : tx.amount <= 0) continue;
		const day = toUtcDay(tx.booking_date);
		if (!Number.isFinite(day)) continue;

		let bucket = dailyTotals.get(day);
		if (!bucket) {
			bucket = { amount: 0, tags: new Set(), categories: new Set() };
			dailyTotals.set(day, bucket);
		}
		bucket.amount += tx.amount;
		tx.tags?.forEach((t) => bucket.tags.add(t));
		if (tx.category) bucket.categories.add(tx.category);
	}
	if (dailyTotals.size === 0) return [];

	// Monday of the week containing the oldest day
	const oldest = Math.min(...dailyTotals.keys());
	const firstMonday = oldest - mondayIndex(oldest) * DAY_MS;

	return [...dailyTotals]
		.sort(([a], [b]) => a - b)
		.map(([day, { amount, tags, categories }]) => ({
			date: new Date(day),
			amount,
			weekOffset: Math.floor((day - firstMonday) / (7 * DAY_MS)),
			dayOfWeek: mondayIndex(day),
			tags: [...tags].sort(),
			categories: [...categories].sort()
		}));
};
