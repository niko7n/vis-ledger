<script lang="ts">
  import TransactionList from "$lib/components/features/transactions/TransactionList.svelte";
  import { onMount } from "svelte";
  import TransactionFilter from "$lib/components/features/transactions/TransactionFilter.svelte";
  import { untrack } from "svelte";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import Button from "$lib/components/ui/button/button.svelte";
  import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";

  let { data } = $props<{
    data: { transactions: Transaction[]; nextCursor: string | null };
  }>();

  let allTxns = $state<Transaction[]>([]);
  let unCategorized: number | null = $state(null);
  let needCategorization = $derived(
    unCategorized !== null && unCategorized > 0,
  );

  onMount(async () => {
    try {
      const response = await fetch(`/api/transactions/untagged`);
      const data = await response.json();
      unCategorized = data.data.length;
    } catch (err) {
      console.error("Failed to fetch untagged count", err);
      unCategorized = 0;
    }
  });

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

        const uniqueNewItems = newItems.filter((t) => !existingIds.has(t.id));

        allTxns = [...allTxns, ...uniqueNewItems];
      });
    }
  });

  const loadMore = () => {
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

<PageTitle>Transactions</PageTitle>

{#if needCategorization}
Categorization <!-- TODO: Move the auto categorization to here-->
{/if}

<TransactionFilter />
<TransactionList bind:transactions={allTxns} />

{#if data.nextCursor}
  <div class="flex pt-4">
    <Button
      onclick={loadMore}
      variant="secondary"
      class="mx-auto cursor-pointer">Load More</Button
    >
  </div>
{/if}
