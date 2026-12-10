import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Open a bottom drawer for contextual tasks", async ({ page }) => {
  await page.goto("/component/block/?name=drawer&variant=main");
  await page.getByRole("button", { name: "Edit shipping" }).click();
  const drawer = page.getByRole("dialog");
  await expect(drawer.getByText("Shipping preferences")).toBeVisible();
  await drawer.getByRole("button", { name: "Close drawer" }).click();
  await expect(drawer).toBeHidden();
});
