// Strict contracts for what a chart needs

// Calendar Overview
export type CalHeatmapDatum = {
	date: Date;
	amount: number;
	weekOffset: number;
	dayOfWeek: number;
	tags: string[];
	categories: string[];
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

export type TagBeeswarmDatum = {
	tag: string;
	count: number;
	avgAmount: number; // cents
	category: string; // category this tag is most often assigned to
};
