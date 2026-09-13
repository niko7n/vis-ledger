<script lang="ts">
  import Button from "$lib/components/ui/button/button.svelte";
  import Card from "$lib/components/ui/card/Card.svelte";
  import Progress from "$lib/components/ui/progress/progress.svelte";
  import Skeleton from "$lib/components/ui/skeleton/skeleton.svelte";
  import TagList from "../tags/TagList.svelte";

  import { formatAmountString } from "$lib/utils/formatting";
  import {
    incomeCategories,
    expenseCategories,
  } from "$lib/category-tag-dictionary";
  import { createQueue } from "./categorizationQueue.svelte";

  const queue = createQueue();

  let selected_tags: string[] = $state([]);
  let selected_category: string = $state("");

  let isIncome = $derived(queue.items.length > 0 && queue.items[0].amount > 0);
  let availableCategories = $derived(
    isIncome ? incomeCategories : expenseCategories,
  );

  const handleNext = (
    suggestions: {
      auto_tags: string[];
      review_tags: string[];
      category: string;
    } | null,
  ) => {
    if (suggestions) {
      selected_tags = [
        ...new Set([...suggestions.auto_tags, ...suggestions.review_tags]),
      ];
      selected_category = suggestions.category;
    }
  };

  const handleStart = async () => handleNext(await queue.start());
  const handleSave = async () =>
    handleNext(await queue.save(selected_tags, selected_category));
  const handleSkip = async () => handleNext(await queue.skip());
</script>

{#if queue.status === "idle"}
  <div class="pt-1">
    <Button onclick={handleStart}>✨ Auto-Categorize & Tag</Button>
  </div>
{/if}

{#if queue.status !== "idle"}
  <div class="space-y-2">
    <p>Auto-Processed: {queue.total_auto_categorized}</p>
    <Progress value={queue.done} max={queue.total_in_queue} />
    <div class="flex justify-between text-xs text-muted-foreground">
      <span>Status: {queue.status}</span>
      <span>{queue.done} / {queue.total_in_queue} completed</span>
    </div>
  </div>
{/if}

{#if (queue.status === "reviewing" || queue.status === "analyzing") && queue.items.length > 0}
  <Card>
    <div class="space-y-2">
      {#if queue.status === "analyzing"}
        <!-- Skeleton Loading State -->
        <div class="flex justify-between items-start mb-2">
          <div class="space-y-2 w-full max-w-50">
            <Skeleton class="h-4 w-full" />
            <Skeleton class="h-2 w-2/3" />
          </div>
          <Skeleton class="h-3 w-24" />
        </div>
        <div class="space-y-2 pt-2">
          <Skeleton class="h-4 w-full" />
        </div>

        <h3 class="pt-4 pb-2">Category</h3>
        <Skeleton class="h-8 w-full rounded-md" />

        <h3 class="pt-4 pb-2">Tags</h3>
        <div class="flex gap-2">
          <Skeleton class="h-6 w-20 rounded-md" />
          <Skeleton class="h-6 w-16 rounded-md" />
        </div>
      {:else}
        <div>
          <div class="flex justify-between items-start mb-2">
            <div class="overflow-hidden pr-2">
              {#if queue.items[0].amount > 0}
                <p class="font-medium text-lg wrap-break-word">
                  {queue.items[0].payer}
                </p>
              {:else}
                <p class="font-medium text-lg wrap-break-word">
                  {queue.items[0].payee}
                </p>
              {/if}
              <p class="text-xs text-muted-foreground">
                {queue.items[0].booking_date}
              </p>
            </div>
            <div class="text-right whitespace-nowrap">
              <p class="font-mono text-lg font-semibold">
                {formatAmountString(queue.items[0].amount)}
              </p>
            </div>
          </div>
          <p class="text-sm text-muted-foreground leading-snug">
            {queue.items[0].purpose}
          </p>
        </div>
      {/if}

      <!-- Inputs -->
      <h3 class="pt-2">Category (Required)</h3>
      <select
        bind:value={selected_category}
        class="w-full rounded-base border border-border bg-popover px-3 py-2 text-sm cursor-pointer"
      >
        <option value="" disabled>Select a category...</option>
        {#each availableCategories as category}
          <option value={category}>{category}</option>
        {/each}
      </select>

      <h3 class="pt-4">Tags (Optional)</h3>
      <TagList bind:tags={selected_tags} editable={true} />
    </div>

    <div class="flex gap-2 justify-end mt-4">
      <Button
        disabled={queue.status === "analyzing"}
        variant="outline"
        onclick={handleSkip}
      >
        Skip
      </Button>
      <Button
        disabled={queue.status === "analyzing" || !selected_category}
        onclick={handleSave}
      >
        Save & Continue
      </Button>
    </div>
  </Card>
{/if}
