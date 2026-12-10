import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Display source code with an optional filename and copy action", async ({ page }) => {
  await page.goto("/component/block/?name=code_block&variant=main");
  const example = page.getByRole("figure", { name: "hello.rs" });
  await expect(example.locator("code")).toHaveText("fn main() {}");
  await expect(example.getByRole("button", { name: "Copy code" })).toBeVisible();
});
