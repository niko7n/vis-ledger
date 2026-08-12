// Central registry to map IDs to components and transforms (for LLM later)
import CalHeatmapVis from "$lib/components/visualizations/CalHeatmapVis.svelte";
import { transformTransactionsToCalHeatmap } from "$lib/transformers/CalHeatmap";

export const WidgetRegistry = {
	"cal-heatmap": {
		component: CalHeatmapVis,
		transformer: transformTransactionsToCalHeatmap,
	},
	// "bar-chart": { component: BarChartVis, transformer: transformToBarData },
} as const;
