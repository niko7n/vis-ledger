import { env } from "$env/dynamic/private";
import { error, json } from "@sveltejs/kit";
import type { RequestHandler } from "@sveltejs/kit";

export const PUT: RequestHandler = async ({
    request,
    params,
    locals,
    fetch,
}) => {
    const dbName = locals.dbName;
    const baseUrl = env.BACKEND_INTERNAL_URL || "http://localhost:3000";

    const apiURL = `${baseUrl}/api/${dbName}/transactions/${params.id}/category`;

    try {
        const body = await request.json();
        const response = await fetch(apiURL, {
            method: "PUT",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify(body),
        });

        if (!response.ok) {
            console.error(`Backend Error: ${response.status} at ${apiURL}`);
            throw error(response.status, "Backend request failed.");
        }

        const result = await response.json();
        return json(result);
    } catch (err) {
        console.error(`Updating transaction category failed`);
        throw error(500, "Internal server error");
    }
};
