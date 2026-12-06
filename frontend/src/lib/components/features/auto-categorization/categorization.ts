import { EXPENSE_RULES, INCOME_RULES } from "$lib/category-tag-dictionary";
import type { Transaction } from "$lib/types/Transaction";
import type { Tier, ScoreEntry } from "$lib/types/AutoCat";

const AUTO_THRESHOLD = 0.3;
const UNCERTAIN_THRESHOLD = 0.37;

const tierOf = (distance: number): Tier =>
	distance < AUTO_THRESHOLD
		? "auto"
		: distance < UNCERTAIN_THRESHOLD
			? "review"
			: "none";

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
	expense ? (rules = EXPENSE_RULES) : (rules = INCOME_RULES);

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

	const suggestedTags = data.tags || [];
	const suggestedCategory = data.category;

	const autoTags: string[] = [];
	const reviewTags: string[] = [];
	const scores: ScoreEntry[] = [];
	let autoCategory: string = "";
	let reviewCategory: string = "";

	// eval category suggestion
	if (suggestedCategory != null) {
		const tier = tierOf(suggestedCategory.distance);
		if (tier !== "none") {
			scores.push({
				kind: "category",
				label: suggestedCategory.category,
				distance: suggestedCategory.distance,
				tier,
			});
			if (tier === "auto") autoCategory = suggestedCategory.category;
			else if (tier === "review")
				reviewCategory = suggestedCategory.category;
		}
	}

	// eval tag api suggestions
	for (const suggestion of suggestedTags) {
		const tier = tierOf(suggestion.distance);
		if (tier !== "none") {
			scores.push({
				kind: "tag",
				label: suggestion.tag,
				distance: suggestion.distance,
				tier,
			});
			if (tier === "auto") autoTags.push(suggestion.tag);
			else if (tier === "review") reviewTags.push(suggestion.tag);
		}
	}

	const ruleMatch = getRuleMatches(tx.payee, tx.purpose, tx.amount < 0);
	autoTags.push(...ruleMatch.tags);
	if (!autoCategory) autoCategory = ruleMatch.category;

	const uniqueAuto = [...new Set(autoTags)];
	const autoSet = new Set(uniqueAuto);
	const uniqueReview = [...new Set(reviewTags)].filter(
		(tag) => !autoSet.has(tag),
	);

	return {
		auto_tags: uniqueAuto,
		review_tags: uniqueReview,
		auto_category: autoCategory,
		review_category: reviewCategory,
		scores,
		is_confident:
			autoCategory !== "" &&
			uniqueAuto.length > 0 &&
			uniqueReview.length === 0 &&
			reviewCategory === "",
	};
};

export const saveTagAndCategory = async (
	txId: number,
	tags: string[],
	category: string,
) => {
	const jobs: Promise<void>[] = [
		putJson(`/api/transactions/${txId}/tags`, { tags }, "Tag"),
	];
	if (category) {
		jobs.push(
			putJson(
				`/api/transactions/${txId}/category`,
				{ category },
				"Category",
			),
		);
	}

	const results = await Promise.allSettled(jobs);
	const errors = results
		.filter((r): r is PromiseRejectedResult => r.status === "rejected")
		.map((r) => r.reason as Error);

	if (errors.length > 0) {
		throw new AggregateError(
			errors,
			errors.map((e) => e.message).join("; "),
		);
	}
};

// Helper to request api save
const putJson = async (url: string, body: unknown, label: string) => {
	const res = await fetch(url, {
		method: "PUT",
		headers: { "Content-Type": "application/json" },
		body: JSON.stringify(body),
	});
	if (!res.ok) throw new Error(`${label} save failed (${res.status})`);
};
