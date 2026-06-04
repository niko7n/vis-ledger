<script lang="ts">
  import Tag from "./Tag.svelte";

  interface Props {
    tags?: string[]; // Made optional just in case it's ever missing
  }

  let { tags = [] }: Props = $props();
</script>

{#if tags.length > 0}
  <div class="relative flex max-w-full overflow-hidden">
    <div class="flex w-full gap-1.5 overflow-x-auto pr-6">
      {#each tags as tag}
        <Tag>{tag}</Tag>
      {/each}
    </div>
  </div>
{/if}
