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

export type WaterfallType = 'income' | 'expense';

export interface WaterfallDatum {
	category: string;
	type: WaterfallType;
	change: number;
	start: number;
	end: number;
}
