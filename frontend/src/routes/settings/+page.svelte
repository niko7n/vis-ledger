<script>
	import List from "$lib/components/ui/list/List.svelte";
	import ListItem from "$lib/components/ui/list/ListItem.svelte";
	import {
		PaintBrush02Icon,
		DatabaseIcon,
		InformationCircleIcon,
	} from "@hugeicons/core-free-icons";
</script>

<h1 class="text-4xl font-extrabold tracking-tight text-balance mb-10">
	Settings
</h1>
<div class="mb-10">
	<List>
		<ListItem label="Theme" icon={PaintBrush02Icon} />
		<ListItem label="Database Name" icon={DatabaseIcon} />
	</List>
</div>

<List>
	<ListItem label="About" icon={InformationCircleIcon} />
</List>
