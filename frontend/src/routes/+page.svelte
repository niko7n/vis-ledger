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
	import * as Alert from '$lib/components/ui/alert/index.js';
	import Button from '$lib/components/ui/button/button.svelte';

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
			id: 'heatmap-expense',
			title: 'Daily Spending',
			description:
				'A daily view of your expenses. Each cell represents your total spending for that day.',
			VisComponent: WidgetRegistry['cal-heatmap'].component,
			data: WidgetRegistry['cal-heatmap'].transformer(data.transactions, { expense: true })
		},
		{
			id: 'stacked-transactions-expense',
			title: 'Expenses by Category',
			description: 'A breakdown of your spending over time. Select a category for more details.',
			VisComponent: WidgetRegistry['stacked-bars'].component,
			data: WidgetRegistry['stacked-bars'].transformer(data.transactions, { expense: true })
		},
		{
			id: 'stacked-transactions-income',
			title: 'Income by Category',
			description:
				'A breakdown of your income sources over time. Select a category for more details.',
			VisComponent: WidgetRegistry['stacked-bars'].component,
			data: WidgetRegistry['stacked-bars'].transformer(data.transactions, { expense: false })
		},
		{
			id: 'waterfall-all-time',
			title: 'Cash Flow',
			description:
				'A summary of your income and expenses. A positive balance means you earned more than you spent.',
			VisComponent: WidgetRegistry['waterfall'].component,
			data: WidgetRegistry['waterfall'].transformer(data.transactions)
		},
		{
			id: 'tag-beeswarm',
			title: 'Expense Tags',
			description:
				'Your tags by average amount. Larger words are used more often, the colour shows their usual category.',
			VisComponent: WidgetRegistry['tag-beeswarm'].component,
			data: WidgetRegistry['tag-beeswarm'].transformer(data.transactions, { expense: true })
		}
	]);
</script>

<PageTitle>Overview</PageTitle>

<div class="mb-4">
	<h3>Filter</h3>
	<DateRangeSelector bind:startDate bind:endDate />
</div>

{#if data.transactions.length === 0}
	<div class="my-8">
		<div class="flex items-center gap-3">
			<HugeiconsIcon size={20} icon={InformationCircleIcon} />
			<p>No transactions available for this period.</p>
		</div>
		<Button class="mt-2 w-full" href="/import">Add transactions</Button>
	</div>
{:else}
	<Section
		title="Activity"
		description="An overview of your recent finances, including {data.transactions
			.length} transactions."
	>
		<WidgetGrid {widgets} />
	</Section>
{/if}
