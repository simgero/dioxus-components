import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Mark a boundary in a timeline or conversation", async ({ page }) => {
  await page.goto("/component/block/?name=marker&variant=main");
  await expect(page.getByText("New messages", { exact: true }).first()).toBeVisible();
});
