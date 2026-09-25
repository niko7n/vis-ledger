<script lang="ts">
	import PageTitle from '$lib/components/ui/page-title/PageTitle.svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { InformationCircleIcon } from '@hugeicons/core-free-icons';
	import Section from '$lib/components/ui/section/Section.svelte';
	import WidgetGrid from '$lib/components/ui/widget/WidgetGrid.svelte';
	import { WidgetRegistry } from '$lib/registry/Widgets';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { untrack } from 'svelte';
	import DateRangeSelector from '$lib/components/ui/date-range/DateRangeSelector.svelte';

	let { data } = $props();

	let startDate = $state(page.url.searchParams.get('from') || '');
	let endDate = $state(page.url.searchParams.get('to') || '');

	$effect(() => {
		const currentFrom = page.url.searchParams.get('from') || '';
		const currentTo = page.url.searchParams.get('to') || '';

		if (startDate !== currentFrom || endDate !== currentTo) {
			const query = new URLSearchParams(untrack(() => page.url.searchParams));

			if (startDate) query.set('from', startDate);
			else query.delete('from');

			if (endDate) query.set('to', endDate);
			else query.delete('to');

			goto(`?${query.toString()}`, { keepFocus: true, noScroll: true, replaceState: true });
		}
	});

	let widgets = $derived([
		{
			id: 'heatmap-income',
			title: 'Income Activity',
			description: 'Your income over the selected period.',
			VisComponent: WidgetRegistry['cal-heatmap'].component,
			data: WidgetRegistry['cal-heatmap'].transformer(data.transactions, false)
		},
		{
			id: 'heatmap-expense',
			title: 'Expense Activity',
			description: 'Your expenses over the selected period.',
			VisComponent: WidgetRegistry['cal-heatmap'].component,
			data: WidgetRegistry['cal-heatmap'].transformer(data.transactions, true)
		},
		{
			id: 'stacked-transactions-income',
			title: 'Stacked Income Categories',
			description: 'The transaction amounts grouped by their assigned category over time.',
			VisComponent: WidgetRegistry['stacked-bars'].component,
			data: WidgetRegistry['stacked-bars'].transformer(data.transactions, false)
		},
		{
			id: 'stacked-transactions-expense',
			title: 'Stacked Expenses Categories',
			description: 'The transaction amounts grouped by their assigned category over time.',
			VisComponent: WidgetRegistry['stacked-bars'].component,
			data: WidgetRegistry['stacked-bars'].transformer(data.transactions, true)
		},
		{
			id: 'waterfall-all-time',
			title: 'Period Category Waterfall',
			description: 'Aggregated income and expenses across the selected period.',
			VisComponent: WidgetRegistry['month-waterfall'].component,
			data: WidgetRegistry['month-waterfall'].transformer(data.transactions)
		}
	]);
</script>

<PageTitle>Overview</PageTitle>

<div class="mb-4">
	<h3>Filter</h3>
	<DateRangeSelector bind:startDate bind:endDate />
</div>

{#if data.transactions.length === 0}
	<div class="flex pt-4 items-center gap-3">
		<HugeiconsIcon size={20} icon={InformationCircleIcon} />
		<p>No transactions found.</p>
	</div>
{:else}
	<Section
		title="Current Status"
		description="This is your financial situation over the last 365 days from your latest transaction."
	>
		<WidgetGrid {widgets} />
	</Section>
{/if}
