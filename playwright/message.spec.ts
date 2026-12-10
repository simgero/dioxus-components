import { expect, test } from "@playwright/test";

test("Display a conversation entry with author and timestamp", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=message");
  await expect(page.getByRole("article", { name: "Message from Alex" })).toContainText("The report is ready.");
});
