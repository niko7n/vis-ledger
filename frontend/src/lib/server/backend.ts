import { env } from '$env/dynamic/private';

export const backendUrl = (locals: App.Locals, path: string) =>
	`${env.BACKEND_INTERNAL_URL || 'http://localhost:3000'}/api/${locals.dbName}${path}`;
