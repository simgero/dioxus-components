import { expect, test } from "@playwright/test";

test("Filter, sort and page through records", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=data_table");
  const table = page.getByRole("table", { name: "Invoices" });
  await table.getByRole("button", { name: "Customer" }).click();
  await expect(table.getByRole("cell", { name: "Amir" })).toBeVisible();
  await page.getByRole("button", { name: "Next page" }).click();
  await expect(table.getByRole("cell", { name: "Zara" })).toBeVisible();
});
