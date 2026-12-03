<script lang="ts">
	import type { CategoryBreakdown } from '$lib/types/Report';
	import Card from '$lib/components/ui/card/Card.svelte';
	import CategoryFullScreen from './category-list/CategoryFullScreen.svelte';
	import CategoryRow from './category-list/CategoryRow.svelte';
	import FullPageLayover from '$lib/components/ui/layover/FullPageLayover.svelte';
	import PeriodPatterns from './category-list/PeriodPatterns.svelte';
	import PeriodLegend from './category-list/PeriodLegend.svelte';
	import Separator from '$lib/components/ui/separator/separator.svelte';

	let {
		categories,
		total,
		outflow = true
	}: {
		categories: CategoryBreakdown[];
		total: number;
		currency?: string;
		outflow?: boolean;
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

<FullPageLayover bind:open>
	{#snippet header()}
		<h2>{selected?.category ?? 'Uncategorized'}</h2>
	{/snippet}
	{#snippet body()}
		<!-- TODO: detail content for `selected` similar to the category one -->
		<!-- <CategoryFullScreen item={selected} /> -->
	{/snippet}
</FullPageLayover>
