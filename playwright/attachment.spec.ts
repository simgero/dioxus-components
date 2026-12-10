import { expect, test } from "@playwright/test";

test("Present an attached file with metadata and actions", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=attachment");
  await expect(page.getByRole("list", { name: "Files" }).getByRole("link", { name: "Download invoice" })).toHaveAttribute("download", "invoice.txt");
});
