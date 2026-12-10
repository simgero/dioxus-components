import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Compose headings, prose, lists and quotations", async ({ page }) => {
  await page.goto("/component/block/?name=typography&variant=main");
  await expect(page.getByRole("heading", { name: "Release notes", level: 2 })).toBeVisible();
});
