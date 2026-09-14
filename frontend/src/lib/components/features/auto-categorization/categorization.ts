import { expenseRules, incomeRules } from "$lib/category-tag-dictionary";

const AUTO_TAG_THRESHOLD = 0.05;
const UNCERTAIN_THRESHOLD = 0.3;

// Check the rules file for quick categorization
const getRuleMatches = (
	payee: string | null,
	purpose: string | null,
	expense: boolean,
) => {
	const combinedText = `${payee || ""} ${purpose || ""}`.toLocaleLowerCase();
	const foundTags = new Set<string>();
	let foundCategory = "";

	let rules;
	expense ? (rules = expenseRules) : (rules = incomeRules);

	for (const rule of rules) {
		for (const keyword of rule.keywords) {
			const regex = new RegExp(`\\b${keyword}\\b`, "i");
			if (regex.test(combinedText)) {
				rule.tags?.forEach((item) => foundTags.add(item));
				if (rule.category && !foundCategory)
					foundCategory = rule.category;
				break;
			}
		}
	}
	return { tags: [...foundTags], category: foundCategory };
};

// Find fitting tags and category from rules file and the suggested tags
export const evaluateTransaction = async (tx: Transaction) => {
	const res = await fetch(`/api/transactions/${tx.id}/similar-tags`);
	const data = await res.json();

	const suggested_tags = data.tags || [];
	const suggested_category = data.category;

	const auto_tags: string[] = [];
	const review_tags: string[] = [];
	let best_category: string = "";

	// eval tag api suggestions
	for (const suggestion of suggested_tags) {
		if (suggestion.distance < AUTO_TAG_THRESHOLD) {
			auto_tags.push(suggestion.tag);
		} else if (suggestion.distance < UNCERTAIN_THRESHOLD) {
			review_tags.push(suggestion.tag);
		}
	}

	// eval if suggested category is closer than threshold
	if (
		suggested_category != null &&
		suggested_category.distance < AUTO_TAG_THRESHOLD
	) {
		best_category = suggested_category.category;
	}

	const ruleMatch = getRuleMatches(tx.payee, tx.purpose, tx.amount < 0);
	auto_tags.push(...ruleMatch.tags);
	if (!best_category) best_category = ruleMatch.category;

	return {
		auto_tags: [...new Set(auto_tags)],
		review_tags: [...new Set(review_tags)],
		category: best_category,
	};
};

export const saveTagAndCategory = async (
	txId: number,
	tags: string[],
	category: string,
) => {
	// Save Tags
	const tagRes = await fetch(`/api/transactions/${txId}/tags`, {
		method: "PUT",
		headers: { "Content-Type": "application/json" },
		body: JSON.stringify({ tags }),
	});
	if (!tagRes.ok) throw new Error("Tag save failed");

	// Save Category
	if (category) {
		const catRes = await fetch(`/api/transactions/${txId}/category`, {
			method: "PUT",
			headers: { "Content-Type": "application/json" },
			body: JSON.stringify({ category }),
		});
		if (!catRes.ok) throw new Error("Category save failed");
	}
};
