<script lang="ts">
	import TransactionList from "$lib/components/features/transactions/TransactionList.svelte";
	import { page } from "$app/state";
	import { goto } from "$app/navigation";
	import TransactionItem from "$lib/components/features/transactions/TransactionItem.svelte";
	import Button from "$lib/components/ui/button/button.svelte";
	import { HugeiconsIcon } from "@hugeicons/svelte";
	import { ArrowReloadHorizontalIcon } from "@hugeicons/core-free-icons";

	let { data } = $props();

	let allTxns = $state<Transaction[]>([]);
	let fromDateValue = $state(page.url.searchParams.get("from") || "");

	$effect(() => {
		if (!data.transactions) return;

		const isFirstPage = !page.url.searchParams.has("cursor");

		if (isFirstPage) {
			allTxns = data.transactions;

			// Auto-initialize the date picker if empty and data exists
			if (!fromDateValue && data.transactions?.[0]?.booking_date) {
				fromDateValue = new Date(data.transactions[0].booking_date)
					.toISOString()
					.split("T")[0];
			}
		} else {
			// Append new transactions for "Load More"
			const existingIds = new Set(allTxns.map((t) => t.id));
			const newItems = data.transactions.filter(
				(t: Transaction) => !existingIds.has(t.id),
			);
			allTxns = [...allTxns, ...newItems];
		}
	});

	function applyFilter(newFrom: string) {
		const query = new URLSearchParams(page.url.searchParams);
		query.set("from", newFrom);
		query.delete("cursor");
		goto(`?${query.toString()}`, {
			keepFocus: true,
			noScroll: true,
		});
	}

	// TODO: (21.04) Currently flawed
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

	function reset() {
		fromDateValue = "";
		console.log(page.url.pathname);
		goto(page.url.pathname, { replaceState: true });
	}
</script>

<h1 class="text-4xl font-extrabold tracking-tight text-balance mb-10">
	Transactions
</h1>

<div class="flex items-center justify-between min-h-10 pb-4">
	<label for="from" class="tracking-tight">From</label>
	<div>
		<input
			type="date"
			id="from"
			onchange={(e) => applyFilter(e.currentTarget.value)}
			bind:value={fromDateValue}
			class="text-sm border-none min-h-10 px-4 py-2 rounded-base appearance-none bg-card text-card-foreground"
		/>
		<Button
			onclick={reset}
			variant="ghost"
			class="h-10 w-10 ml-1"
			aria-label="Reset"
		>
			<HugeiconsIcon icon={ArrowReloadHorizontalIcon} />
		</Button>
	</div>
</div>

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
