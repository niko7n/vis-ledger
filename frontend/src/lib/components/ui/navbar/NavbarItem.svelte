<script lang="ts">
    import { HugeiconsIcon } from "@hugeicons/svelte";

    let {
        icon,
        text,
        active = false,
    } = $props<{ icon: any; text: string; active?: boolean }>();
</script>

<div
    class="flex flex-col items-center p-1 rounded-md w-30"
    class:active-style={active}
    class:inactive-style={!active}
>
    <HugeiconsIcon {icon} strokeWidth={2} size={25} />
    <p class="text-xs font-normal pt-0.5">{text}</p>
</div>

<style>
    .active-style {
        color: var(--color-secondary-foreground);
    }

    .inactive-style {
        color: var(--color-muted-foreground);
    }
</style>
