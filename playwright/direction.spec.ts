import { expect, test } from "@playwright/test";

test("Set the writing direction for a subtree", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=direction");
  await expect(page.getByText("مرحبا", { exact: true }).first()).toHaveCSS("direction", "rtl");
});
