import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Navigate grouped links using the existing Dioxus navigation primitives", async ({ page }) => {
  await page.goto("/component/block/?name=navigation_menu&variant=main");
  const trigger = page.getByRole("menuitem", { name: "Resources" });
  await trigger.focus();
  await trigger.press("ArrowDown");
  await expect(page.getByRole("menuitem", { name: "Overview" })).toBeFocused();
});
