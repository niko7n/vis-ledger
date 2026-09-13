<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  interface Props extends HTMLAttributes<HTMLElement> {
    children: Snippet;
  }

  let { children, ...rest }: Props = $props();
</script>

<div
  {...rest}
  class="inline-flex items-center rounded-md bg-secondary px-2.5 py-1 text-xs font-semibold text-secondary-foreground {rest.class ||
    ''}"
>
  {@render children()}
</div>
