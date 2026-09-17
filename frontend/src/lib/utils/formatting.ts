export const formatAmountString = (amount?: number): string => {
	if (amount == null) return "0,00 €";

	return new Intl.NumberFormat("de-DE", {
		style: "currency",
		currency: "EUR"
	}).format(amount / 100);
};

export const formatAmountNumber = (amount?: number): number => {
	if (amount == null) return 0;
	else return amount / 100;
};
