<script lang="ts">
  import Button from "$lib/components/ui/button/button.svelte";
  import Progress from "$lib/components/ui/progress/progress.svelte";

  const AUTO_TAG_THRESHOLD = 0.15;
  const UNCERTAIN_THRESHOLD = 0.4;

  let queue: Transaction[] = $state([]);
  let done: number = $state(0);
  let current_status: string = $state("idle"); // state machine -> idle, analyzing, reviewing, finished, error
  let suggested_tags: SuggestedTag[] = $state([]);
  let selected_tags: string[] = $state([]);

  // Fetch initial data and assign to queue
  const start_tagging_loop = async () => {
    const response = await fetch(`/api/transactions/untagged`);
    let data = await response.json();
    queue = data.data;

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

<p>
  Let the App auto tag your transactions. For every transactions where it is
  unsure you will be asked.
</p>
<Button onclick={start_tagging_loop}>✨ Auto-Tag Transactions</Button>

<Progress value={done} max={queue.length} />
