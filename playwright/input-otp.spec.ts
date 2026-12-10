import { expect, test } from "@playwright/test";

test("Enter a numeric one-time password", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=input_otp");
  const input = page.getByRole("textbox", { name: "Verification code" });
  await input.fill("12a345");
  await expect(input).toHaveValue("12345");
  await input.press("End");
  await input.press("6");
  await expect(input).toHaveValue("123456");
});
