import { expect, test } from "@playwright/test";

test("Combine a form control with adjacent actions or context", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=input_group");
  await page.getByRole("group", { name: "Website" }).getByRole("textbox").fill("example.org");
  await expect(page.getByRole("textbox", { name: "Domain" })).toHaveValue("example.org");
});
