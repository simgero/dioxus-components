import { expect, test } from "@playwright/test";

test("Compose headings, prose, lists and quotations", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=typography");
  await expect(page.getByRole("heading", { name: "Release notes", level: 2 })).toBeVisible();
});
