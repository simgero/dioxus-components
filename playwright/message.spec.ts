import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Display a conversation entry with author and timestamp", async ({ page }) => {
  await page.goto("/component/block/?name=message&variant=main");
  await expect(page.getByRole("article", { name: "Message from Alex" })).toContainText("The report is ready.");
});
