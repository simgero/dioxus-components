import { expect, test } from "@playwright/test";

test("Group related actions under an accessible name", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=button_group");
  await expect(page.getByRole("group", { name: "History" }).getByRole("button")).toHaveText(["Undo", "Redo"]);
});
