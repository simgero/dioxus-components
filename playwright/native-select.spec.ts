import { expect, test } from "@playwright/test";

test("Choose an option using the native platform picker", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=native_select");
  const picker = page.getByRole("combobox", { name: "Display units" });
  await picker.selectOption("mi");
  await expect(picker).toHaveValue("mi");
});
