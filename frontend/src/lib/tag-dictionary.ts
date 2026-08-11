export interface TagRule {
	tags: string[];
	keywords: string[];
}

export const tagRules: TagRule[] = [
	{
		tags: ["food", "groceries"],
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
		tags: ["food", "fast food"],
		keywords: ["imbiss"],
	},
	{
		tags: ["rent"],
		keywords: ["miete"],
	},
	{
		tags: ["household"],
		keywords: ["dm", "mueller", "sostrene"],
	},
	{
		tags: ["transport", "train"],
		keywords: ["db"],
	},
];
