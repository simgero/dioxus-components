import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Enter a numeric one-time password", async ({ page }) => {
  await page.goto("/component/block/?name=input_otp&variant=main");
  const input = page.getByRole("textbox", { name: "Verification code" });
  await input.fill("12a345");
  await expect(input).toHaveValue("12345");
  await input.press("End");
  await input.press("6");
  await expect(input).toHaveValue("123456");
});
