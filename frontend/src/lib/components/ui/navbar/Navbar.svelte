<script lang="ts">
	import NavbarItem from './NavbarItem.svelte';
	import {
		Settings01Icon,
		TransactionHistoryIcon,
		DashboardSquare01Icon,
		Upload01Icon,
		BitcoinPresentationIcon
	} from '@hugeicons/core-free-icons';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
</script>

<footer class="p-1 border-t border-border z-100">
	<div class="flex items-center justify-around">
		<a class="flex-1" href={resolve('/')} data-sveltekit-replacestate>
			<NavbarItem icon={DashboardSquare01Icon} text="Overview" active={page.route.id === '/'} />
		</a>
		<a class="flex-1" href={resolve('/report')} data-sveltekit-replacestate>
			<NavbarItem
				icon={BitcoinPresentationIcon}
				text="Report"
				active={page.route.id === '/report'}
			/>
		</a>
		<a class="flex-1" href={resolve('/transactions')} data-sveltekit-replacestate>
			<NavbarItem
				icon={TransactionHistoryIcon}
				text="Transactions"
				active={page.route.id === '/transactions'}
			/>
		</a>
		<a class="flex-1" href={resolve('/import')} data-sveltekit-replacestate>
			<NavbarItem icon={Upload01Icon} text="Import" active={page.route.id === '/import'} />
		</a>
		<a class="flex-1" href={resolve('/settings')} data-sveltekit-replacestate>
			<NavbarItem icon={Settings01Icon} text="Settings" active={page.route.id === '/settings'} />
		</a>
	</div>
</footer>
