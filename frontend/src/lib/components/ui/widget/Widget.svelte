<script lang="ts">
  import type { WidgetData } from "$lib/types/Widget";

  let {
    title,
    description,
    VisComponent,
    data,
    config = {},
    className = "",
  }: WidgetData = $props();
</script>

<div class="flex flex-col bg-red">
  {#if title || description}
    <div class="p-4 border-b border-slate-100">
      {#if title}
        <h3 class="text-lg font-semibold text-slate-800">{title}</h3>
      {/if}
      {#if description}
        <p class="text-sm text-slate-500 mt-1">{description}</p>
      {/if}
    </div>
  {/if}

  <!-- TODO: Add vis component -->
</div>
