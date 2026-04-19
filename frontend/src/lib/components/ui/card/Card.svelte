<script lang="ts">
    let { children } = $props();
</script>

<div class="bg-card rounded-md p-2">
    {@render children()}
</div>
