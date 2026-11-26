<script lang="ts">
	import FullPageLayover from '$lib/components/ui/layover/FullPageLayover.svelte';
	import Button from '$lib/components/ui/button/button.svelte';
	import Spinner from '$lib/components/ui/spinner/spinner.svelte';
	import TagList from '../tags/TagList.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import { fade } from 'svelte/transition';
	import { formatAmountString } from '$lib/utils/formatting';
	import {
		INCOME_CATEGORIES,
		EXPENSE_CATEGORIES,
		formatCategoryLabel
	} from '$lib/category-tag-dictionary';
	import type { Evaluation, ScoreEntry, Tier } from '$lib/types/AutoCat';

	import { createQueue } from './categorizationQueue.svelte';
	import AutoCatCard from './AutoCatCard.svelte';

	let { pendingCount = 0, onClose }: { pendingCount?: number; onClose?: () => void } = $props();

	const handleOpenChange = (open: boolean) => (open ? handleStart() : onClose?.());
	const queue = createQueue();

	let selectedTags: string[] = $state([]);
	let selectedCategory: string = $state('');

	let isIncome = $derived(queue.items.length > 0 && queue.items[0].amount > 0);
	let availableCategories = $derived(isIncome ? INCOME_CATEGORIES : EXPENSE_CATEGORIES);

	let totalProcessed = $derived(queue.done);
	let autoCategorized = $derived(queue.total_auto_categorized);
	let manualCategorized = $derived(totalProcessed - autoCategorized);
	let skipped = $derived(queue.total_skipped);
	let totalInQueue = $derived(queue.total_in_queue || pendingCount);

	let scores: ScoreEntry[] = $state([]);

	const tierDot: Record<Tier, string> = {
		auto: 'bg-progress-auto',
		review: 'bg-progress-reviewed',
		none: 'bg-muted-foreground/40'
	};

	const handleNext = (suggestions: Evaluation | null) => {
		if (suggestions) {
			selectedTags = [...new Set([...suggestions.auto_tags, ...suggestions.review_tags])];
			selectedCategory =
				queue.items[0]?.category || suggestions.auto_category || suggestions.review_category || '';
			scores = suggestions.scores;
		}
	};

	const handleStart = async () => handleNext(await queue.start());
	const handleSave = async () => handleNext(await queue.save(selectedTags, selectedCategory));
	const handleSkip = async () => handleNext(await queue.skip());
</script>

