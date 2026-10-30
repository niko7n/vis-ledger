import type { PageServerLoad } from './$types';
import { fetchTransactions } from '$lib/server/transactions';

export const load: PageServerLoad = async ({ fetch, url, locals }) => {
	return await fetchTransactions(fetch, url, locals, false, 30);
};
