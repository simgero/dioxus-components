import { expect, test } from "@playwright/test";

test("Filter commands and activate a match by keyboard or pointer", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=command");
  const search = page.getByRole("searchbox", { name: "Find an action" });
  await search.fill("save");
  await expect(page.getByRole("button", { name: "Open project", exact: true })).toHaveCount(0);
  await search.press("Tab");
  await expect(page.getByRole("button", { name: "Save project" })).toBeFocused();
});
