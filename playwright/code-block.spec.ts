import { expect, test } from "@playwright/test";

test("Display source code with an optional filename and copy action", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=code_block");
  const example = page.getByRole("figure", { name: "hello.rs" });
  await expect(example.locator("code")).toHaveText("fn main() {}");
  await expect(example.getByRole("button", { name: "Copy code" })).toBeVisible();
});
