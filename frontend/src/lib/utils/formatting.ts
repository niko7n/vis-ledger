export const formatAmountString = (amount?: number): string => {
	if (amount == null) return '0,00 €';

	return new Intl.NumberFormat('de-DE', {
		style: 'currency',
		currency: 'EUR'
	}).format(amount / 100);
};

export const formatAmountNumber = (amount?: number): number => {
	if (amount == null) return 0;
	else return amount / 100;
};

export const formatDate = (iso: string) =>
	new Date(iso).toLocaleDateString('en-US', {
		month: 'short',
		day: 'numeric',
		year: 'numeric'
	});

export const formatDelta = (pct: number | null | undefined) => {
	if (pct == null || !Number.isFinite(pct)) return null;
	const sign = pct > 0 ? '+' : pct < 0 ? '−' : '±';
	return `${sign}${Math.abs(pct).toFixed(0)} %`;
};

export const periodLabel = (days: number) => {
	return days === 7 ? 'week' : days >= 28 && days <= 31 ? 'month' : `${days}-day period`;
};
