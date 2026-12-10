import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Filter commands and activate a match by keyboard or pointer", async ({ page }) => {
  await page.goto("/component/block/?name=command&variant=main");
  const search = page.getByRole("combobox", { name: "Find an action" });
  await search.fill("save");
  await expect(page.getByRole("option", { name: "Open project", exact: true })).toHaveCount(0);
  await search.press("Enter");
  await expect(page.locator("output")).toHaveText("Save project");
  await search.press("Escape");
  await search.press("ArrowDown");
  await expect(page.getByRole("option", { selected: true })).toHaveText("Save project");
});
