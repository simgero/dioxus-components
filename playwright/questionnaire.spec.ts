import { expect, test } from "@playwright/test";

test("Collect answers to a sequence of questions", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=questionnaire");
  await page.getByRole("radio", { name: "Email" }).check();
  await page.getByRole("button", { name: "Next question" }).click();
  await expect(page.getByRole("textbox", { name: "Extra notes" })).toBeVisible();
  await page.getByRole("button", { name: "Finish" }).click();
  await expect(page.getByText("Answers submitted", { exact: true }).first()).toBeVisible();
});
