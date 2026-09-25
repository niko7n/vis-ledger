import { WidgetRegistry } from '$lib/registry/Widgets';

class ReportState {
	isGenerating: boolean = $state(false);
	reportData: any = $state<any>(null);
	errorMsg: any = $state<string | null>(null);

	constructor() {
		if (typeof window !== 'undefined') {
			const cached = sessionStorage.getItem('cached_report');
			if (cached) {
				try {
					this.reportData = JSON.parse(cached);
				} catch (e) {
					console.error('Failed to parse cached report', e);
				}
			}
		}
	}

	async generate(config: { from: string; to: string; think: boolean }) {
		this.isGenerating = true;
		this.reportData = null;
		this.errorMsg = null;

		if (typeof window !== 'undefined') {
			sessionStorage.removeItem('cached_report');
		}

		const availableVis = Object.keys(WidgetRegistry);
		const payload = {
			...config,
			available_vis: availableVis
		};

		try {
			const response = await fetch('api/generate-report', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify(payload)
			});

			if (!response.ok) {
				const errData = await response.json().catch(() => ({}));
				throw new Error(errData.message || 'Failed to generate report.');
			}

			this.reportData = await response.json();

			if (typeof window !== 'undefined') {
				sessionStorage.setItem('cached_report', JSON.stringify(this.reportData));
			}
		} catch (err: any) {
			this.errorMsg = err.message;
		} finally {
			this.isGenerating = false;
		}
	}
}

export const reportStore = new ReportState();
