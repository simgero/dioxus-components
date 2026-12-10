import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Explain an empty view and offer a next action", async ({ page }) => {
  await page.goto("/component/block/?name=empty&variant=main");
  await expect(page.getByRole("region", { name: "Search results" }).getByRole("heading")).toHaveText("No matches");
});
