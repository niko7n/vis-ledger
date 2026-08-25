<script lang="ts">
  import { Plot, BarY } from "svelteplot";

  let { data = [] }: { data: any[] } = $props();

  let waterfallData = $derived(
    data.reduce((acc, d, i) => {
      const prevTotal = i === 0 ? 0 : acc[i - 1].y2;

      // Fallback to d.value if d.change is undefined.
      const rawAmount = (d.change ?? d.value) / 100;
      const step =
        d.type === "income" ? Math.abs(rawAmount) : -Math.abs(rawAmount);

      acc.push({
        ...d,
        y1: prevTotal,
        y2: prevTotal + step,
      });
      return acc;
    }, []),
  );
</script>

<Plot
  x={{
    tickFormat: (d) => waterfallData[Number(d)]?.tag ?? "",
    label: false,
    tickRotate: -45,
  }}
  y={{ grid: true }}
>
  <BarY
    data={waterfallData}
    sort={false}
    x={(d, i) => i}
    y1="y1"
    y2="y2"
    fill={(d) => (d.type === "income" ? "var(--positive)" : "var(--negative)")}
  />
</Plot>
