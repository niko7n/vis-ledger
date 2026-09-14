// Central registry to map IDs to components and transforms (for LLM later)
import CalHeatmapVis from "$lib/components/visualizations/CalHeatmapVis.svelte";
import TransactionCategoryStackedBarVis from "$lib/components/visualizations/TransactionCategoryStackedBarVis.svelte";
import MonthWaterfallVis from "$lib/components/visualizations/MonthWaterfallVis.svelte";
import { transformToCalHeatmap } from "$lib/transformers/CalHeatmap";
import { transformToMonthWaterfall } from "$lib/transformers/MonthWaterfall";
import { transformTransactionCategoryStackedBar } from "$lib/transformers/TransactionCategoryStackedBar";

export const WidgetRegistry = {
	"cal-heatmap": {
		component: CalHeatmapVis,
		transformer: transformToCalHeatmap,
	},
	"stacked-bars": {
		component: TransactionCategoryStackedBarVis,
		transformer: transformTransactionCategoryStackedBar,
	},
	"month-waterfall": {
		component: MonthWaterfallVis,
		transformer: transformToMonthWaterfall,
	},
	// "bar-chart": { component: BarChartVis, transformer: transformToBarData },
} as const;
