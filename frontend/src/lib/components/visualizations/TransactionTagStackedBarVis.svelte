<script lang="ts">
  import type { TransactionTagStagedBarDatum } from "$lib/types/Visualizations";
  import { Plot, BarY } from "svelteplot";

  let { data = [] }: { data: TransactionTagStagedBarDatum[] } = $props();

  // TODO: Add Interaction
</script>

<div class="w-full overflow-x-auto overflow-y-hidden">
  <Plot
    x={{ type: "band", grid: true }}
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
    />
  </Plot>
</div>
