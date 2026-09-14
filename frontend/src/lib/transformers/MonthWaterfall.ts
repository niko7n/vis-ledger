export function transformToMonthWaterfall(transactions: any[]) {
	const incomeByCategory: Record<string, number> = {};
	const expenseByCategory: Record<string, number> = {};

	// Aggregate income and expenses each by tag
	for (const tx of transactions) {
		const category = tx.category || "Uncategorized";
		if (tx.amount > 0) {
			incomeByCategory[category] =
				(incomeByCategory[category] || 0) + tx.amount;
		} else {
			expenseByCategory[category] =
				(expenseByCategory[category] || 0) + tx.amount;
		}
	}

	const data = [];
	let cumulative = 0;

	// Sum up all income per category
	for (const [category, amount] of Object.entries(incomeByCategory)) {
		cumulative += amount;
		data.push({ category, value: cumulative, change: amount, type: "income" });
	}

	// Reduce it per expense category
	for (const [category, amount] of Object.entries(expenseByCategory)) {
		cumulative -= amount;
		data.push({ category, value: cumulative, change: -amount, type: "expense" });
	}

	return data;
}
