<script lang="ts">
	import { PERIODS, patternUrl } from './periods';

	let { uid }: { uid: string } = $props();
</script>

<div class="flex justify-end">
	<!-- same width and left margin as the plot, so each label sits over its bar -->
	<div class="grid w-50 grid-cols-3 py-1.5 text-[11px] text-muted-foreground">
		{#each PERIODS as p (p.key)}
			{@const fill = patternUrl(uid, p.pattern)}
			<span class="flex items-center justify-center gap-1">
				<svg width="10" height="10" aria-hidden="true">
					<rect width="10" height="10" rx="2" fill="currentColor" />
					{#if fill}<rect width="10" height="10" rx="2" {fill} />{/if}
				</svg>
				{p.key}
			</span>
		{/each}
	</div>
</div>
