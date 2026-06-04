import type { Actions, PageServerLoad } from "./$types";
import { fail } from "@sveltejs/kit";
import { dev } from "$app/environment";

export const load: PageServerLoad = async ({ cookies }) => {
  const dbName = cookies.get("user_db") || "None";

  return { dbName };
};

export const actions: Actions = {
  updateDatabase: async ({ request, cookies }) => {
    const data = await request.formData();
    const newDb = data.get("dbName");

    if (typeof newDb !== "string" || newDb.length === 0) {
      return fail(400, { message: "Database name is required" });
    }

    // TODO: Add name input sanitization
    cookies.set("user_db", newDb, {
      path: "/",
      httpOnly: true,
      sameSite: "strict",
      secure: !dev,
      maxAge: 60 * 60 * 24 * 30, // 30 days
    });

    return { success: true, dbName: newDb };
  },
};
