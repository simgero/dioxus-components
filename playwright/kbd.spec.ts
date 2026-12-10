import { expect, test } from "@playwright/test";

test("Identify the keys in a keyboard shortcut", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=kbd");
  await expect(page.getByLabel("Control plus K").locator("kbd")).toHaveText(["Ctrl", "K"]);
});
