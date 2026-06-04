<script lang="ts">
    let { children } = $props();
</script>

<div class="text-xs text-muted-foreground bg-muted px-2 py-0.25 border rounded-full shrink-0 whitespace-nowrap">
  {@render children?.()}
</div>
