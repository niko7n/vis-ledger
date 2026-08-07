<script lang="ts">
  import { Plot, Cell, formatMonth } from "svelteplot";
  import { formatAmount } from "$lib/utils/formatting";

  let { data = [] }: { data: Transaction[] } = $props();

  let plotData = $derived(() => {
    const dailyTotals = new Map();

    const startDate = new Date(data[0].booking_date.split("T")[0]);
    const oneYearAgo = new Date(startDate);
    oneYearAgo.setDate(startDate.getDate() - 365);
    oneYearAgo.setHours(0, 0, 0, 0);

    for (const tx of data) {
      const dateString = tx.booking_date.split("T")[0];
      const txDate = new Date(dateString);

      if (txDate >= oneYearAgo) {
        const current = dailyTotals.get(dateString) || 0;
        dailyTotals.set(dateString, current + tx.amount);
      }
    }

    return Array.from(dailyTotals, ([date, amount]) => {
      const d = new Date(date);

      // Calculate which week column this day belongs to (0 to ~52)
      const diffTime = d.getTime() - oneYearAgo.getTime();
      const weekOffset = Math.floor(diffTime / (1000 * 60 * 60 * 24 * 7));

      return {
        date: d,
        amount,
        weekOffset,
        dayOfWeek: d.getUTCDay(),
      };
    });
  });

  // TODO: Change color scheme and change the view and bins settings
</script>

<div class="w-full overflow-x-auto no-scrollbar">
  <Plot
    x={{
      type: "band",
      axis: false,
    }}
    y={{
      type: "band",
      tickFormat: (d: any) =>
        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][d as number],
    }}
    color={{
      scheme: "orrd",
      type: "threshold",
      domain: [-10000, -5000, 0, 5000, 10000],
      legend: true,
    }}
  >
    <Cell
      data={plotData()}
      x={(d) => d.weekOffset}
      y={(d) => d.dayOfWeek}
      fill="amount"
      inset={1}
      onclick={() => console.log("hi")}
    />
  </Plot>
</div>
