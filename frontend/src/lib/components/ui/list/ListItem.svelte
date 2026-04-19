<script lang="ts">
    import { HugeiconsIcon } from "@hugeicons/svelte";

    // Define the interface for our props
    interface Props {
        label: string;
        icon?: any;
    }

    // Destructure props with Svelte 5 runes
    let { label, icon }: Props = $props();

    // Local UI state
    let isOpen = $state(false);

    const toggleOptions = (e: MouseEvent) => {};

    const handleSelect = (opt: string) => {};
</script>

<div class="group relative flex flex-col">
    <button
        type="button"
        onclick={toggleOptions}
        class="flex w-full items-center gap-3 px-1 py-3"
    >
        <span
            class="flex h-5 w-5 items-center justify-center text-muted-foreground"
        >
            <HugeiconsIcon {icon} strokeWidth={2} class="w-full h-full" />
        </span>

        <span class="leading-none text-foreground">
            {label}
        </span>
    </button>

    <div class="mx-5 h-px bg-muted group-last:hidden"></div>
</div>
