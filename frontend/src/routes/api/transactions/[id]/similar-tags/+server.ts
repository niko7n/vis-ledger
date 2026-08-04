import { env } from "$env/dynamic/private";
import { error, json } from "@sveltejs/kit";
import type { RequestHandler } from "@sveltejs/kit";

export const GET: RequestHandler = async ({ params, locals, fetch }) => {
    const dbName = locals.dbName;
    const baseUrl = env.BACKEND_INTERNAL_URL || "http://localhost:3000";

    const apiURL = `${baseUrl}/api/${dbName}/transactions/${params.id}/similar-tags`;

    try {
        const response = await fetch(apiURL);

        if (!response.ok) {
            console.error(`Backend Error: ${response.status} at ${apiURL}`);
            throw error(response.status, "Backend request failed.");
        }

        const result = await response.json();
        return json(result);
    } catch (err) {
        console.error(`Updating transactions tags failed`);
        throw error(500, "Internal server error");
    }
};
