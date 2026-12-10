import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Group message content with its reactions", async ({ page }) => {
  await page.goto("/component/block/?name=bubble&variant=main");
  await expect(page.getByLabel("One thumbs up")).toHaveText("👍 1");
});
