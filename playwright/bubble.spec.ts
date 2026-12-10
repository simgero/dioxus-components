import { expect, test } from "@playwright/test";

test("Group message content with its reactions", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=bubble");
  await expect(page.getByLabel("One thumbs up")).toHaveText("👍 1");
});
