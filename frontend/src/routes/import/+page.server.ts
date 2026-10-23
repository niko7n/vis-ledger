import type { Actions } from '../import/$types';
import { fail } from '@sveltejs/kit';
import { backendUrl } from '$lib/server/backend';

export const actions: Actions = {
	upload: async ({ locals, request, fetch }) => {
		const formData = await request.formData();
		const file = formData.get('csvFile') as File;

		if (!file || file.size === 0) {
			return fail(400, { error: 'No file' });
		}

		const apiURL = backendUrl(locals, '/transactions/upload');

		const uploadData = new FormData();
		uploadData.append('file', file);

		try {
			const response = await fetch(apiURL, {
				method: 'POST',
				body: uploadData
			});

			const result = await response.json();

			if (!response.ok) {
				return fail(response.status, {
					error: result.message || 'Upload failed.'
				});
			}

			return { success: true, data: result };
		} catch (err) {
			return fail(500, { error: 'Server error' });
		}
	}
};
