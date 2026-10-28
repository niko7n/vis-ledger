<script lang="ts">
	import TransactionList from '$lib/components/features/transactions/TransactionList.svelte';
	import DateRangeSelector from '$lib/components/ui/date-range/DateRangeSelector.svelte';
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import { goto, invalidateAll } from '$app/navigation';
	import Button from '$lib/components/ui/button/button.svelte';
	import PageTitle from '$lib/components/ui/page-title/PageTitle.svelte';
	import AutoCatWrapper from '$lib/components/features/auto-categorization/AutoCatWrapper.svelte';
	import type { Transaction } from '$lib/types/Transaction';

	let { data } = $props<{
		data: { transactions: Transaction[]; nextCursor: string | null };
	}>();

	let allTxns = $state<Transaction[]>([]);
	let startDate = $state('');
	let endDate = $state('');

	const refreshlist = async () => {
		if (page.url.searchParams.has('cursor')) {
			const query = new URLSearchParams(page.url.searchParams);
			query.delete('cursor');
			await goto(`?${query.toString()}`, {
				invalidateAll: true,
				replaceState: true,
				noScroll: true,
				keepFocus: true
			});
		} else {
			await invalidateAll();
		}
	};

	$effect(() => {
		if (!data.transactions) return;

		const isFirstPage = !page.url.searchParams.has('cursor');

		if (isFirstPage) {
			// Reset the list when filters change or the user is on page 1
			allTxns = data.transactions || [];
		} else {
			// Append for pagination
			// Use untrack to read 'allTxns' without subscribing to its changes
			untrack(() => {
				const newItems = data.transactions || [];
				const existingIds = new Set(allTxns.map((t) => t.id));

				const uniqueNewItems = newItems.filter((t: Transaction) => !existingIds.has(t.id));

				allTxns = [...allTxns, ...uniqueNewItems];
			});
		}
	});

	$effect(() => {
		const currentFrom = page.url.searchParams.get('from') || '';
		const currentTo = page.url.searchParams.get('to') || '';

		if (startDate !== currentFrom || endDate !== currentTo) {
			// Copy current params but untrack them so the effect doesn't re-run on URL changes
			const query = new URLSearchParams(untrack(() => page.url.searchParams));

			if (startDate) query.set('from', startDate);
			else query.delete('from');

			if (endDate) query.set('to', endDate);
			else query.delete('to');

			// Reset cursor when filter is changed
			query.delete('cursor');

			goto(`?${query.toString()}`, { keepFocus: true, noScroll: true, replaceState: true });
		}
	});

	const loadMore = () => {
		if (!data.nextCursor) return;

		const query = new URLSearchParams(page.url.searchParams);
		query.set('cursor', data.nextCursor);

		goto(`?${query.toString()}`, {
			replaceState: true,
			noScroll: true,
			keepFocus: true
		});
	};
</script>

<PageTitle>Transactions</PageTitle>
<AutoCatWrapper onClose={refreshlist} />

<h3>Filter</h3>
<DateRangeSelector bind:startDate bind:endDate />
<TransactionList bind:transactions={allTxns} />

{#if data.nextCursor}
	<div class="flex pt-4">
		<Button onclick={loadMore} variant="secondary" class="mx-auto cursor-pointer">Load More</Button>
	</div>
{/if}
