import { test, expect } from "@playwright/test";

test("changing page scrolls to top, changing filters keeps position", async ({ page }) => {
  await page.goto("/index.html#/explore?type=product");
  await expect(
    page.getByRole("heading", { name: "Produits", exact: true }),
  ).toBeVisible();

  // Contenu artificiellement haut : le document doit rester défilable quel que
  // soit le jeu de données local.
  await page.evaluate(() => {
    document.body.style.minHeight = "4000px";
    window.scrollTo(0, 1200);
  });
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);

  await page.locator('a[href="#/map"]').first().click();
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);

  await page.locator('a[href="#/explore"]').first().click();
  await expect(
    page.getByRole("heading", { name: "Explorer", exact: true }),
  ).toBeVisible({ timeout: 15_000 });
  await page.evaluate(() => {
    window.location.hash = "#/explore?type=product";
  });
  await expect(
    page.getByRole("heading", { name: "Produits", exact: true }),
  ).toBeVisible({ timeout: 15_000 });
  await page.evaluate(() => window.scrollTo(0, 1200));
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);

  // Même chemin, autres paramètres : la page ne doit pas remonter.
  await page.evaluate(() => {
    window.location.hash = "#/explore?type=product&q=api";
  });
  await page.waitForTimeout(200);
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
});
