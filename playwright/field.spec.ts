import { expect, test } from "@playwright/test";

test("Associate form controls with labels, instructions and validation messages", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=field");
  await expect(page.getByRole("textbox", { name: "Email address" })).toHaveAccessibleDescription("Used for account notices.");
});
