<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Folder01Icon } from '@hugeicons/core-free-icons';
	import { getCategoryColor, formatCategoryLabel } from '$lib/category-tag-dictionary';

	interface Props {
		category?: string;
	}

	let { category = $bindable() }: Props = $props();
</script>

{#if category}
	<span
		class="inline-flex items-center gap-1 rounded-md border border-border px-2 py-1 text-[10px] font-semibold text-muted-foreground uppercase tracking-wider mb-1 w-fit"
		style="color: {getCategoryColor(category)}; border-color: {getCategoryColor(category)}"
	>
		<HugeiconsIcon icon={Folder01Icon} class="size-3" style="color: {getCategoryColor(category)}" />
		{formatCategoryLabel(category)}
	</span>
{/if}
