import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Filter, sort and page through records", async ({ page }) => {
  await page.goto("/component/block/?name=data_table&variant=main");
  const table = page.getByRole("table", { name: "Invoices" });
  await table.getByRole("button", { name: "Customer" }).click();
  await expect(table.getByRole("cell", { name: "Amir" })).toBeVisible();
  await page.getByRole("button", { name: "Next page" }).click();
  await expect(table.getByRole("cell", { name: "Zara" })).toBeVisible();
});
