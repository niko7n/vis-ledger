<script lang="ts">
  import * as Drawer from "$lib/components/ui/drawer/index.js";
  import Separator from "$lib/components/ui/separator/separator.svelte";
  import TagList from "../tags/TagList.svelte";
  import TransactionDetail from "./TransactionDetail.svelte";
  import { formatAmountString } from "$lib/utils/formatting";

  interface Props {
    transaction: Transaction;
  }

  let { transaction = $bindable() }: Props = $props();
</script>

<li class="group relative flex flex-col">
  <Drawer.Root>
    <Drawer.Trigger>
      <div class="grid grid-cols-8 min-h-18 items-center gap-2">
        <!-- Left: ID -->
        <div class="text-left align-top col-span-1">
          <p class="font-mono text-sm text-muted-foreground">
            {transaction.id}
          </p>
        </div>

        <!-- Center: Payee + Date -->
        <div class="text-left col-span-3">
          {#if transaction.amount > 0}
            <p class="truncate font-medium">
              {transaction.payer}
            </p>
          {:else}
            <p class="truncate font-medium">
              {transaction.payee}
            </p>
          {/if}
          <p class="text-sm text-muted-foreground">
            {transaction.booking_date}
          </p>
        </div>

        <!-- Right: Label + Amount -->
        <div class="text-right col-span-4">
          <TagList tags={transaction.tags} multiline={false} />
          <p class="font-mono">
            {formatAmountString(transaction.amount)}
          </p>
        </div>
      </div>

      <Separator class="group-last:hidden" />
    </Drawer.Trigger>
    <TransactionDetail
      {transaction}
      onUpdate={(updated) => {
        transaction = updated;
      }}
    />
  </Drawer.Root>
</li>
