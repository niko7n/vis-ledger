<script lang="ts">
  import type { TransactionTagStackedBarDatum } from "$lib/types/Visualizations";
  import { Plot, BarY } from "svelteplot";
  import Card from "../ui/card/Card.svelte";

  let { data = [] }: { data: TransactionTagStackedBarDatum[] } = $props();

  let selectedData = $state<TransactionTagStackedBarDatum | null>(null);
</script>

<div class="w-full overflow-x-auto overflow-y-hidden">
  <Plot
    x={{ type: "band", grid: true, tickRotate: -45 }}
    y={{ axis: "left", grid: true }}
    color={{ legend: true }}
  >
    <BarY
      {data}
      x="timeLabel"
      sort={{ x: "date" }}
      y={(d) => Math.abs(d.amount / 100)}
      fill="tag"
      title={(d) => `${d.tag}: €${Math.abs(d.amount / 100).toFixed(2)}`}
      onclick={(e, d) => (selectedData = d)}
    />
  </Plot>
</div>

{#if selectedData}
  <Card class="mt-4">
    <p><strong>Date:</strong> {selectedData.timeLabel}</p>
    <p><strong>Tag:</strong> {selectedData.tag}</p>
    <p>
      <strong>Amount:</strong> €{Math.abs(selectedData.amount / 100).toFixed(2)}
    </p>
  </Card>
{/if}
