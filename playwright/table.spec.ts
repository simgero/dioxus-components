import { expect, test } from "@playwright/test";

test("Present tabular data with native table semantics", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=table");
  await expect(page.getByRole("table", { name: "Invoice summary" }).getByRole("cell")).toHaveText(["INV-001", "$25"]);
});
