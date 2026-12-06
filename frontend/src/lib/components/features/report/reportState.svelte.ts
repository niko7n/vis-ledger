import type { RawReport } from '$lib/types/RawReport';
import type { Transaction } from '$lib/types/Transaction';

type CachedReport = { data: RawReport; range: { from: string; to: string } };

// Use the report's cutoff as the end of the transaction query, if it has one
const txRange = (data: any, range: { from: string; to: string }) => {
	const cut = data?.meta?.cut_off_day;
	return cut ? { from: range.from, to: cut } : range;
};

class ReportState {
	isGenerating: boolean = $state(false);
	reportData: RawReport | null = $state<any>(null);
	errorMsg: string | null = $state<string | null>(null);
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
			this.loadTransactions(txRange(data, range));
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

	clear() {
		this.reportData = null;
		this.range = null;
		this.transactions = [];
		this.errorMsg = null;
		this.txError = null;
		this.isGenerating = false;

		// Clear cached data
		if (typeof window !== 'undefined') {
			sessionStorage.removeItem('cached_report');
			sessionStorage.removeItem('cached_report_range');
		}
	}

	async generate(config: { from: string; to: string; k: number }) {
		this.clear();
		this.isGenerating = true;

		const range = { from: config.from, to: config.to };
		try {
			const query = new URLSearchParams({
				from: range.from,
				to: range.to,
				baseline_k: String(config.k)
			});

			const reportResponse = await fetch(`/api/report?${query.toString()}`);
			if (!reportResponse.ok) {
				const errData = await reportResponse.json().catch(() => ({}));
				throw new Error(errData.message || 'Failed to generate report.');
			}
			this.reportData = await reportResponse.json();
			this.range = range;

			if (typeof window !== 'undefined') {
				sessionStorage.setItem('cached_report', JSON.stringify({ data: this.reportData, range }));
			}

			await this.loadTransactions(txRange(this.reportData, range));
		} catch (err: any) {
			this.errorMsg = err.message;
		} finally {
			this.isGenerating = false;
		}
	}
}

export const reportStore = new ReportState();
