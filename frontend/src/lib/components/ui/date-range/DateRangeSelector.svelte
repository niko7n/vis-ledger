<script lang="ts">
	import Button, { buttonVariants } from '$lib/components/ui/button/button.svelte';
	import { Delete02Icon } from '@hugeicons/core-free-icons';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import * as Drawer from '$lib/components/ui/drawer/index.js';

	let { startDate = $bindable(''), endDate = $bindable('') } = $props();

	const setLastMonth = () => {
		const now = new Date();
		const firstDay = new Date(now.getFullYear(), now.getMonth() - 1, 1);
		const lastDay = new Date(now.getFullYear(), now.getMonth(), 0);

		const format = (d: Date) =>
			[
				d.getFullYear(),
				String(d.getMonth() + 1).padStart(2, '0'),
				String(d.getDate()).padStart(2, '0')
			].join('-');

		startDate = format(firstDay);
		endDate = format(lastDay);
	};

	const setThisYear = () => {
		const now = new Date();
		startDate = `${now.getFullYear()}-01-01`;
		endDate = `${now.getFullYear()}-12-31`;
	};

	const clearFilter = () => {
		startDate = '';
		endDate = '';
	};
</script>

<div class="flex items-center gap-2 pb-2">
	<Drawer.Root repositionInputs={false}>
		<Drawer.Trigger
			class={buttonVariants({ variant: 'secondary', class: 'cursor-pointer flex-1' })}
		>
			{startDate || endDate ? `${startDate} - ${endDate}` : 'Time Period'}
		</Drawer.Trigger>

		<Drawer.Content>
			<div class="mx-auto w-full max-w-sm">
				<Drawer.Header>
					<Drawer.Title>Select Date Range</Drawer.Title>
					<Drawer.Description>Pick a range or use a quick select period.</Drawer.Description>
				</Drawer.Header>

				<div class="space-y-6 p-5 mx-auto max-w-3xl">
					<div class="grid grid-cols-1 gap-4">
						<div class="space-y-2">
							<label class="text-xs font-bold uppercase text-muted-foreground" for="from"
								>From</label
							>
							<input
								id="from"
								type="date"
								bind:value={startDate}
								class="w-full rounded-base border bg-popover cursor-pointer"
							/>
						</div>
						<div class="space-y-2">
							<label class="text-xs font-bold uppercase text-muted-foreground" for="to">To</label>
							<input
								id="to"
								type="date"
								bind:value={endDate}
								class="w-full rounded-base border bg-popover cursor-pointer"
							/>
						</div>
					</div>

					<div class="space-y-2">
						<p class="text-xs font-bold uppercase text-muted-foreground">Quick Select</p>
						<div class="flex flex-col gap-2">
							<Drawer.Close>
								<Button
									variant="outline"
									class="w-full justify-start cursor-pointer"
									onclick={setLastMonth}
								>
									Last Month
								</Button>
							</Drawer.Close>
							<Drawer.Close>
								<Button
									variant="outline"
									class="w-full justify-start cursor-pointer"
									onclick={setThisYear}
								>
									This Year
								</Button>
							</Drawer.Close>
						</div>
					</div>
				</div>

				<Drawer.Footer>
					<Drawer.Close>
						<Button class="w-full justify-start cursor-pointer">Apply</Button>
					</Drawer.Close>
				</Drawer.Footer>
			</div>
		</Drawer.Content>
	</Drawer.Root>

	{#if startDate || endDate}
		<Button variant="ghost" size="icon" onclick={clearFilter} class="cursor-pointer shrink-0">
			<HugeiconsIcon icon={Delete02Icon} />
			<span class="sr-only">Clear</span>
		</Button>
	{/if}
</div>
