<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    description,
    children,
    className = "",
  }: {
    title?: string;
    description?: string;
    children?: Snippet;
    className?: string;
  } = $props();
</script>

<section
  class="py-5 first-of-type:pt-0 border-b border-border last:border-0 {className}"
>
  {#if title}
    <h2>{title}</h2>
  {/if}
  {#if description}
    <p class="text-muted-foreground pb-2">{description}</p>
  {/if}

  {#if children}
    {@render children()}
  {/if}
</section>
