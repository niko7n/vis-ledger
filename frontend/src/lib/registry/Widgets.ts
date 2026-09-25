// Central registry to map IDs to components and transforms (for LLM later)
import CalHeatmapVis from '$lib/components/visualizations/CalHeatmapVis.svelte';
import TransactionCategoryStackedBarVis from '$lib/components/visualizations/TransactionCategoryStackedBarVis.svelte';
import WaterfallVis from '$lib/components/visualizations/WaterfallVis.svelte';
import { transformToCalHeatmap } from '$lib/transformers/CalHeatmap';
import { transformToWaterfall } from '$lib/transformers/Waterfall';
import { transformTransactionCategoryStackedBar } from '$lib/transformers/TransactionCategoryStackedBar';

export const WidgetRegistry = {
	'cal-heatmap': {
		component: CalHeatmapVis,
		transformer: transformToCalHeatmap
	},
	'stacked-bars': {
		component: TransactionCategoryStackedBarVis,
		transformer: transformTransactionCategoryStackedBar
	},
	'month-waterfall': {
		component: WaterfallVis,
		transformer: transformToWaterfall
	}
	// "bar-chart": { component: BarChartVis, transformer: transformToBarData },
} as const;
