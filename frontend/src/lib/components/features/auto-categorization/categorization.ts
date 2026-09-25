import { EXPENSE_RULES, INCOME_RULES } from '$lib/category-tag-dictionary';

const AUTO_TAG_THRESHOLD = 0.05;
const UNCERTAIN_THRESHOLD = 0.3;

// Check the rules file for quick categorization
const getRuleMatches = (payee: string | null, purpose: string | null, expense: boolean) => {
	const combinedText = `${payee || ''} ${purpose || ''}`.toLocaleLowerCase();
	const foundTags = new Set<string>();
	let foundCategory = '';

	let rules;
	expense ? (rules = EXPENSE_RULES) : (rules = INCOME_RULES);

	for (const rule of rules) {
		for (const keyword of rule.keywords) {
			const regex = new RegExp(`\\b${keyword}\\b`, 'i');
			if (regex.test(combinedText)) {
				rule.tags?.forEach((item) => foundTags.add(item));
				if (rule.category && !foundCategory) foundCategory = rule.category;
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

	const suggestedTags = data.tags || [];
	const suggestedCategory = data.category;

	const autoTags: string[] = [];
	const reviewTags: string[] = [];
	let bestCategory: string = '';

	// eval tag api suggestions
	for (const suggestion of suggestedTags) {
		if (suggestion.distance < AUTO_TAG_THRESHOLD) {
			autoTags.push(suggestion.tag);
		} else if (suggestion.distance < UNCERTAIN_THRESHOLD) {
			reviewTags.push(suggestion.tag);
		}
	}

	// eval if suggested category is closer than threshold
	if (suggestedCategory != null && suggestedCategory.distance < AUTO_TAG_THRESHOLD) {
		bestCategory = suggestedCategory.category;
	}

	const ruleMatch = getRuleMatches(tx.payee, tx.purpose, tx.amount < 0);
	autoTags.push(...ruleMatch.tags);
	if (!bestCategory) bestCategory = ruleMatch.category;

	return {
		auto_tags: [...new Set(autoTags)],
		review_tags: [...new Set(reviewTags)],
		category: bestCategory
	};
};

export const saveTagAndCategory = async (txId: number, tags: string[], category: string) => {
	// Save Tags
	const tagRes = await fetch(`/api/transactions/${txId}/tags`, {
		method: 'PUT',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify({ tags })
	});
	if (!tagRes.ok) throw new Error('Tag save failed');

	// Save Category
	if (category) {
		const catRes = await fetch(`/api/transactions/${txId}/category`, {
			method: 'PUT',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ category })
		});
		if (!catRes.ok) throw new Error('Category save failed');
	}
};
