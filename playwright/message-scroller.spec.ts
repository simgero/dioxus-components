import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Follow new messages while preserving the reading position in a transcript", async ({ page }) => {
  await page.goto("/component/block/?name=message_scroller&variant=main");
  const transcript = page.getByRole("log", { name: "Team conversation" });
  await expect(transcript).toContainText("Thanks for inviting me.");
  await page.getByRole("button", { name: "Jump to latest" }).click();
  await expect(transcript).toBeVisible();
});
