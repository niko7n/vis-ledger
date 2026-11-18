<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		title,
		description,
		children,
		className = ''
	}: {
		title?: string;
		description?: string | Snippet;
		children?: Snippet;
		className?: string;
	} = $props();
</script>

<section class="py-5 first-of-type:pt-0 border-b border-border last:border-0 {className}">
	{#if title}
		<h2>{title}</h2>
	{/if}
	{#if description}
		<div class="text-muted-foreground pb-2">
			{#if typeof description === 'string'}
				{description}
			{:else}
				{@render description()}
			{/if}
		</div>
	{/if}
	<div class="mt-2">
		{#if children}
			{@render children()}
		{/if}
	</div>
</section>
