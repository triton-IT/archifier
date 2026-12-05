import { test, expect } from "@playwright/test";

test("changing page scrolls to top, changing filters keeps position", async ({ page }) => {
  await page.goto("/index.html#/products");
  await expect(page.getByRole("heading", { name: "Produits" })).toBeVisible();

  // Contenu artificiellement haut : le document doit rester défilable quel que
  // soit le jeu de données local.
  await page.evaluate(() => {
    document.body.style.minHeight = "4000px";
    window.scrollTo(0, 1200);
  });
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);

  await page.locator('a[href="#/map"]').first().click();
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);

  await page.locator('a[href="#/products"]').first().click();
  await expect(page.getByRole("heading", { name: "Produits" })).toBeVisible();
  await page.evaluate(() => window.scrollTo(0, 1200));
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);

  // Même chemin, autres paramètres : la page ne doit pas remonter.
  await page.evaluate(() => {
    window.location.hash = "#/products?q=api";
  });
  await page.waitForTimeout(200);
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
});
