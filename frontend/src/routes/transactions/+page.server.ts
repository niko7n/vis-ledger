import type { PageServerLoad } from "./$types";
import { env } from "$env/dynamic/private";
import { error } from "@sveltejs/kit";

export const load: PageServerLoad = async ({ fetch, url, locals }) => {
  const from = url.searchParams.get("from") || "";
  const to = url.searchParams.get("to") || "";
  const cursor = url.searchParams.get("cursor") || "";
  const dbName = locals.dbName;

  const baseUrl = env.BACKEND_INTERNAL_URL || "http://localhost:3000";

  const apiURL = `${baseUrl}/api/${dbName}/transactions?from=${from}&to=${to}&cursor=${cursor}`;

  try {
    const response = await fetch(apiURL);
    if (!response.ok) {
      console.error(`Backend error: ${response.status} at ${apiURL}`);
      throw error(response.status, "Backend request failed");
    }

    const result = await response.json();
    return { transactions: result.data, nextCursor: result.next_cursor };
  } catch (err) {
    console.error(`Fetching transactions failed in +page.server.ts`);
    throw error(500, "Internal Server Error");
  }
};
