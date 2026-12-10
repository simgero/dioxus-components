import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });

test("Browse a sequence of slides with labelled controls", async ({ page }) => {
  await page.goto("/component/block/?name=carousel&variant=main");
  const gallery = page.getByRole("region", { name: "Seasonal highlights" });
  await expect(gallery.getByRole("button", { name: "Previous slide" })).toBeDisabled();
  await gallery.getByRole("button", { name: "Next slide" }).click();
  await expect(gallery.getByText("Summer garden")).toBeVisible();
});
