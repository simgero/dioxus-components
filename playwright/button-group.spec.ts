import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Group related actions under an accessible name", async ({ page }) => {
  await page.goto("/component/block/?name=button_group&variant=main");
  await expect(page.getByRole("group", { name: "History" }).getByRole("button")).toHaveText(["Undo", "Redo"]);
});
