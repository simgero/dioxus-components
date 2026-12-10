import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Resize adjacent panels by dragging the divider or using the keyboard", async ({ page }) => {
  await page.goto("/component/block/?name=resizable&variant=main");
  const divider = page.getByRole("separator", { name: "Sidebar width" });
  await divider.press("ArrowRight");
  await expect(divider).toHaveAttribute("aria-valuenow", "55");
  await divider.press("Home");
  await expect(divider).toHaveAttribute("aria-valuenow", "10");
});
