<script lang="ts">
	import TransactionList from "$lib/components/features/transactions/TransactionList.svelte";
	import { page } from "$app/state";
	import { goto } from "$app/navigation";
    import TransactionItem from "$lib/components/features/transactions/TransactionItem.svelte";

	let { data } = $props();

	let allTxns = $state<Transaction[]>([]);

	$effect(() => {
		if (data.transactions) {
			const newItems = (data.transactions as Transaction[]).filter(
				(item: Transaction) =>
					!allTxns.some((existing) => existing.id === item.id),
			);

			allTxns.push(...newItems);
		}
	});

	function applyFilter(newFrom: string) {
		allTxns = [];
		const query = new URLSearchParams(page.url.searchParams);
		query.set("from", newFrom);
		query.delete("cursor"); // Reset pagination when filter changes

		goto(`?${query.toString()}`, { keepFocus: true, noScroll: true });
	}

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

<!-- TODO: Add date selection in Drawer component -->
<input
	type="date"
	onchange={(e) => applyFilter(e.currentTarget.value)}
	class="border p-2 mb-4"
/>

{#if allTxns.length === 0}
	<p>No Transactions</p>
{:else}

<TransactionList>
	{#each allTxns as txn}
		<TransactionItem transaction={txn} />
	{/each}
</TransactionList>
{/if}

{#if data.nextCursor}
	<button onclick={loadMore} class="bg-blue-500 text-white px-4">
		Load More
	</button>
{/if}

