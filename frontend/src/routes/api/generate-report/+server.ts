import { error, json } from '@sveltejs/kit';
import type { RequestHandler } from '@sveltejs/kit';
import { backendUrl } from '$lib/server/backend';

export const POST: RequestHandler = async ({ request, locals, fetch }) => {
	const apiURL = backendUrl(locals, '/generate-report');

	try {
		const body = await request.json();
		const response = await fetch(apiURL, {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json'
			},
			body: JSON.stringify(body)
		});

		if (!response.ok) {
			console.error(`Backend Error: ${response.status} at ${apiURL}`);
			const errData = await response.json().catch(() => ({}));
			throw error(response.status, errData.message || 'Backend request failed.');
		}

		const result = await response.json();
		return json(result);
	} catch (err: any) {
		console.error(`Generating report failed:`, err);
		throw error(err.status || 500, err.body?.message || 'Internal server error');
	}
};
