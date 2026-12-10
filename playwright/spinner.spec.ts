import { expect, test } from "@playwright/test";

test("Announce a pending operation", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=spinner");
  await expect(page.getByRole("status").filter({ hasText: "Loading invoices" })).toBeVisible();
});
