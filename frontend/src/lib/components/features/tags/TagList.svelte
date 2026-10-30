<script lang="ts">
	import { onMount } from 'svelte';
	import Tag from './Tag.svelte';
	import Button from '$lib/components/ui/button/button.svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Cancel01Icon } from '@hugeicons/core-free-icons';

	interface Props {
		tags?: string[];
		editable?: boolean;
		multiline?: boolean;
	}

	let { tags = $bindable([]), editable = false, multiline = true }: Props = $props();
	let newTagValue = $state('');
	let knownTags = $state<string[]>([]);

	// Unique per instance, since several TagLists can be on one page
	const uid = $props.id();
	let suggestions = $derived(knownTags.filter((t) => !tags.includes(t)));

	onMount(async () => {
		if (!editable) return;

		try {
			const res = await fetch('/api/tags');
			if (!res.ok) return;
			const result: { name: string; usage: number }[] = await res.json();
			knownTags = result.map((t) => t.name);
		} catch {
			/* optional */
		}
	});

	const removeTag = (tagToRemove: string) => {
		tags = tags.filter((t) => t !== tagToRemove);
	};

	const addTag = () => {
		const trimmed = newTagValue.trim().toLowerCase();
		if (trimmed && !tags.includes(trimmed)) {
			tags = [...tags, trimmed];
			newTagValue = '';
		}
	};
</script>

{#if tags.length > 0}
	<div
		class="relative flex w-full overflow-hidden {multiline
			? ''
			: 'mask-[linear-gradient(to_right,black_85%,transparent)]'}"
	>
		<div class="flex items-start gap-1.5 {multiline ? 'flex-wrap' : 'flex-nowrap'}">
			{#each tags as tag}
				{#if editable}
					<Tag onclick={() => removeTag(tag)}>
						<span class="flex items-center gap-1 cursor-pointer">
							{tag}
							<HugeiconsIcon icon={Cancel01Icon} class="size-3" />
						</span>
					</Tag>
				{:else}
					<Tag>{tag}</Tag>
				{/if}
			{/each}
		</div>
	</div>
{/if}

{#if editable}
	<div class="flex flex-col gap-2 pt-3">
		<label for="newTag-{uid}"><h3 style="padding: 0">Add a new tag</h3></label>
		<input
			id="newTag-{uid}"
			name="newTag"
			type="text"
			list="tag-suggestions-{uid}"
			autocomplete="off"
			placeholder="Add a new tag"
			bind:value={newTagValue}
			onkeydown={(e) => e.key === 'Enter' && addTag()}
			required
			class="w-full rounded-base border bg-popover cursor-pointer"
		/>
		<datalist id="tag-suggestions-{uid}">
			{#each suggestions as tag}
				<option value={tag}></option>
			{/each}
		</datalist>
		<Button onclick={addTag}>Add Tag</Button>
	</div>
{/if}
