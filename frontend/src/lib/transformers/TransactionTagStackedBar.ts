import type { TransactionTagStackedBarDatum } from "$lib/types/Visualizations";

export function transformTransactionTagStackedBar(
	data: Transaction[],
	expense: boolean,
): TransactionTagStackedBarDatum[] {
	if (!data || data.length === 0) return [];

	const oldestDate = new Date(data[0].booking_date.split("T")[0]);
	const newestDate = new Date(
		data[data.length - 1].booking_date.split("T")[0],
	);

	const ONE_DAY_MS = 1000 * 60 * 60 * 24;
	const timeSpand = Math.abs(oldestDate.getTime() - newestDate.getTime());
	const spanInDays = timeSpand / ONE_DAY_MS;

	const validTxs = data.filter(
		(tx) => !(expense ? tx.amount >= 0 : tx.amount <= 0),
	);

	// Count tag frequency
	const tagCounts = new Map<string, number>();
	for (const tx of validTxs) {
		if (tx.tags) {
			for (const tag of tx.tags) {
				tagCounts.set(tag, (tagCounts.get(tag) || 0) + 1);
			}
		}
	}

	const MIN_OCCURRENCES = 2;
	const validTags = new Set(
		[...tagCounts.entries()]
			.filter(([_, count]) => count >= MIN_OCCURRENCES)
			.map(([tag, _]) => tag),
	);

	const aggregationMap = new Map<string, TransactionTagStackedBarDatum>();
	const uniqueDates = new Set<string>();
	const uniqueActiveTags = new Set<string>();

	for (const tx of data) {
		const txValidTags = tx.tags?.filter((t) => validTags.has(t)) || [];

		const tag = txValidTags.length > 0 ? txValidTags[0] : "Other";
		uniqueActiveTags.add(tag);

		// Date grouping
		let dateString: string;
		let timeLabel: string;
		if (spanInDays <= 35) {
			dateString = tx.booking_date.split("T")[0];
			timeLabel = new Date(dateString).toLocaleString("default", {
				month: "short",
				day: "numeric",
			});
		} else {
			const parts = tx.booking_date.split("-");
			dateString = `${parts[0]}-${parts[1]}-01`;
			timeLabel = new Date(dateString).toLocaleString("default", {
				month: "short",
				year: "numeric",
			});
		}

		uniqueDates.add(dateString);
		const compositeKey = `${dateString}_${tag}`;
		const existingEntry = aggregationMap.get(compositeKey);

		if (existingEntry) {
			existingEntry.amount += tx.amount;
		} else {
			aggregationMap.set(compositeKey, {
				date: new Date(dateString),
				amount: tx.amount,
				tag: tag,
				timeLabel: timeLabel,
			});
		}
	}

	return Array.from(aggregationMap.values()).sort(
		(a, b) => a.date.getTime() - b.date.getTime(),
	);
}
