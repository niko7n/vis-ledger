import type { Component } from "svelte";
import type { Transaction } from "$lib/types/Transaction";
import CalHeatmapVis from "$lib/components/visualizations/CalHeatmapVis.svelte";
import TransactionCategoryStackedBarVis from "$lib/components/visualizations/TransactionCategoryStackedBarVis.svelte";
import WaterfallVis from "$lib/components/visualizations/WaterfallVis.svelte";
import TagBeeswarmVis from "$lib/components/visualizations/TagBeeswarmVis.svelte";
import { transformToCalHeatmap } from "$lib/transformers/CalHeatmap";
import { transformToWaterfall } from "$lib/transformers/Waterfall";
import { transformTransactionCategoryStackedBar } from "$lib/transformers/TransactionCategoryStackedBar";
import { transformToTagBeeswarm } from "$lib/transformers/TagBeeswarm";

export type WidgetConfig = { expense?: boolean; [key: string]: any };
export type WidgetTransformer = (
	data: Transaction[],
	config?: WidgetConfig,
) => any[];

// Decides whether a widget should show expenses or income.
export const resolveExpense = (
	data: Transaction[],
	config?: WidgetConfig,
): boolean => {
	if (typeof config?.expense === "boolean") return config.expense;
	const net = data.reduce((sum, t) => sum + t.amount, 0);
	return net <= 0;
};

export interface WidgetDefinition {
	component: Component<any>;
	transformer: WidgetTransformer;
}

export const WidgetRegistry: Record<string, WidgetDefinition> = {
	"cal-heatmap": {
		component: CalHeatmapVis,
		transformer: (data, config) =>
			transformToCalHeatmap(data, config?.expense ?? true),
	},
	"stacked-bars": {
		component: TransactionCategoryStackedBarVis,
		transformer: (data, config) =>
			transformTransactionCategoryStackedBar(
				data,
				config?.expense ?? true,
			),
	},
	waterfall: {
		component: WaterfallVis,
		transformer: (data) => transformToWaterfall(data),
	},
	"tag-beeswarm": {
		component: TagBeeswarmVis,
		transformer: (data, config) =>
			transformToTagBeeswarm(data, config?.expense ?? true),
	},
} as const;
