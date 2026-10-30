import { WidgetRegistry } from '$lib/registry/Widgets';
import type { RawReport } from '$lib/types/RawReport';
import type { Transaction } from '$lib/types/Transaction';

type CachedReport = { data: RawReport; range: { from: string; to: string } };

class ReportState {
	isGenerating: boolean = $state(false);
	reportData: any = $state<any>(null);
	errorMsg: any = $state<string | null>(null);
	range: { from: string; to: string } | null = $state(null);
	transactions: Transaction[] = $state([]);
	txError: string | null = $state(null);

	constructor() {
		if (typeof window === 'undefined') return;
		const cached = sessionStorage.getItem('cached_report');
		if (!cached) return;
		try {
			const { data, range }: CachedReport = JSON.parse(cached);
			this.reportData = data;
			this.range = range;
			this.loadTransactions(range);
		} catch (e) {
			console.error('Failed to parse cached report', e);
		}
	}

	async loadTransactions(range: { from: string; to: string }) {
		this.txError = null;
		try {
			const params = new URLSearchParams(range);
			const res = await fetch(`/api/transactions?${params}`);
			if (!res.ok) throw new Error('Failed to load transactions.');
			this.transactions = (await res.json()).transactions;
		} catch (err: any) {
			this.txError = err.message;
		}
	}

	async generate(config: { from: string; to: string; think: boolean }) {
		this.isGenerating = true;
		this.reportData = null;
		this.range = null;
		this.errorMsg = null;

		// reset
		if (typeof window !== 'undefined') {
			sessionStorage.removeItem('cached_report');
			sessionStorage.removeItem('cached_report_range');
		}

		// build payload
		const availableVis = Object.keys(WidgetRegistry);
		const payload = {
			...config,
			available_vis: availableVis
		};

		this.transactions = [];
		const range = { from: config.from, to: config.to };
		try {
			const txJob = this.loadTransactions(range);
			const response = await fetch('/api/generate-report', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify(payload)
			});
			await txJob;

			if (!response.ok) {
				const errData = await response.json().catch(() => ({}));
				throw new Error(errData.message || 'Failed to generate report.');
			}

			this.reportData = await response.json();
			this.range = { from: config.from, to: config.to };

			if (typeof window !== 'undefined') {
				sessionStorage.setItem('cached_report', JSON.stringify({ data: this.reportData, range }));
			}
		} catch (err: any) {
			this.errorMsg = err.message;
		} finally {
			this.isGenerating = false;
		}
	}
}

export const reportStore = new ReportState();
