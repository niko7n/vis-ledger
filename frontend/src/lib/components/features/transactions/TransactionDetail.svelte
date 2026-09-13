<script lang="ts">
  import * as Drawer from "$lib/components/ui/drawer/index.js";
  import Button from "$lib/components/ui/button/button.svelte";
  import Spinner from "$lib/components/ui/spinner/spinner.svelte";
  import TagList from "../tags/TagList.svelte";
  import {
    expenseCategories,
    incomeCategories,
  } from "$lib/category-tag-dictionary";
  import { formatAmountString } from "$lib/utils/formatting";

  interface Props {
    transaction: Transaction;
    onUpdate: (updatedTransactions: Transaction) => void;
  }

  let { transaction, onUpdate }: Props = $props();

  let draftCategory = $state<string>();
  let draftTags = $state<string[]>([]);
  let isSaving = $state(false);
  let isIncome = $derived(transaction.amount > 0);
  let availableCategories = $derived(
    isIncome ? incomeCategories : expenseCategories,
  );

  $effect(() => {
    draftCategory = transaction.category || "";
    draftTags = [...(transaction.tags || [])];
  });

  async function saveTransactions() {
    isSaving = true;
    try {
      // Save Tag
      const tagRes = await fetch(`/api/transactions/${transaction.id}/tags`, {
        method: "PUT",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ tags: draftTags }),
      });
      if (!tagRes.ok) throw new Error("Tag save failed");

      // Save Category
      const catRes = await fetch(
        `/api/transactions/${transaction.id}/category`,
        {
          method: "PUT",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ category: draftCategory || null }),
        },
      );
      if (!catRes.ok) throw new Error("Category save failed");

      onUpdate({
        ...transaction,
        tags: [...draftTags],
        category: draftCategory,
      });
    } catch (err) {
      // TODO: Make a visible UI error
      console.error(err);
    } finally {
      isSaving = false;
    }
  }
</script>

<Drawer.Content>
  <Drawer.Header>
    <Drawer.Title>Transaction #{transaction.id}</Drawer.Title>
  </Drawer.Header>
  <Drawer.Footer>
    <!-- Top Information -->
    <p class="text-sm text-muted-foreground">{transaction.booking_date}</p>
    {#if transaction.amount > 0}
      <p class="text-2xl font-bold wrap-break-word">{transaction.payer}</p>
    {:else}
      <p class="text-2xl font-bold wrap-break-word">{transaction.payee}</p>
    {/if}
    <p class="text-sm text-muted-foreground">{transaction.purpose}</p>

    <p class="text-xl">{formatAmountString(transaction.amount)}</p>

    <!-- Category -->
    <h3>Category</h3>
    <select
      bind:value={draftCategory}
      class="w-full rounded-base border bg-popover px-3 py-2 text-sm mb-4"
    >
      <option value="">None</option>
      {#each availableCategories as category}
        <option value={category}>{category}</option>
      {/each}
    </select>

    <!-- Tags -->
    <h3>Tags</h3>
    {#if draftTags.length === 0}
      <p class="text-xs text-muted-foreground">None</p>
    {/if}
    <TagList bind:tags={draftTags} editable={true} />

    <div class="flex gap-2 justify-between">
      <Drawer.Close>Cancel</Drawer.Close>
      <Button onclick={saveTransactions} disabled={isSaving}>
        {#if isSaving}
          <Spinner class="mr-2 h-4 w-4" /> Updating
        {:else}
          Update
        {/if}
      </Button>
    </div>
  </Drawer.Footer>
</Drawer.Content>
