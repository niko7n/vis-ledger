<script lang="ts">
    import { page } from "$app/state";
    import { goto } from "$app/navigation";
    import Button, {
        buttonVariants,
    } from "$lib/components/ui/button/button.svelte";
    import * as Dialog from "$lib/components/ui/dialog/index.js";
    import { Delete02Icon } from "@hugeicons/core-free-icons";
    import { HugeiconsIcon } from "@hugeicons/svelte";
    import * as Drawer from "$lib/components/ui/drawer/index.js";

    let startDate = $state(page.url.searchParams.get("from") || "");
    let endDate = $state(page.url.searchParams.get("to") || "");

    function applyFilters() {
        const query = new URLSearchParams(page.url.searchParams);

        // Update or delete params based on selection
        if (startDate) query.set("from", startDate);
        else query.delete("from");

        if (endDate) query.set("to", endDate);
        else query.delete("to");

        // Reset cursor when filter is changed
        query.delete("cursor");

        goto(`?${query.toString()}`, {
            keepFocus: true,
            noScroll: true,
            replaceState: true,
        });
    }

    function setLastMonth() {
        const now = new Date();
        const firstDay = new Date(now.getFullYear(), now.getMonth() - 1, 1);
        const lastDay = new Date(now.getFullYear(), now.getMonth(), 0);
        startDate = firstDay.toISOString().split("T")[0];
        endDate = lastDay.toISOString().split("T")[0];

        applyFilters();
    }

    function clearFilters() {
        startDate = "";
        endDate = "";
        applyFilters();
    }
</script>

<div class="flex items-center justify-between">
    <p class="text-xs font-bold uppercase text-muted-foreground pb-1">
        Filters
    </p>
    {#if startDate || endDate}
        <Button
            variant="ghost"
            size="sm"
            onclick={clearFilters}
            class="h-6 text-xs cursor-pointer"
        >
            <HugeiconsIcon icon={Delete02Icon} />
            Clear
        </Button>
    {/if}
</div>
<div class="pb-2">
    <Drawer.Root>
        <Drawer.Trigger
            class={buttonVariants({
                variant: "secondary",
                class: "cursor-pointer",
            })}
        >
            {startDate || endDate
                ? `${startDate} — ${endDate}`
                : "Period Filter"}
        </Drawer.Trigger>
        <Drawer.Content>
            <div class="mx-auto w-full max-w-sm">
                <Drawer.Header>
                    <Drawer.Title>Select Date Range</Drawer.Title>
                    <Drawer.Description>
                        Pick a range or use a quick select period.
                    </Drawer.Description>
                </Drawer.Header>

                <div class="space-y-6 p-5 mx-auto max-w-3xl">
                    <div class="grid grid-cols-1 gap-4">
                        <div class="space-y-2">
                            <label
                                class="text-xs font-bold uppercase text-muted-foreground"
                                for="from"
                            >
                                From
                            </label>
                            <input
                                id="from"
                                type="date"
                                bind:value={startDate}
                                class="w-full rounded-base border bg-popover cursor-pointer"
                            />
                        </div>
                        <div class="space-y-2">
                            <label
                                class="text-xs font-bold uppercase text-muted-foreground"
                                for="to">To</label
                            >
                            <input
                                id="to"
                                type="date"
                                bind:value={endDate}
                                class="w-full rounded-base border bg-popover cursor-pointer"
                            />
                        </div>
                    </div>

                    <div class="space-y-2">
                        <p
                            class="text-xs font-bold uppercase text-muted-foreground"
                        >
                            Quick Select
                        </p>
                        <Drawer.Close>
                            <Button
                                variant="outline"
                                class="w-full justify-start cursor-pointer"
                                onclick={setLastMonth}
                            >
                                Last Month
                            </Button>
                        </Drawer.Close>
                    </div>
                </div>

                <Drawer.Footer>
                    <Drawer.Close>
                        <Button
                            variant="secondary"
                            class="w-full justify-start cursor-pointer"
                            onclick={applyFilters}
                        >
                            Apply
                        </Button>
                    </Drawer.Close>
                </Drawer.Footer>
            </div>
        </Drawer.Content>
    </Drawer.Root>

    <Dialog.Root>
        <Dialog.Trigger
            class={buttonVariants({
                variant: "secondary",
                class: "cursor-pointer",
            })}
        >
            {startDate || endDate
                ? `${startDate} — ${endDate}`
                : "Period Filter"}
        </Dialog.Trigger>
        <Dialog.Content>
            <Dialog.Header>
                <Dialog.Title>Select Date Range</Dialog.Title>
                <Dialog.Description>
                    Pick a range or use a quick select period.
                </Dialog.Description>
            </Dialog.Header>

            <div class="space-y-6">
                <div class="grid grid-cols-1 gap-4">
                    <div class="space-y-2">
                        <label
                            class="text-xs font-bold uppercase text-muted-foreground"
                            for="from"
                        >
                            From
                        </label>
                        <input
                            id="from"
                            type="date"
                            bind:value={startDate}
                            class="w-full rounded-base border bg-popover cursor-pointer"
                        />
                    </div>
                    <div class="space-y-2">
                        <label
                            class="text-xs font-bold uppercase text-muted-foreground"
                            for="to">To</label
                        >
                        <input
                            id="to"
                            type="date"
                            bind:value={endDate}
                            class="w-full rounded-base border bg-popover cursor-pointer"
                        />
                    </div>
                </div>

                <div class="space-y-2">
                    <p
                        class="text-xs font-bold uppercase text-muted-foreground"
                    >
                        Quick Select
                    </p>
                    <Dialog.Close>
                        <Button
                            variant="outline"
                            class="w-full justify-start cursor-pointer"
                            onclick={setLastMonth}
                        >
                            Last Month
                        </Button>
                    </Dialog.Close>
                </div>
            </div>

            <Dialog.Footer>
                <Dialog.Close>
                    <Button
                        variant="secondary"
                        class="w-full justify-start cursor-pointer"
                        onclick={applyFilters}
                    >
                        Apply
                    </Button>
                </Dialog.Close>
            </Dialog.Footer>
        </Dialog.Content>
    </Dialog.Root>
</div>