<FullPageLayover onOpenChange={handleOpenChange}>
	{#snippet trigger({ props })}
		<AutoCatCard missing={pendingCount} triggerProps={props} />
	{/snippet}
	{#snippet header()}
		<h2>Sorting Your Transactions</h2>
	{/snippet}
	{#snippet body()}
		<p class="text-muted-foreground pb-4">
			Categories and tags are being added to your transactions automatically after the model learned
			enough. If something isn't clear, it will ask you to take a quick look.
		</p>
		<div class="space-y-3" in:fade>
			<div class="flex justify-between items-end text-sm">
				<span class="text-base text-muted-foreground">Progress</span>
				<span class="text-base text-muted-foreground tabular-nums"
					>{totalProcessed} of {totalInQueue} done</span
				>
			</div>

			<!-- Segmented Progress Bar -->
			<div class="h-3 w-full bg-progress-track overflow-hidden rounded-full flex">
				<!-- Automatic -->
				<div
					class="bg-progress-auto h-full transition-all duration-500 ease-out"
					style="width: {totalInQueue ? (autoCategorized / totalInQueue) * 100 : 0}%"
				></div>
				<!-- Reviewed -->
				<div
					class="bg-progress-reviewed h-full transition-all duration-500 ease-out"
					style="width: {totalInQueue ? (manualCategorized / totalInQueue) * 100 : 0}%"
				></div>
				<!-- Skipped -->
				<div
					class="bg-muted-foreground h-full transition-all duration-500 ease-out"
					style="width: {totalInQueue ? (skipped / totalInQueue) * 100 : 0}%"
				></div>
			</div>

			<!-- Legend -->
			<div class="flex gap-4 text-sm text-muted-foreground pt-1">
				<div class="flex items-center gap-1.5">
					<span class="w-2.5 h-2.5 rounded-full bg-progress-auto"></span>
					Auto · {autoCategorized}
				</div>
				<div class="flex items-center gap-1.5">
					<span class="w-2.5 h-2.5 rounded-full bg-progress-reviewed"></span>
					Reviewed by you · {manualCategorized}
				</div>
				<div class="flex items-center gap-1.5">
					<span class="w-2.5 h-2.5 rounded-full bg-muted-foreground"></span>
					Skipped · {skipped}
				</div>
			</div>

			<!-- Dynamic Content Area -->
			<div class="relative flex-1 mt-5">
				{#if queue.status === 'analyzing'}
					<div class="flex flex-row fade-in">
						<Spinner class="mt-1 mr-2 text-muted-foreground" />
						<p class="text-muted-foreground text-md">Sorting your transactions...</p>
					</div>
				{/if}

				{#if queue.status === 'reviewing' && queue.items.length > 0}
					<div
						class="absolute inset-0 space-y-8 bg-background"
						in:fade={{ delay: 200, duration: 300 }}
						out:fade={{ duration: 200 }}
					>
						<Card>
							<div class="flex justify-between items-start">
								<div class="overflow-hidden">
									{#if queue.items[0].amount > 0}
										<h4 class="font-medium text-md wrap-break-word">
											{queue.items[0].payer}
										</h4>
									{:else}
										<h4 class="font-medium text-md wrap-break-word">
											{queue.items[0].payee}
										</h4>
									{/if}
									<em class="text-muted-foreground tabular-nums text-sm mt-1">
										{queue.items[0].booking_date}
									</em>
								</div>
								<div class="text-right whitespace-nowrap">
									<p class="font-mono text-md">
										{formatAmountString(queue.items[0].amount)}
									</p>
								</div>
							</div>
							<p class="pt-2 text-muted-foreground leading-relaxed text-md">
								{queue.items[0].purpose}
							</p>
						</Card>
						{#if scores.length > 0}
							<div
								class="mt-4 flex flex-wrap gap-x-4 gap-y-1 border-t border-border pt-3 font-mono text-xs text-muted-foreground tabular-nums"
							>
								<p>Reason (0 is best):</p>
								{#each scores as s}
									<span class="flex items-center gap-1.5" title="{s.kind} · {s.tier}">
										<span class="size-2 rounded-full {tierDot[s.tier]}"></span>
										{s.label}
										<span class="text-foreground">{s.distance.toFixed(3)}</span>
									</span>
								{/each}
							</div>
						{/if}

						<!-- Form -->
						<div>
							<div class="pb-4">
								<h3>Category <span class="text-destructive">*</span></h3>
								<select
									bind:value={selectedCategory}
									class="w-full rounded-base border border-border bg-popover px-3 py-2 text-sm cursor-pointer"
								>
									<option value="" disabled>Select a category...</option>
									{#each availableCategories as category}
										<option value={category}>{formatCategoryLabel(category)}</option>
									{/each}
								</select>
							</div>
							<div class="pb-4">
								<h3>Tags</h3>
								<TagList bind:tags={selectedTags} editable={true} />
							</div>
						</div>

						<div class="flex gap-4 justify-end pb-24">
							<Button variant="outline" onclick={handleSkip}>Skip</Button>
							<Button disabled={!selectedCategory} onclick={handleSave}>Save & Continue</Button>
						</div>
					</div>
				{/if}

				{#if queue.status === 'error'}
					<div class="flex flex-row fade-in">
						<p class="text-destructive text-md">Failed to save the category.</p>
					</div>
				{/if}
			</div>
		</div>
	{/snippet}
</FullPageLayover>
