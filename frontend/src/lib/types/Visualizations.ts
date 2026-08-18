// Strict contracts for what a chart needs

// Calendar Overview
export type CalHeatmapDatum = {
	date: Date;
	amount: number;
	weekOffset: number;
	dayOfWeek: number;
} & Record<string | symbol, any>;

export type TransactionTagStagedBarDatum = {
	date: Date;
	amount: number;
	tag: string;
	timeLabel: string;
}
