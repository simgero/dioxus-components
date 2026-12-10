import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Identify the keys in a keyboard shortcut", async ({ page }) => {
  await page.goto("/component/block/?name=kbd&variant=main");
  await expect(page.getByLabel("Control plus K").locator("kbd")).toHaveText(["Ctrl", "K"]);
});
