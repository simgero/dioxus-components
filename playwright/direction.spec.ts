import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Set the writing direction for a subtree", async ({ page }) => {
  await page.goto("/component/block/?name=direction&variant=main");
  await expect(page.getByText("مرحبا", { exact: true }).first()).toHaveCSS("direction", "rtl");
});
