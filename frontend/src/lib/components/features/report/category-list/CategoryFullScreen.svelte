<script lang="ts">
	import type { CategoryBreakdown } from '$lib/types/Report';

	let { item }: { item: CategoryBreakdown } = $props();
</script>

<!-- TODO: detail content, similar to the category page -->
<p class="text-sm text-muted-foreground">{item.category ?? 'Uncategorized'}</p>
