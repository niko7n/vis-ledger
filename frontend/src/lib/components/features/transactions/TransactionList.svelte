<script lang="ts">
    import { HugeiconsIcon } from "@hugeicons/svelte";
    import TransactionItem from "./TransactionItem.svelte";
    import { InformationCircleIcon } from "@hugeicons/core-free-icons";

    interface Props {
        transactions: Transaction[];
    }

    let { transactions }: Props = $props();
</script>

{#if transactions.length === 0}
    <div class="flex pt-4 items-center gap-3">
        <HugeiconsIcon size={20} icon={InformationCircleIcon} />
        <p>No transactions found.</p>
    </div>
{:else}
    <div class="bg-card rounded-base py-1 px-2">
        <ul>
            {#each transactions as txn}
                <TransactionItem transaction={txn} />
            {/each}
        </ul>
    </div>
{/if}
