import { expect, test } from "@playwright/test";

test("Navigate grouped links using the existing Dioxus navigation primitives", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=navigation_menu");
  const menu = page.getByText("Resources", { exact: true }).first();
  await menu.click();
  await expect(page.getByRole("link", { name: "Overview", exact: true }).first()).toBeVisible();
});
