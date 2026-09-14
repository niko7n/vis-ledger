export interface Rule {
	category?: string;
	tags: string[];
	keywords: string[];
}

export const incomeRules: Rule[] = [
	{
		category: "InvestmentIncome",
		tags: ["depo"],
		keywords: ["dkb ag"],
	},
];

export const expenseRules: Rule[] = [
	{
		category: "Food",
		tags: ["groceries", "supermarket"],
		keywords: [
			"lidl",
			"edeka",
			"rewe",
			"tegut",
			"aldi",
			"biomarkt",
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
		category: "Household",
		tags: ["toiletries"],
		keywords: ["dm", "mueller"],
	},
	{
		category: "Transportation",
		tags: ["train"],
		keywords: ["db", "deutsche bahn"],
	},
	{
		category: "Health",
		tags: ["pharmacy"],
		keywords: ["apotheke"],
	},
];

export const expenseCategories = [
	"Housing",
	"Utilities",
	"Food",
	"Transportation",
	"Health",
	"Entertainment",
	"Household",
	"Savings",
	"OtherExpense",
];

export const incomeCategories = [
	"PrimaryEmployment",
	"SecondaryFreelance",
	"InvestmentIncome",
	"Government",
	"Gift",
	"OtherIncome",
];
