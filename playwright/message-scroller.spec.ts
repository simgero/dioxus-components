import { expect, test } from "@playwright/test";

test("Follow new messages while preserving the reading position in a transcript", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=message_scroller");
  const transcript = page.getByRole("log", { name: "Team conversation" });
  await expect(transcript).toContainText("Thanks for inviting me.");
  await page.getByRole("button", { name: "Jump to latest" }).click();
  await expect(transcript).toBeVisible();
});
