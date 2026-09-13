<script lang="ts">
  import * as Drawer from "$lib/components/ui/drawer/index.js";
  import Separator from "$lib/components/ui/separator/separator.svelte";
  import TagList from "../tags/TagList.svelte";
  import Category from "../category/Category.svelte";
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
      <div class="grid grid-cols-[auto_1fr_auto] min-h-18 items-center gap-2">
        <!-- Left: ID -->
        <div class="text-left align-top min-w-7">
          <p class="font-mono text-sm text-muted-foreground truncate">
            {transaction.id}
          </p>
        </div>

        <!-- Center: Payee + Date -->
        <div class="text-left overflow-hidden">
          {#if transaction.amount > 0}
            <p class="truncate font-medium">
              {transaction.payer}
            </p>
          {:else}
            <p class="truncate font-medium">
              {transaction.payee}
            </p>
          {/if}
          <div class="inline-flex gap-2">
            <Category category={transaction.category} />
            <TagList tags={transaction.tags} multiline={false} />
          </div>
        </div>

        <!-- Right: Label + Amount -->
        <div class="text-right">
          <p class="font-mono whitespace-nowrap">
            {formatAmountString(transaction.amount)}
          </p>
          <p class="text-sm text-muted-foreground">
            {transaction.booking_date}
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
