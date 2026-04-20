<script lang="ts">
    import { HugeiconsIcon } from "@hugeicons/svelte";
    import TransactionItem from "./TransactionItem.svelte";
    import { RubberDuckIcon } from "@hugeicons/core-free-icons";

    interface Props {
        transactions: Transaction[];
    }

    let { transactions }: Props = $props();
</script>

<div class="bg-card rounded-base py-1 px-2">
    {#if transactions.length === 0}
        <div class="flex items-center gap-3">
            <HugeiconsIcon size={20} icon={RubberDuckIcon} />
            <p>No transactions found.</p>
        </div>
    {:else}
        <ul>
            {#each transactions as txn}
                <TransactionItem transaction={txn} />
            {/each}
        </ul>
    {/if}
</div>
