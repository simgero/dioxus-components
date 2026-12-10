import { expect, test } from "@playwright/test";

test("Browse a sequence of slides with labelled controls", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=carousel");
  const gallery = page.getByRole("region", { name: "Seasonal highlights" });
  await expect(gallery.getByRole("button", { name: "Previous slide" })).toBeDisabled();
  await gallery.getByRole("button", { name: "Next slide" }).click();
  await expect(gallery.getByText("Summer garden")).toBeVisible();
});
