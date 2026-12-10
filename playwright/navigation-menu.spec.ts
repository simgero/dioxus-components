import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Navigate grouped links using the existing Dioxus navigation primitives", async ({ page }) => {
  await page.goto("/component/block/?name=navigation_menu&variant=main");
  const menu = page.getByText("Resources", { exact: true }).first();
  await menu.click();
  await expect(page.getByRole("link", { name: "Overview", exact: true }).first()).toBeVisible();
});
