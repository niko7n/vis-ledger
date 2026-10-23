import type { TagBeeswarmDatum } from "$lib/types/Visualizations";
import type { Transaction } from "$lib/types/Transaction";

type TagAggregate = {
	count: number;
	total: number;
	categories: Map<string, number>;
};

export function transformToTagBeeswarm(
	transactions: Transaction[],
	expense: boolean,
): TagBeeswarmDatum[] {
	const validTxs = transactions.filter((tx) =>
		expense ? tx.amount < 0 : tx.amount > 0,
	);
	const byTag = new Map<string, TagAggregate>();

	// Aggregate count, amount and category usage per tag
	for (const tx of validTxs) {
		const category = tx.category || "Uncategorized";

		for (const tag of tx.tags ?? []) {
			const entry = byTag.get(tag) ?? {
				count: 0,
				total: 0,
				categories: new Map(),
			};
			entry.count += 1;
			entry.total += Math.abs(tx.amount);
			entry.categories.set(
				category,
				(entry.categories.get(category) ?? 0) + 1,
			);
			byTag.set(tag, entry);
		}
	}

	return [...byTag].map(([tag, entry]) => ({
		tag,
		count: entry.count,
		avgAmount: entry.total / entry.count,
		category: mostFrequentCategory(entry.categories),
	}));
}

const mostFrequentCategory = (counts: Map<string, number>): string => {
	let best = "Uncategorized";
	let bestCount = 0;
	for (const [key, count] of counts) {
		if (count > bestCount) {
			best = key;
			bestCount = count;
		}
	}
	return best;
};
