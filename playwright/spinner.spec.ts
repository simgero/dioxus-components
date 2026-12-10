import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Announce a pending operation", async ({ page }) => {
  await page.goto("/component/block/?name=spinner&variant=main");
  await expect(page.getByRole("status").filter({ hasText: "Loading invoices" })).toBeVisible();
});
