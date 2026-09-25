<script lang="ts">
	import type { TransactionCategoryStackedBarDatum } from '$lib/types/Visualizations';
	import { Plot, BarY } from 'svelteplot';
	import Card from '../ui/card/Card.svelte';
	import { getCategoryColor, formatCategoryLabel } from '$lib/category-tag-dictionary';

	let { data = [] }: { data: TransactionCategoryStackedBarDatum[] } = $props();
	let selectedData = $state<TransactionCategoryStackedBarDatum | null>(null);

	let activeCategories = $derived(Array.from(new Set(data.map((d) => d.category))));
	let activeColors = $derived(activeCategories.map((cat) => getCategoryColor(cat)));
</script>

<div class="w-full overflow-x-auto overflow-y-hidden">
	<Plot
		x={{ type: 'band', grid: true, tickRotate: -45 }}
		y={{ axis: 'left', grid: true }}
		color={{
			legend: true,
			domain: activeCategories,
			range: activeColors
		}}
	>
		<BarY
			{data}
			x="timeLabel"
			sort={{ x: 'date' }}
			y={(d) => Math.abs(d.amount / 100)}
			fill="category"
			title={(d) => `${d.category}: €${Math.abs(d.amount / 100).toFixed(2)}`}
			onclick={(e, d) => (selectedData = d)}
		/>
	</Plot>
</div>

{#if selectedData}
	<Card class="mt-4">
		<p><strong>Date:</strong> {selectedData.timeLabel}</p>
		<p><strong>Category:</strong> {formatCategoryLabel(selectedData.category)}</p>
		<p>
			<strong>Amount:</strong> €{Math.abs(selectedData.amount / 100).toFixed(2)}
		</p>
	</Card>
{/if}
