<script lang="ts">
  import Button from "$lib/components/ui/button/button.svelte";
  import Card from "$lib/components/ui/card/Card.svelte";
  import Progress from "$lib/components/ui/progress/progress.svelte";
  import { formatAmount } from "$lib/utils/formatting";
  import TagList from "../tags/TagList.svelte";

  const AUTO_TAG_THRESHOLD = 0.15;
  const UNCERTAIN_THRESHOLD = 0.4;

  let queue: Transaction[] = $state([]);
  let done: number = $state(0);
  let total_in_queue: number = $state(0);
  let current_status: string = $state("idle"); // state machine -> idle, analyzing, reviewing, finished, error
  let suggested_tags: SuggestedTag[] = $state([]);
  let selected_tags: string[] = $state([]);
  let total_auto_tagged: number = $state(0);

  // Fetch initial data and assign to queue
  const start_tagging_loop = async () => {
    const response = await fetch(`/api/transactions/untagged`);
    let data = await response.json();
    queue = data.data;
    done = 0;
    total_in_queue = queue.length;

    process();
  };

  const process = async () => {
    if (queue.length === 0) {
      current_status = "finished";
      return;
    }

    current_status = "analyzing";
    let tx: Transaction = queue[0];

    const res = await fetch(`/api/transactions/${tx.id}/similar-tags`);
    suggested_tags = await res.json();

    let auto_tags: string[] = [];
    let review_tags: string[] = [];

    // check each suggested tag against the thresholds
    for (const suggestion of suggested_tags) {
      if (suggestion.distance < AUTO_TAG_THRESHOLD) {
        auto_tags.push(suggestion.tag);
        total_auto_tagged += 1;
      } else if (suggestion.distance < UNCERTAIN_THRESHOLD) {
        review_tags.push(suggestion.tag);
      }
    }

    if (review_tags.length > 0 || auto_tags.length === 0) {
      // TODO: Halt for review. Pre-fill the ui withall valid guesses using the spread opertor (...)
      selected_tags = [...auto_tags, ...review_tags];
      current_status = "reviewing";
    } else {
      await save_and_continue(auto_tags);
    }
  };

  const save_and_continue = async (tags: string[]) => {
    current_status = "analyzing";
    try {
      const payload = { tags: tags };

      let res = await fetch(`/api/transactions/${queue[0].id}/tags`, {
        method: "PUT",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });

      if (!res.ok) throw new Error("Backend save failed");

      done += 1;
      queue.shift();
      process();
    } catch (err) {
      console.error(err);
      // TODO: Flip the state so the UI can show an error card and a "Retry" button
      current_status = "error";
    }
  };
</script>

{#if current_status === "idle"}
  <div class="space-y-4">
    <p class="text-muted-foreground">
      Let the App auto tag your transactions. For every transaction where it is
      unsure, you will be asked to review it.
    </p>
    <Button onclick={start_tagging_loop}>✨ Auto-Tag Transactions</Button>
  </div>
{/if}

{#if current_status !== "idle"}
  <div class="space-y-2">
    <p>Auto-Tagged: {total_auto_tagged}</p>
    <Progress value={done} max={total_in_queue} />
    <div class="flex justify-between text-xs text-muted-foreground">
      <span>Status: {current_status}</span>
      <span>{done} / {total_in_queue} completed</span>
    </div>
  </div>
{/if}

{#if (current_status === "reviewing" || current_status === "analyzing") && queue.length > 0}
  <Card>
    <div class="space-y-2">
      <div>
        <div class="flex justify-between items-start mb-2">
          <div class="overflow-hidden pr-2">
            <p class="truncate font-medium text-lg">{queue[0].payee}</p>
            <p class="text-xs text-muted-foreground">{queue[0].booking_date}</p>
          </div>
          <div class="text-right whitespace-nowrap">
            <p class="font-mono text-lg font-semibold">
              {formatAmount(queue[0].amount)}
            </p>
          </div>
        </div>
        <p class="text-sm text-muted-foreground leading-snug">
          {queue[0].purpose}
        </p>
      </div>
      <!-- Tags -->
      <h3>Tags</h3>
      <TagList bind:tags={selected_tags} editable={true} />
    </div>

    <div class="flex gap-2 justify-end mt-4">
      <Button
        disabled={current_status === "analyzing"}
        variant="outline"
        onclick={() => {
          queue.shift();
          process();
        }}
      >
        Skip
      </Button>
      <Button
        disabled={current_status === "analyzing"}
        onclick={() => save_and_continue(selected_tags)}
      >
        Save & Continue
      </Button>
    </div>
  </Card>
{/if}
