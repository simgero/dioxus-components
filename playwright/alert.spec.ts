import { expect, test } from "@playwright/test";

test("Display an important message inline", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=alert");
  await expect(page.getByRole("alert")).toContainText("Archive unused files");
});
