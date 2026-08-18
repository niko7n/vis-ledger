// Central registry to map IDs to components and transforms (for LLM later)
import CalHeatmapVis from "$lib/components/visualizations/CalHeatmapVis.svelte";
import TransactionTagStackedBarVis from "$lib/components/visualizations/TransactionTagStackedBarVis.svelte";
import { transformToCalHeatmap } from "$lib/transformers/CalHeatmap";
import { transformTransactionTagStackedBar } from "$lib/transformers/TransactionTagStackedBar";

export const WidgetRegistry = {
	"cal-heatmap": {
		component: CalHeatmapVis,
		transformer: transformToCalHeatmap,
	},
	"stacked-bars": {
		component: TransactionTagStackedBarVis,
		transformer: transformTransactionTagStackedBar,
	},
	// "bar-chart": { component: BarChartVis, transformer: transformToBarData },
} as const;
