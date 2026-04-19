<script lang="ts">
    import Card from "../card/Card.svelte";

    let { children } = $props();
</script>

<Card>
    <div class="flex flex-col">
        {@render children()}
    </div>
</Card>
