<script lang="ts">
	import TransactionList from "$lib/components/features/transactions/TransactionList.svelte";
	import TransactionFilter from "$lib/components/features/transactions/TransactionFilter.svelte";
	import { untrack } from "svelte";
	import { page } from "$app/state";
	import { goto } from "$app/navigation";
	import Button from "$lib/components/ui/button/button.svelte";

	let { data } = $props<{
		data: { transactions: any[]; nextCursor: string | null };
	}>();

	let allTxns = $state<any[]>([]);

	$effect(() => {
		if (!data.transactions) return;

		const isFirstPage = !page.url.searchParams.has("cursor");

		if (isFirstPage) {
			// Reset the list when filters change or the user is on page 1
			allTxns = data.transactions || [];
		} else {
			// Append for pagination
			// Use untrack to read 'allTxns' without subscribing to its changes
			untrack(() => {
				const newItems = data.transactions || [];
				const existingIds = new Set(allTxns.map((t) => t.id));

				const uniqueNewItems = newItems.filter(
					(t) => !existingIds.has(t.id),
				);

				allTxns = [...allTxns, ...uniqueNewItems];
			});
		}
	});

	function loadMore() {
		if (!data.nextCursor) return;

		const query = new URLSearchParams(page.url.searchParams);
		query.set("cursor", data.nextCursor);

		goto(`?${query.toString()}`, {
			replaceState: true,
			noScroll: true,
			keepFocus: true,
		});
	}
</script>

<h1 class="text-4xl font-extrabold tracking-tight text-balance mb-10">
	Transactions
</h1>

<TransactionFilter />
<TransactionList transactions={allTxns} />

{#if data.nextCursor}
	<div class="flex pt-4">
		<Button
			onclick={loadMore}
			variant="secondary"
			size="lg"
			class="mx-auto cursor-pointer">Load More</Button
		>
	</div>
{/if}
