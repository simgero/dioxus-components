import { expect, test } from "@playwright/test";

test("Show transient notifications through an application-level toaster", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=sonner");
  await page.getByRole("button", { name: "Save draft" }).click();
  await expect(page.getByText("Draft saved", { exact: true }).first()).toBeVisible();
});
