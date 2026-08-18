<script lang="ts">
  import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
  import Section from "$lib/components/ui/section/Section.svelte";
  import WidgetGrid from "$lib/components/ui/widget/WidgetGrid.svelte";
  import { WidgetRegistry } from "$lib/registry/Widgets";

  let { data } = $props();

  let widgets = $derived([
    {
      id: "yearly-heatmap",
      title: "Yearly Activity",
      description: "Net cash flow over the last 365 days",
      VisComponent: WidgetRegistry["cal-heatmap"].component,
      data: WidgetRegistry["cal-heatmap"].transformer(data.transactions, false),
      className: "col-span-full",
    },
    {
      id: "test",
      title: "Test Stacked Bars",
      VisComponent: WidgetRegistry["stacked-bars"].component,
      data: WidgetRegistry["stacked-bars"].transformer(data.transactions, true),
    },
    {
      id: "test-2",
      title: "Test Stacked Bars",
      VisComponent: WidgetRegistry["stacked-bars"].component,
      data: WidgetRegistry["stacked-bars"].transformer(
        data.transactions.slice(40, 80),
        true,
      ),
    },
  ]);
</script>

<PageTitle>Overview</PageTitle>
<Section
  title="Current Status"
  description="This is your financial situation over the last 365 days from your latest transaction. "
>
  <WidgetGrid {widgets} />
</Section>
