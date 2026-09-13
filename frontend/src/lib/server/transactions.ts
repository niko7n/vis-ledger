import { env } from "$env/dynamic/private";
import { error } from "@sveltejs/kit";

export async function fetchTransactions(
	fetch: any,
	url: URL,
	locals: App.Locals,
	fetchAll: boolean = false,
) {
	const from = url.searchParams.get("from") || "";
	const to = url.searchParams.get("to") || "";
	let cursor = url.searchParams.get("cursor") || "";
	const dbName = locals.dbName;

	const baseUrl = env.BACKEND_INTERNAL_URL || "http://localhost:3000";

	const allTxs = [];
	let nextCursor = null;
	let hasMore = true;

	try {
		while (hasMore) {
			const apiURL = `${baseUrl}/api/${dbName}/transactions?from=${from}&to=${to}&cursor=${cursor}`;
			const response = await fetch(apiURL);

			if (!response.ok) {
				console.error(`Backend error: ${response.status} at ${apiURL}`);
				throw error(response.status, "Backend request failed");
			}

			const result = await response.json();
			allTxs.push(...result.data);
			nextCursor = result.next_cursor;

			if (!fetchAll || !nextCursor) {
				hasMore = false;
			} else {
				cursor = nextCursor;
			}
		}

		return { transactions: allTxs, nextCursor: nextCursor };
	} catch (err) {
		console.error(`Fetching transactions failed`);
		throw error(500, "Internal Server Error");
	}
}
