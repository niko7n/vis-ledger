export interface Rule {
	category?: string;
	tags: string[];
	keywords: string[];
}

export const rules: Rule[] = [
	{
		category: "Food",
		tags: ["groceries"],
		keywords: [
			"lidl",
			"edeka",
			"rewe",
			"tegut",
			"aldi",
			"denn",
			"kaufland",
		],
	},
	{
		category: "Food",
		tags: ["fast food"],
		keywords: ["imbiss"],
	},
	{
		category: "Housing",
		tags: ["rent"],
		keywords: ["miete"],
	},
	{
		category: "Discretionary",
		tags: ["household"],
		keywords: ["dm", "mueller", "sostrene"],
	},
	{
		category: "Transportation",
		tags: ["train"],
		keywords: ["db", "deutsche bahn"],
	},
	{
		category: "InvestmentIncome",
		tags: ["depo"],
		keywords: ["dkb ag"],
	},
];

export const expenseCategories = [
	"Housing",
	"Utilities",
	"Food",
	"Transportation",
	"Health",
	"Discretionary",
	"DeptRepayment",
	"Savings",
];

export const incomeCategories = [
	"PrimaryEmployment",
	"SecondaryFreelance",
	"InvestmentIncome",
	"Government",
	"Gift",
];
