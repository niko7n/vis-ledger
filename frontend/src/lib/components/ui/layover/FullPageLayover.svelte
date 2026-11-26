<script lang="ts">
	import { Dialog as DialogPrimitive } from 'bits-ui';
	import { cn } from '$lib/utils.js';
	import Button from '../button/button.svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Cancel01Icon } from '@hugeicons/core-free-icons';
	import type { Snippet } from 'svelte';

	let {
		open = $bindable(false),
		onOpenChange,
		trigger,
		header,
		body,
		footer,
		class: className = ''
	}: {
		open?: boolean;
		onOpenChange?: (open: boolean) => void;
		trigger?: Snippet<[{ props: Record<string, unknown> }]>;
		header?: Snippet;
		body?: Snippet;
		footer?: Snippet;
		class?: string;
	} = $props();

	const content = 'mx-auto w-full max-w-3xl px-4';
</script>

<DialogPrimitive.Root bind:open {onOpenChange}>
	{#if trigger}
		<DialogPrimitive.Trigger>
			{#snippet child({ props })}{@render trigger({ props })}{/snippet}
		</DialogPrimitive.Trigger>
	{/if}

	<DialogPrimitive.Portal>
		<DialogPrimitive.Content
			class={cn(
				'fixed inset-0 z-100 flex flex-col overflow-hidden bg-background outline-none duration-200',
				'data-open:animate-in data-open:fade-in data-open:slide-in-from-bottom-4',
				'data-closed:animate-out data-closed:fade-out data-closed:slide-out-to-bottom-4',
				className
			)}
		>
			<div
				class="flex shrink-0 justify-start px-3 pt-[calc(0.75rem+env(safe-area-inset-top))] pb-2"
			>
				<DialogPrimitive.Close>
					{#snippet child({ props })}
						<Button variant="ghost" size="icon" {...props}>
							<HugeiconsIcon icon={Cancel01Icon} strokeWidth={2} />
							<span class="sr-only">Close</span>
						</Button>
					{/snippet}
				</DialogPrimitive.Close>
			</div>

			{#if header}
				<div class="shrink-0 pb-3"><div class={content}>{@render header()}</div></div>
			{/if}

			<div class="touch-scroll flex-1 overflow-y-auto">
				<div class={content}>{@render body?.()}</div>
			</div>

			{#if footer}
				<footer
					class="shrink-0 border-t border-border bg-popover px-4 py-4 pb-[calc(1rem+env(safe-area-inset-bottom))]"
				>
					<div class={content}>{@render footer()}</div>
				</footer>
			{/if}
		</DialogPrimitive.Content>
	</DialogPrimitive.Portal>
</DialogPrimitive.Root>
