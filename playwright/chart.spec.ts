import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Compare labelled numeric values in a responsive bar chart", async ({ page }) => {
  await page.goto("/component/block/?name=chart&variant=main");
  const figure = page.getByRole("figure", { name: "Orders by quarter" });
  await expect(figure.getByText("Second quarter")).toBeVisible();
  await expect(figure.getByText("38", { exact: true })).toBeVisible();
});
