import type { Evaluation } from "$lib/types/AutoCat";
import type { Transaction } from "$lib/types/Transaction";
import { evaluateTransaction, saveTagAndCategory } from "./categorization";

export const createQueue = () => {
	let queue: Transaction[] = $state([]);
	let done: number = $state(0);
	let total_in_queue: number = $state(0);
	let total_auto_categorized: number = $state(0);
	let total_skipped: number = $state(0);
	let status: "idle" | "analyzing" | "reviewing" | "finished" | "error" =
		$state("idle");

	let full_check_timer: number = $state(0);

	// Loop through all open transactions
	const loop_check = async () => {
		status = "analyzing";
		const items_to_keep: Transaction[] = [];

		for (const tx of queue) {
			try {
				const result: Evaluation = await evaluateTransaction(tx);

				if (result.is_confident) {
					await saveTagAndCategory(
						tx.id,
						result.auto_tags,
						result.auto_category,
					);
					done += 1;
					total_auto_categorized += 1;
				} else {
					items_to_keep.push(tx);
				}
			} catch (err) {
				console.error(`Failed evaluating tx ${tx.id}:`, err);
				items_to_keep.push(tx);
			}
		}
		queue = items_to_keep;
	};

	const process = async () => {
		status = "analyzing";
		try {
			while (queue.length > 0) {
				const suggestions = await evaluateTransaction(queue[0]);
				if (!suggestions.is_confident) {
					status = "reviewing";
					return suggestions;
				}

				await saveTagAndCategory(
					queue[0].id,
					suggestions.auto_tags,
					suggestions.auto_category,
				);
				done += 1;
				total_auto_categorized += 1;
				queue.shift();
			}
			status = "finished";
			return null;
		} catch (err) {
			console.log(err);
			status = "error";
			return null;
		}
	};

	const start = async () => {
		status = "analyzing";
		try {
			const response = await fetch(`/api/transactions/untagged`);
			const data = await response.json();
			queue = data.data;
			done = 0;
			total_in_queue = queue.length;
			total_auto_categorized = 0;

			await loop_check();
			return await process();
		} catch (err) {
			console.error(err);
			status = "error";
			return null;
		}
	};

	const save = async (tags: string[], category: string) => {
		status = "analyzing";
		try {
			await saveTagAndCategory(queue[0].id, tags, category);
			done += 1;
			queue.shift();
			full_check_timer += 1;

			if (full_check_timer >= 10) {
				full_check_timer = 0;
				await loop_check();
			}

			return await process();
		} catch (err) {
			console.error(err);
			status = "error";
			return null;
		}
	};

	const skip = async () => {
		queue.shift();
		total_skipped += 1;
		// done += 1;
		return await process();
	};

	return {
		get items() {
			return queue;
		},
		get status() {
			return status;
		},
		get done() {
			return done;
		},
		get total_in_queue() {
			return total_in_queue;
		},
		get total_auto_categorized() {
			return total_auto_categorized;
		},
		get total_skipped() {
			return total_skipped;
		},
		start,
		save,
		skip,
	};
};
