<script lang="ts">
  import type { WidgetData } from "$lib/types/Widget";
  import Widget from "./Widget.svelte";

  let {
    widgets = [],
    className = "",
  }: {
    widgets: WidgetData[];
    className?: string;
  } = $props();
</script>

{#if widgets.length > 0}
  <div class="grid {className} gap-4">
    {#each widgets as widget (widget.id)}
      <Widget {...widget} />
    {/each}
  </div>
{/if}
