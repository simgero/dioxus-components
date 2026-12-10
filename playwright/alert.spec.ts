import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Display an important message inline", async ({ page }) => {
  await page.goto("/component/block/?name=alert&variant=main");
  await expect(page.getByRole("alert")).toContainText("Archive unused files");
});
