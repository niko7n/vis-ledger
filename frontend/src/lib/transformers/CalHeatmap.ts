import type { CalHeatmapDatum } from "$lib/types/Visualizations";

// Always just the last 365 days
export function transformToCalHeatmap(
	data: Transaction[],
	expense: boolean,
): CalHeatmapDatum[] {
	if (!data || data.length === 0) return [];

	const dailyTotals = new Map();
	const startDate = new Date(data[0].booking_date.split("T")[0]);
	const oneYearAgo = new Date(startDate);
	oneYearAgo.setDate(startDate.getDate() - 365);
	oneYearAgo.setHours(0, 0, 0, 0);

	for (const tx of data) {
		if (expense ? tx.amount >= 0 : tx.amount <= 0) continue;

		const dateString = tx.booking_date.split("T")[0];
		const txDate = new Date(dateString);

		if (txDate >= oneYearAgo) {
			const current = dailyTotals.get(dateString) || 0;
			dailyTotals.set(dateString, current + tx.amount);
		}
	}

	return Array.from(dailyTotals, ([date, amount]) => {
		const d = new Date(date);

		// Calculate which week column this day belongs to (0 to ~52)
		const diffTime = d.getTime() - oneYearAgo.getTime();
		const weekOffset = Math.floor(diffTime / (1000 * 60 * 60 * 24 * 7));

		return {
			date: d,
			amount,
			weekOffset,
			dayOfWeek: d.getUTCDay(),
		};
	});
}
