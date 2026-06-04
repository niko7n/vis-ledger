<script lang="ts">
    import Separator from "$lib/components/ui/separator/separator.svelte";
    import TagList from "../tags/TagList.svelte";

    interface Props {
        transaction: Transaction;
    }

    let { transaction }: Props = $props();

    function formatAmount(amount?: number): string {
        if (amount == null) return "0,00 €";

        return new Intl.NumberFormat("de-DE", {
            style: "currency",
            currency: "EUR",
        }).format(amount / 100);
    }
</script>

<li class="group relative flex flex-col">
    <div class="grid grid-cols-8 items-center gap-2">
        <!-- Left: ID -->
        <div class="text-left align-top col-span-1">
            <p class="font-mono text-sm text-muted-foreground">{transaction.id}</p>
        </div>

        <!-- Center: Payee + Date -->
        <div class="text-left col-span-3">
            <p class="truncate font-medium">{transaction.payee}</p>
            <p class="text-sm text-muted-foreground">{transaction.booking_date}</p>
        </div>

        <!-- Right: Label + Amount -->
        <div class="text-right col-span-4">
            <TagList tags={transaction.tags}/>
            <p class="font-mono">
                {formatAmount(transaction.amount)}
            </p>
        </div>
    </div>

    <Separator class="group-last:hidden" />
</li>
