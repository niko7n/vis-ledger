import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { fetchTransactions } from '$lib/server/transactions';

export const GET: RequestHandler = async ({ fetch, url, locals }) => {
	return json(await fetchTransactions(fetch, url, locals, true));
};
