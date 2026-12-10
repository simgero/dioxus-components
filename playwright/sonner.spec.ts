import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Show transient notifications through an application-level toaster", async ({ page }) => {
  await page.goto("/component/block/?name=sonner&variant=main");
  await page.getByRole("button", { name: "Save draft" }).click();
  await expect(page.getByText("Draft saved", { exact: true }).first()).toBeVisible();
});
