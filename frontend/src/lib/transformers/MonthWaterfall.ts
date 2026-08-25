export function transformToMonthWaterfall(transactions: any[]) {
	const incomeByTag: Record<string, number> = {};
	const expenseByTag: Record<string, number> = {};

	// Aggregate income and expenses each by tag
	for (const tx of transactions) {
		const tag = tx.tags[0] || "Untagged";
		if (tx.amount > 0) {
			incomeByTag[tag] = (incomeByTag[tag] || 0) + tx.amount;
		} else {
			expenseByTag[tag] = (expenseByTag[tag] || 0) + tx.amount;
		}
	}

	const data = [];
	let cumulative = 0;

	// Sum up all income per tag category
	for (const [tag, amount] of Object.entries(incomeByTag)) {
		cumulative += amount;
		console.log(amount);
		data.push({ tag, value: cumulative, change: amount, type: "income" });
	}

	// Reduce it per tag expense category
	for (const [tag, amount] of Object.entries(expenseByTag)) {
		cumulative -= amount;
		data.push({ tag, value: cumulative, change: -amount, type: "expense" });
	}

	return data;
}
