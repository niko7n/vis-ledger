<script lang="ts">
  import { Plot, Cell } from "svelteplot";
  import type { CalHeatmapDatum } from "$lib/types/Visualizations";
  import Card from "../ui/card/Card.svelte";
  import { formatAmountString } from "$lib/utils/formatting";

  let { data = [] }: { data: CalHeatmapDatum[] } = $props();

  let selectedData = $state<any>(null);

  // Find color scheme
  let colorVariant = $derived.by(() => {
    const firstNonZero = data.find((d) => d.amount !== 0);
    return firstNonZero && firstNonZero.amount > 0 ? "Greens" : "Reds";
  });

  let weekDomain = $derived.by(() => {
    const maxWeek = data.reduce((max, d) => Math.max(max, d.weekOffset), 52);
    return Array.from({ length: maxWeek + 1 }, (_, i) => i);
  });

  // Find starting week of each month
  let monthTicks = $derived.by(() => {
    const sorted = [...data].sort(
      (a, b) => a.date.getTime() - b.date.getTime(),
    );
    const ticks: number[] = [];

    let currentMonth = -1;
    let lastWeek = -1;

    for (const d of sorted) {
      const month = d.date.getMonth();

      if (month !== currentMonth) {
        if (d.weekOffset !== lastWeek) {
          ticks.push(d.weekOffset);
          lastWeek = d.weekOffset;
        }
        currentMonth = month;
      }
    }

    return ticks;
  });

  // Print short month name for y-axis
  const formatMonth = (weekOffset: any) => {
    const datum = data.find((d) => d.weekOffset === weekOffset);
    return datum
      ? datum.date.toLocaleString("default", { month: "short" })
      : "";
  };

  const handleCellClick = (event: Event, datum: CalHeatmapDatum) => {
    event.stopPropagation();

    if (selectedData?.date.getTime() === datum.date.getTime()) {
      selectedData = null;
    } else {
      selectedData = datum;
    }
  };
</script>

<div
  class="w-full overflow-x-auto overflow-y-hidden"
  style="touch-action: pan-x pan-y;"
>
  <div class="min-w-[800px]">
    <Plot
      width={800}
      height={130}
      x={{
        type: "band",
        axis: "top",
        domain: weekDomain,
        ticks: monthTicks,
        tickFormat: formatMonth,
      }}
      y={{
        type: "band",
        axis: "left",
        domain: [0, 1, 2, 3, 4, 5, 6],
        tickFormat: (d: any) =>
          ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][d as number],
      }}
      color={{
        scheme: colorVariant,
        type: "threshold",
        domain: [30, 60, 200, 1000],
        legend: true,
      }}
    >
      <Cell
        {data}
        x={(d) => d.weekOffset}
        y={(d) => d.dayOfWeek}
        fill={(d) => Math.abs(d.amount / 100)}
        stroke={(d) =>
          selectedData?.date.getTime() === d.date.getTime()
            ? "var(--primary)"
            : "transparent"}
        strokeWidth={(d) =>
          selectedData?.date.getTime() === d.date.getTime() ? 5 : 0}
        inset={0.2}
        onclick={handleCellClick}
      />
    </Plot>
  </div>
</div>

{#if selectedData}
  <Card class="mt-5">
    <p class="font-bold">
      {selectedData.date.toLocaleDateString()}
    </p>
    <p>
      {selectedData.amount > 0 ? "Income" : "Expense"}:
      {formatAmountString(Math.abs(selectedData.amount))}
    </p>
  </Card>
{/if}
