import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Present an attached file with metadata and actions", async ({ page }) => {
  await page.goto("/component/block/?name=attachment&variant=main");
  await expect(page.getByRole("list", { name: "Files" }).getByRole("link", { name: "Download invoice" })).toHaveAttribute("download", "invoice.txt");
});
