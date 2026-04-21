import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ fetch, url }) => {
  const from = url.searchParams.get("from") || "";
  const to = url.searchParams.get("to") || "";
  const cursor = url.searchParams.get("cursor") || "";
  const dbName = "test_db";

  const apiURL = `/api/${dbName}/transactions?from=${from}&to=${to}&cursor=${cursor}`;

  const response = await fetch(apiURL);
  const result = await response.json();

  console.log(result)

  return { transactions: result.data, nextCursor: result.next_cursor };
};
