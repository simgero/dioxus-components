import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Combine a form control with adjacent actions or context", async ({ page }) => {
  await page.goto("/component/block/?name=input_group&variant=main");
  await page.getByRole("group", { name: "Website" }).getByRole("textbox").fill("example.org");
  await expect(page.getByRole("textbox", { name: "Domain" })).toHaveValue("example.org");
});
