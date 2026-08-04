<script lang="ts">
  import Separator from "../separator/separator.svelte";

  let { children } = $props();
</script>

<div class="py-5">
  {@render children()}
</div>
