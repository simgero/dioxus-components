import { expect, test } from "@playwright/test";

test("Resize adjacent panels by dragging the divider or using the keyboard", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=resizable");
  const divider = page.getByRole("separator", { name: "Sidebar width" });
  await divider.press("ArrowRight");
  await expect(divider).toHaveAttribute("aria-valuenow", "55");
  await divider.press("Home");
  await expect(divider).toHaveAttribute("aria-valuenow", "10");
});
