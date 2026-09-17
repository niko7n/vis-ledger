import type { Component } from 'svelte';

export interface WidgetData {
	id: string;
	title?: string;
	description?: string;
	VisComponent: Component<any>;
	data: any[];
	// Chart specific config
	config?: Record<string, any>;
	// Tailwind classes for overrides
	className?: string;
}
