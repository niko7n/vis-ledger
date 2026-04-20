<script lang="ts">
    import Card from "../card/Card.svelte";

    let { children } = $props();
</script>

<Card>
    <ul class="flex flex-col">
        {@render children()}
    </ul>
</Card>
