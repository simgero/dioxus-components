import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Choose an option using the native platform picker", async ({ page }) => {
  await page.goto("/component/block/?name=native_select&variant=main");
  const picker = page.getByRole("combobox", { name: "Display units" });
  await picker.selectOption("mi");
  await expect(picker).toHaveValue("mi");
});
