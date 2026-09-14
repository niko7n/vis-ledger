<script lang="ts">
	import { cn } from "$lib/utils.js";
	import Button from "../button/button.svelte";
	import { HugeiconsIcon } from "@hugeicons/svelte";
	import { Cancel01Icon } from "@hugeicons/core-free-icons";
	import type { Snippet } from "svelte";

	let {
		open = $bindable(false),
		trigger,
		header,
		body,
		footer,
		class: className = ""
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
			"fixed inset-0 z-99 flex h-dvh w-full flex-col overflow-hidden bg-background animate-in fade-in slide-in-from-bottom-4 duration-200",
			className
		)}
	>
		<!-- Header-->
		<header
			class="flex shrink-0 items-center gap-3 py-2 pt-[calc(0.75rem+env(safe-area-inset-top))]"
		>
			<div class="mx-auto flex w-full max-w-3xl items-center gap-3">
				<Button variant="ghost" size="icon" onclick={close}>
					<HugeiconsIcon icon={Cancel01Icon} strokeWidth={2} />
					<span class="sr-only">Close</span>
				</Button>
				<div>
					{#if header}{@render header()}{/if}
				</div>
			</div>
		</header>

		<!-- Body (Scrollable area, centered content wrapper) -->
		<main class="touch-scroll flex-1 overflow-y-auto px-3">
			<div class="mx-auto w-full max-w-3xl">
				{#if body}{@render body()}{/if}
			</div>
		</main>

		<!-- Footer (Full width background bar, centered content) -->
		{#if footer}
			<footer
				class="shrink-0 border-t border-border bg-popover px-4 py-4 pb-[calc(1rem+env(safe-area-inset-bottom))]"
			>
				<div class="mx-auto w-full max-w-3xl">
					{@render footer()}
				</div>
			</footer>
		{/if}
	</div>
{/if}
