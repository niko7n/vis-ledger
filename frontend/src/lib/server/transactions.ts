import { env } from '$env/dynamic/private';
import { error, isHttpError } from '@sveltejs/kit';

const PAGE_LIMIT = 1000;

export async function fetchTransactions(
	fetch: any,
	url: URL,
	locals: App.Locals,
	fetchAll: boolean = false,
	limit: number = PAGE_LIMIT
) {
	const from = url.searchParams.get('from') || '';
	const to = url.searchParams.get('to') || '';
	let cursor = url.searchParams.get('cursor') || '';
	const dbName = locals.dbName;

	const baseUrl = env.BACKEND_INTERNAL_URL || 'http://localhost:3000';

	const allTxs = [];
	let nextCursor: string | null = null;

	try {
		do {
			const query = new URLSearchParams();
			if (from) query.set('from', from);
			if (to) query.set('to', to);
			if (cursor) query.set('cursor', cursor);
			query.set('limit', String(limit));

			const apiURL = `${baseUrl}/api/${dbName}/transactions?${query}`;
			const response = await fetch(apiURL);

			if (!response.ok) {
				console.error(`Backend error: ${response.status} at ${apiURL}`);
				throw error(response.status, 'Backend request failed');
			}

			const result = await response.json();
			allTxs.push(...result.data);
			nextCursor = result.next_cursor ?? null;

			if (nextCursor) cursor = nextCursor;
		} while (fetchAll && nextCursor);

		return { transactions: allTxs, nextCursor: nextCursor };
	} catch (err) {
		if (isHttpError(err)) throw err;
		console.error(`Fetching transactions failed`, err);
		throw error(500, 'Internal Server Error');
	}
}
