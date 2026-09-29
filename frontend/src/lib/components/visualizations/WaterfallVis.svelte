<script lang="ts">
	import { Plot, BarY, setPlotDefaults } from 'svelteplot';
	import Card from '../ui/card/Card.svelte';
	import type { WaterfallDatum } from '$lib/types/Visualizations';
	import { formatCategoryLabel } from '$lib/category-tag-dictionary';
	import { formatAmountString } from '$lib/utils/formatting';

	let { data = [] }: { data: any[] } = $props();
	let selectedData = $state<any | null>(null);

	const legendData: Record<string, string> = {
		Income: 'var(--positive)',
		Expense: 'var(--negative)'
	};

	let waterfallData: WaterfallDatum[] = $derived(
		data.reduce((acc, d: WaterfallDatum, i) => {
			const prevTotal = i === 0 ? 0 : acc[i - 1].y2;
			const rawAmount = (d.change ?? d.amount) / 100;
			const step = d.type === 'income' ? Math.abs(rawAmount) : -Math.abs(rawAmount);

			acc.push({
				...d,
				y1: prevTotal,
				y2: prevTotal + step
			});
			return acc;
		}, [])
	);

	setPlotDefaults({
		bar: {
			borderRadius: 4
		}
	});
</script>

<div class="w-full">
	<div class="flex flex-wrap gap-2 mb-4 mt-2 px-2">
		{#each Object.entries(legendData) as [label, color]}
			<div class="flex items-center gap-1.5">
				<span class="w-3 h-3" style="background-color: {color};"> </span>
				<span class="text-xs">
					<!-- Using 'label' passes "Expense" or "Income" into your formatter -->
					{formatCategoryLabel(label)}
				</span>
			</div>
		{/each}
	</div>

	<Plot
		x={{
			tickFormat: (d) => formatCategoryLabel(waterfallData[Number(d)]?.category) ?? '',
			label: false,
			tickRotate: -75,
			grid: true
		}}
		y={{ grid: true }}
	>
		<BarY
			data={waterfallData}
			sort={false}
			x={(d, i) => i}
			y1="y1"
			y2="y2"
			fill={(d: WaterfallDatum) => {
				const baseColor = d.type === 'income' ? 'var(--positive)' : 'var(--negative)';
				const isDimmed = selectedData && selectedData.category !== d.category;
				return isDimmed ? `color-mix(in srgb, ${baseColor} 50%, transparent)` : baseColor;
			}}
			onclick={(e, d: WaterfallDatum) => {
				selectedData = selectedData?.category === d.category ? null : d;
			}}
		/>
	</Plot>
</div>

{#if selectedData}
	<Card class="mt-4">
		<p><strong>Category:</strong> {formatCategoryLabel(selectedData.category)}</p>
		<p>
			<strong>Change:</strong>
			{formatAmountString(Math.abs(selectedData.change))} ({selectedData.type})
		</p>
	</Card>
{/if}
