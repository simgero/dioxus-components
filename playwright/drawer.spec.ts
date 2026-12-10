import { expect, test } from "@playwright/test";

test("Open a bottom drawer for contextual tasks", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=drawer");
  await page.getByRole("button", { name: "Edit shipping" }).click();
  const drawer = page.getByRole("dialog");
  await expect(drawer.getByText("Shipping preferences")).toBeVisible();
  await drawer.getByRole("button", { name: "Close drawer" }).click();
  await expect(drawer).toBeHidden();
});
