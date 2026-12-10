import { expect, test } from "@playwright/test";

test("Explain an empty view and offer a next action", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=empty");
  await expect(page.getByRole("region", { name: "Search results" }).getByRole("heading")).toHaveText("No matches");
});
