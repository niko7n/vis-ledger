import type { TransactionCategoryStackedBarDatum } from '$lib/types/Visualizations';
import type { Transaction } from '$lib/types/Transaction';

export const transformTransactionCategoryStackedBar = (
	data: Transaction[],
	expense: boolean
): TransactionCategoryStackedBarDatum[] => {
	if (!data || data.length === 0) return [];

	const oldestDate = new Date(data[0].booking_date.split('T')[0]);
	const newestDate = new Date(data[data.length - 1].booking_date.split('T')[0]);

	const ONE_DAY_MS = 1000 * 60 * 60 * 24;
	const timeSpand = Math.abs(oldestDate.getTime() - newestDate.getTime());
	const spanInDays = timeSpand / ONE_DAY_MS;

	const validTxs = data.filter((tx) => !(expense ? tx.amount >= 0 : tx.amount <= 0));

	const aggregationMap = new Map<string, TransactionCategoryStackedBarDatum>();
	const uniqueDates = new Set<string>();

	for (const tx of validTxs) {
		// Date grouping
		let dateString: string;
		let timeLabel: string;
		if (spanInDays <= 35) {
			dateString = tx.booking_date.split('T')[0];
			timeLabel = new Date(dateString).toLocaleString('default', {
				month: 'short',
				day: 'numeric'
			});
		} else {
			const parts = tx.booking_date.split('-');
			dateString = `${parts[0]}-${parts[1]}-01`;
			timeLabel = new Date(dateString).toLocaleString('default', {
				month: 'short',
				year: 'numeric'
			});
		}

		const category = tx.category || 'Uncategorized';

		uniqueDates.add(dateString);
		const compositeKey = `${dateString}_${category}`;
		const existingEntry = aggregationMap.get(compositeKey);

		if (existingEntry) {
			existingEntry.amount += tx.amount;
		} else {
			aggregationMap.set(compositeKey, {
				date: new Date(dateString),
				amount: tx.amount,
				category: category,
				timeLabel: timeLabel
			});
		}
	}

	return Array.from(aggregationMap.values()).sort((a, b) => a.date.getTime() - b.date.getTime());
};
