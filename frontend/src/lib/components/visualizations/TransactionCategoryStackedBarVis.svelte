<script lang="ts">
	import type { TransactionCategoryStackedBarDatum } from '$lib/types/Visualizations';
	import { Plot, BarY } from 'svelteplot';
	import Card from '../ui/card/Card.svelte';
	import Category from '../features/category/Category.svelte';
	import { getCategoryColor, formatCategoryLabel } from '$lib/category-tag-dictionary';
	import { formatAmountString } from '$lib/utils/formatting';

	let { data = [] }: { data: TransactionCategoryStackedBarDatum[] } = $props();
	let selectedData = $state<TransactionCategoryStackedBarDatum | null>(null);

	let activeCategories = $derived(Array.from(new Set(data.map((d) => d.category))));
	let activeColors = $derived(activeCategories.map((cat) => getCategoryColor(cat)));
</script>

<div class="w-full">
	<!-- Custom Legend -->
	<div class="flex flex-wrap gap-2 mb-4 mt-2 px-2">
		{#each activeCategories as category, i}
			<div class="flex items-center gap-1.5">
				<span class="w-3 h-3" style="background-color: {activeColors[i]};"> </span>
				<span class="text-xs">
					{formatCategoryLabel(category)}
				</span>
			</div>
		{/each}
	</div>

	<!-- Plot -->
	<div class="overflow-x-auto overflow-y-hidden">
		<Plot
			x={{ type: 'band', grid: true, label: false, tickRotate: -45 }}
			y={{ axis: 'left', grid: true }}
		>
			<BarY
				{data}
				x="timeLabel"
				sort={{ x: 'date' }}
				y={(d: TransactionCategoryStackedBarDatum) => Math.abs(d.amount / 100)}
				{...{ z: 'category' } as any}
				fill={(d: TransactionCategoryStackedBarDatum) => {
					const baseColor = getCategoryColor(d.category);
					if (!selectedData) return baseColor;

					if (selectedData.category !== d.category) {
						return `color-mix(in srgb, ${baseColor} 30%, transparent)`;
					}

					if (selectedData.timeLabel !== d.timeLabel) {
						return `color-mix(in srgb, ${baseColor} 75%, transparent)`;
					}

					return baseColor;
				}}
				cursor="pointer"
				onclick={(_, d: TransactionCategoryStackedBarDatum) =>
					(selectedData = selectedData?.category === d.category ? null : d)}
			/>
		</Plot>
	</div>
</div>

{#if selectedData}
	<Card class="mt-3 px-3 py-2 space-y-1.5">
		<div class="flex items-baseline justify-between gap-3 text-sm">
			<span class="text-muted-foreground">{selectedData.timeLabel}</span>
			<span class="font-semibold tabular-nums">
				{formatAmountString(Math.abs(selectedData.amount))}
			</span>
		</div>
		<Category category={selectedData.category} />
	</Card>
{/if}
