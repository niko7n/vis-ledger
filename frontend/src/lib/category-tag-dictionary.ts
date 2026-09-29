export interface Rule {
	category?: string;
	tags: string[];
	keywords: string[];
}

export const INCOME_RULES: Rule[] = [
	{
		category: 'InvestmentIncome',
		tags: ['depo'],
		keywords: ['dkb ag']
	}
];

export const EXPENSE_RULES: Rule[] = [
	{
		category: 'Food',
		tags: ['groceries', 'supermarket'],
		keywords: ['lidl', 'edeka', 'rewe', 'tegut', 'aldi', 'biomarkt', 'kaufland', 'nahkauf']
	},
	{
		category: 'Food',
		tags: ['fast food'],
		keywords: ['imbiss', 'mcdonald', 'doener', 'döner']
	},
	{
		category: 'Food',
		tags: ['bakery'],
		keywords: ['bäcker', 'BAECKEREI', 'baeckerei', 'backwerk', 'baecker', 'backer', 'konditorei']
	},
	{
		category: 'Housing',
		tags: ['rent'],
		keywords: ['miete']
	},
	{
		category: 'Household',
		tags: ['toiletries'],
		keywords: ['dm', 'mueller']
	},
	{
		category: 'Transportation',
		tags: ['train'],
		keywords: ['db', 'deutsche bahn']
	},
	{
		category: 'Health',
		tags: ['pharmacy'],
		keywords: ['apotheke']
	}
];

export const EXPENSE_CATEGORIES = [
	'Housing',
	'Utilities',
	'Food',
	'Transportation',
	'Health',
	'Entertainment',
	'Household',
	'Savings',
	'OtherExpense'
];

export const INCOME_CATEGORIES = [
	'PrimaryEmployment',
	'SecondaryFreelance',
	'InvestmentIncome',
	'Government',
	'Gifts',
	'OtherIncome'
];

export const CATEGORY_COLORS: Record<string, string> = {
	// Expenses
	Housing: '#6366F1',
	Utilities: '#3B82F6',
	Food: '#14B8A6',
	Transportation: '#EAB308',
	Health: '#F97316',
	Entertainment: '#A855F7',
	Household: '#EC4899',
	Savings: '#22C55E',
	OtherExpense: '#64748B',

	// Income
	PrimaryEmployment: '#10B981',
	SecondaryFreelance: '#059669',
	InvestmentIncome: '#34D399',
	Government: '#6EE7B7',
	Gifts: '#A7F3D0',
	OtherIncome: '#047857',

	// Fallback
	Uncategorized: '#9CA3AF'
};

export const PLOT_CATEGORY_DOMAIN = Object.keys(CATEGORY_COLORS);
export const PLOT_CATEGORY_RANGE = Object.values(CATEGORY_COLORS);

export const getCategoryColor = (category: string): string => {
	return CATEGORY_COLORS[category] || CATEGORY_COLORS['OtherExpense'];
};

export const formatCategoryLabel = (category: string): string => {
	if (!category) return '';
	return category.replace(/([A-Z])/g, '\u00A0$1').trim();
};
