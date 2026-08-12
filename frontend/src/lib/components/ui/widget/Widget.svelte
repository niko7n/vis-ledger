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

<div class="flex flex-col max-w-full overflow-x-auto border-border border rounded-base p-2 {className}">
  {#if title || description}
    {#if title}
      <h3>{title}</h3>
    {/if}
    {#if description}
      <p class="text-xs text-muted-foreground">{description}</p>
    {/if}
  {/if}

  <div>
    <!-- Render the dynamic visualization component -->
    <VisComponent {data} {...config} />
  </div>
</div>
