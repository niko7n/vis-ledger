<script lang="ts">
  import * as Drawer from "$lib/components/ui/drawer/index.js";
  import Button from "$lib/components/ui/button/button.svelte";
  import Spinner from "$lib/components/ui/spinner/spinner.svelte";
  import TagList from "../tags/TagList.svelte";
  import { formatAmountString } from "$lib/utils/formatting";

  interface Props {
    transaction: Transaction;
    onUpdate: (updatedTransactions: Transaction) => void;
  }

  let { transaction, onUpdate }: Props = $props();

  let draftTags = $state<string[]>([]);
  let isSaving = $state(false);

  $effect(() => {
    draftTags = [...(transaction.tags || [])];
  });

  async function saveTransactions() {
    isSaving = true;
    try {
      const payload = {
        tags: draftTags,
      };

      const res = await fetch(`/api/transactions/${transaction.id}/tags`, {
        method: "PUT",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });

      if (!res.ok) throw new Error("Backend save failed");

      onUpdate({ ...transaction, tags: [...draftTags] });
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

    <!-- Tags -->
    <h3>Tags</h3>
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
