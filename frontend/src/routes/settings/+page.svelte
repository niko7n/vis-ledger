<script>
	import List from "$lib/components/ui/list/List.svelte";
	import ListItem from "$lib/components/ui/list/ListItem.svelte";
    import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
	import {
		PaintBrush02Icon,
		DatabaseIcon,
		InformationCircleIcon,
	} from "@hugeicons/core-free-icons";
</script>

<PageTitle>Settings</PageTitle>
<div class="mb-10">
	<List>
		<ListItem label="Theme" icon={PaintBrush02Icon} />
		<ListItem label="Database Name" icon={DatabaseIcon} />
	</List>
</div>

<List>
	<ListItem label="About" icon={InformationCircleIcon} />
</List>
