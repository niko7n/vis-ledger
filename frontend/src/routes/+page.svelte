<script lang="ts">
  import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
  import Section from "$lib/components/ui/section/Section.svelte";
  import WidgetGrid from "$lib/components/ui/widget/WidgetGrid.svelte";
  import HeatmapVis from "$lib/components/visualizations/HeatmapVis.svelte";

  let { data } = $props();

  let widgets = $derived([
    {
      id: "yearly-heatmap",
      title: "Yearly Activity",
      description: "Net cash flow over the last 365 days",
      VisComponent: HeatmapVis,
      data: data.transactions,
      className: "col-span-full",
    },
  ]);
</script>

<PageTitle>Overview</PageTitle>
<Section
  title="Current Status"
  description="This is an overview over your current financial situation."
>
  <WidgetGrid {widgets} />
</Section>
