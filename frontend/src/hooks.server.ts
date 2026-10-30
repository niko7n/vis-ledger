import type { Handle } from '@sveltejs/kit';

export const handle: Handle = async ({ event, resolve }) => {
	const selectedDb = event.cookies.get('user_db') ?? 'default_db';
	event.locals.dbName = selectedDb;

	return resolve(event);
};
