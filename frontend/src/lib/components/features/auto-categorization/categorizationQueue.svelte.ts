import type { Transaction } from "$lib/types/Transaction";
import { evaluateTransaction, saveTagAndCategory } from "./categorization";

export function createQueue() {
	let queue: Transaction[] = $state([]);
	let done: number = $state(0);
	let total_in_queue: number = $state(0);
	let total_auto_categorized: number = $state(0);
	let total_skipped: number = $state(0);
	let status: "idle" | "analyzing" | "reviewing" | "finished" | "error" =
		$state("idle");

	let full_check_timer: number = $state(0);

	// Loop through all open transactions
	async function loop_check() {
		status = "analyzing";
		let items_to_keep: Transaction[] = [];

		for (const tx of queue) {
			try {
				const { auto_tags, review_tags, category } =
					await evaluateTransaction(tx);

				if (
					category &&
					auto_tags.length > 0 &&
					review_tags.length === 0
				) {
					await saveTagAndCategory(tx.id, auto_tags, category);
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
	}

	async function process() {
		if (queue.length === 0) {
			status = "finished";
			return null;
		}
		status = "analyzing";
		try {
			const suggestions = await evaluateTransaction(queue[0]);
			status = "reviewing";
			return suggestions;
		} catch (err) {
			console.error(err);
			status = "error";
			return null;
		}
	}

	async function start() {
		status = "analyzing";
		try {
			const response = await fetch(`/api/transactions/untagged`);
			let data = await response.json();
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
	}

	async function save(tags: string[], category: string) {
		status = "analyzing";
		try {
			await saveTagAndCategory(queue[0].id, tags, category);
			done += 1;
			queue.shift();
			full_check_timer += 1;

			if (full_check_timer >= 5) {
				full_check_timer = 0;
				await loop_check();
			}

			return await process();
		} catch (err) {
			console.error(err);
			status = "error";
			return null;
		}
	}

	async function skip() {
		queue.shift();
		total_skipped += 1;
		// done += 1;
		return await process();
	}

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
}
