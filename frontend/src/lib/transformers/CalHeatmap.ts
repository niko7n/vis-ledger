import type { CalHeatmapDatum } from '$lib/types/Visualizations';
import type { Transaction } from '$lib/types/Transaction';

// Always just the last 365 days
export const transformToCalHeatmap = (data: Transaction[], expense: boolean): CalHeatmapDatum[] => {
	if (!data || data.length === 0) return [];

	// filter income/expense
	const validTxs = data.filter((tx) => (expense ? tx.amount < 0 : tx.amount > 0));
	if (validTxs.length === 0) return [];

	// Find actual oldest date
	let oldestDateStr = validTxs[0].booking_date;
	for (const tx of validTxs) {
		if (tx.booking_date < oldestDateStr) {
			oldestDateStr = tx.booking_date;
		}
	}

	const startDate = new Date(oldestDateStr.split('T')[0]);
	startDate.setHours(0, 0, 0, 0);

	const dailyTotals = new Map<string, number>();

	for (const tx of validTxs) {
		const dateString = tx.booking_date.split('T')[0];
		const current = dailyTotals.get(dateString) || 0;
		dailyTotals.set(dateString, current + tx.amount);
	}

	return Array.from(dailyTotals, ([date, amount]) => {
		const d = new Date(date);

		// Calculate which week column this day belongs to (0 to ~52)
		const diffTime = d.getTime() - startDate.getTime();
		const weekOffset = Math.floor(diffTime / (1000 * 60 * 60 * 24 * 7));

		return {
			date: d,
			amount,
			weekOffset,
			dayOfWeek: d.getUTCDay()
		};
	});
};
