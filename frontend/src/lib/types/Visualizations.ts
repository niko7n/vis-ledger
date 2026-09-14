// Strict contracts for what a chart needs

// Calendar Overview
export type CalHeatmapDatum = {
	date: Date;
	amount: number;
	weekOffset: number;
	dayOfWeek: number;
} & Record<string | symbol, any>;

export type TransactionCategoryStackedBarDatum = {
	date: Date;
	amount: number;
	category: string;
	timeLabel: string;
};
