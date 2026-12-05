<script lang="ts">
	import type { CategoryBreakdown } from '$lib/types/Report';
	import Card from '$lib/components/ui/card/Card.svelte';
	import CategoryFullScreen from './category-list/CategoryFullScreen.svelte';
	import CategoryRow from './category-list/CategoryRow.svelte';
	import PeriodPatterns from './category-list/PeriodPatterns.svelte';
	import PeriodLegend from './category-list/PeriodLegend.svelte';
	import Separator from '$lib/components/ui/separator/separator.svelte';
	import type { Transaction } from '$lib/types/Transaction';

	let {
		categories,
		total,
		outflow = true,
		transactions,
		period
	}: {
		categories: CategoryBreakdown[];
		total: number;
		currency?: string;
		outflow?: boolean;
		transactions: Transaction[];
		period: any;
	} = $props();

	// unique per instance, so the incoming and outflow lists don't share pattern IDs
	const uid = $props.id();

	let selected = $state<CategoryBreakdown | null>(null);
	let open = $state(false);

	const rows = $derived(categories.filter((c) => c.flow === (outflow ? 'outflow' : 'income')));

	const openFor = (item: CategoryBreakdown) => {
		selected = item;
		open = true;
	};
</script>

<Card>
	<PeriodPatterns {uid} />
	<PeriodLegend {uid} />
	<div class="overflow-hidden rounded-sm">
		{#each rows as item, i (item.category ?? 'uncategorized')}
			<CategoryRow {item} {total} {uid} onselect={openFor} />
			{#if i < rows.length - 1}
				<Separator />
			{/if}
		{/each}
	</div>
</Card>

<CategoryFullScreen bind:open item={selected} {uid} {transactions} {period} />
