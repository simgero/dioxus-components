import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Present tabular data with native table semantics", async ({ page }) => {
  await page.goto("/component/block/?name=table&variant=main");
  await expect(page.getByRole("table", { name: "Invoice summary" }).getByRole("cell")).toHaveText(["INV-001", "$25"]);
});
