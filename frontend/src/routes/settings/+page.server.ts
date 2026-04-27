import type { Actions } from "./$types";

export const actions: Actions = {
  updateDatabase: async ({ request, cookies }) => {
    const data = await request.formData();
    const newDb = data.get("dbName");

    if (typeof newDb === "string" && newDb.length > 0) {
      cookies.set("user_db", newDb, {
        path: "/",
        httpOnly: true,
        sameSite: "strict",
        maxAge: 60 * 60 * 24 * 30, // 30 days
      });
    }
    return { success: true };
  },
};
