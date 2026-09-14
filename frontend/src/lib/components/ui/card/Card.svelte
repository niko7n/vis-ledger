<script lang="ts">
  let { children, class: className = "" } = $props();
</script>

<div class="bg-card rounded-base p-2 border-border border {className}">
  {@render children()}
</div>
