import type { WaterfallDatum } from '$lib/types/Visualizations';
import type { Transaction } from '$lib/types/Transaction';

export const transformToWaterfall = (transactions: Transaction[]): WaterfallDatum[] => {
	const income = new Map<string, number>();
	const expenses = new Map<string, number>();

	// Aggregate income and expenses each by tag
	for (const tx of transactions) {
		const category = tx.category || 'Uncategorized';
		const bucket = tx.amount > 0 ? income : expenses;

		bucket.set(category, (bucket.get(category) ?? 0) + tx.amount);
	}

	// Sort Bars  TODO: Idk If I like this
	const steps: Pick<WaterfallDatum, 'category' | 'type' | 'change'>[] = [
		...[...income]
			.sort((a, b) => b[1] - a[1])
			.map(([category, change]) => ({
				category,
				type: 'income' as const,
				change
			})),
		...[...expenses]
			.sort((a, b) => a[1] - b[1])
			.map(([category, change]) => ({
				category,
				type: 'expense' as const,
				change
			}))
	];

	let total = 0;
	const data: WaterfallDatum[] = steps.map((step) => {
		const start = total;
		total += step.change;
		return { ...step, start, end: total };
	});

	return data;
};
