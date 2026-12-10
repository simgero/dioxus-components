import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Associate form controls with labels, instructions and validation messages", async ({ page }) => {
  await page.goto("/component/block/?name=field&variant=main");
  await expect(page.getByRole("textbox", { name: "Email address" })).toHaveAccessibleDescription("Used for account notices.");
});
