import { expect, test } from "@playwright/test";

test("Mark a boundary in a timeline or conversation", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=marker");
  await expect(page.getByText("New messages", { exact: true }).first()).toBeVisible();
});
