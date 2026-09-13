<script lang="ts">
  import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
  import Section from "$lib/components/ui/section/Section.svelte";
  import WidgetGrid from "$lib/components/ui/widget/WidgetGrid.svelte";
  import { WidgetRegistry } from "$lib/registry/Widgets";

  let { data } = $props();

  let widgets = $derived([
    {
      id: "yearly-heatmap-income",
      title: "Yearly Income Activity",
      description:
        "Your income over the last 365 days from your most recent transaction.",
      VisComponent: WidgetRegistry["cal-heatmap"].component,
      data: WidgetRegistry["cal-heatmap"].transformer(data.transactions, false),
    },
    {
      id: "yearly-heatmap-expense",
      title: "Yearly Expense Activity",
      description:
        "Your expenses over the last 365 days from your most recent transaction.",
      VisComponent: WidgetRegistry["cal-heatmap"].component,
      data: WidgetRegistry["cal-heatmap"].transformer(data.transactions, true),
    },
    {
      id: "stacked-transactions",
      title: "Stacked Transactions",
      description:
        "The transaction amounts grouped by their assigned tags over time.",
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
    {
      id: "waterfall-all-time",
      title: "All-Time Waterfall",
      description:
        "Aggregated income and expenses across all available transaction data.",
      VisComponent: WidgetRegistry["month-waterfall"].component,
      data: WidgetRegistry["month-waterfall"].transformer(data.transactions),
    },
  ]);
</script>

<PageTitle>Overview</PageTitle>
{#if data.transactions.length === 0}
  <p>No Transactions found.</p>
{:else}
  <Section
    title="Current Status"
    description="This is your financial situation over the last 365 days from your latest transaction. "
  >
    <WidgetGrid {widgets} />
  </Section>
{/if}
