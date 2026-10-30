import { error, isHttpError, json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { backendUrl } from '$lib/server/backend';

export const GET: RequestHandler = async ({ locals, fetch }) => {
	const apiURL = backendUrl(locals, '/tags');

	try {
		const response = await fetch(apiURL);

		if (!response.ok) {
			console.error(`Backend Error: ${response.status} at ${apiURL}`);
			throw error(response.status, 'Backend request failed.');
		}

		return json(await response.json());
	} catch (err) {
		if (isHttpError(err)) throw err;
		console.error(`Fetching tags failed`, err);
		throw error(500, 'Internal server error');
	}
};
