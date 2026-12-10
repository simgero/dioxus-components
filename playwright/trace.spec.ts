import { expect, test } from "@playwright/test";

test("Display expandable steps in an activity log", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=trace");
  const step = page.getByRole("list", { name: "Import progress" });
  await expect(step.getByText("18 records accepted")).toBeHidden();
  await step.locator("summary").press("Enter");
  await expect(step.getByText("18 records accepted")).toBeVisible();
});
