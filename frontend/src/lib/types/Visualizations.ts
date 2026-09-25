// Strict contracts for what a chart needs

// Calendar Overview
export type CalHeatmapDatum = {
	date: Date;
	amount: number;
	weekOffset: number;
	dayOfWeek: number;
};

export type TransactionCategoryStackedBarDatum = {
	date: Date;
	amount: number;
	category: string;
	timeLabel: string;
};

export type WaterfallDatum = {
	amount: number;
	change: number;
	category: string;
	type: string;
};
