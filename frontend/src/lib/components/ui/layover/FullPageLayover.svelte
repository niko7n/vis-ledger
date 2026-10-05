<script lang="ts">
	import { cn } from '$lib/utils.js';
	import Button from '../button/button.svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Cancel01Icon } from '@hugeicons/core-free-icons';
	import type { Snippet } from 'svelte';

	let {
		open = $bindable(false),
		trigger,
		header,
		body,
		footer,
		class: className = ''
	}: {
		open?: boolean;
		trigger?: Snippet;
		header?: Snippet;
		body?: Snippet;
		footer?: Snippet;
		class?: string;
	} = $props();

	const close = () => {
		open = false;
	};

	const content = 'mx-auto w-full max-w-3xl px-4';
</script>

<!-- Trigger -->
{#if trigger}
	<div class="inline-block" onclick={() => (open = true)}>
		{@render trigger()}
	</div>
{/if}

{#if open}
	<div
		class={cn(
			'fixed inset-0 z-80 mt-5 flex h-dvh w-full flex-col overflow-hidden bg-background animate-in fade-in slide-in-from-bottom-4 duration-200',
			className
		)}
	>
		<!-- Close button -->
		<div class="flex shrink-0 justify-start px-3 pt-[calc(0.75rem+env(safe-area-inset-top))] pb-2">
			<Button variant="ghost" size="icon" onclick={close}>
				<HugeiconsIcon icon={Cancel01Icon} strokeWidth={2} />
				<span class="sr-only">Close</span>
			</Button>
		</div>

		{#if header}
			<div class="shrink-0 pb-3">
				<div class={content}>
					{@render header()}
				</div>
			</div>
		{/if}

		<!-- Body (Scrollable area) -->
		<main class="touch-scroll flex-1 overflow-y-auto">
			<div class={content}>
				{#if body}{@render body()}{/if}
			</div>
		</main>

		<!-- Footer (Full width background bar -->
		{#if footer}
			<footer
				class="shrink-0 border-t border-border bg-popover px-4 py-4 pb-[calc(1rem+env(safe-area-inset-bottom))]"
			>
				<div class={content}>
					{@render footer()}
				</div>
			</footer>
		{/if}
	</div>
{/if}
