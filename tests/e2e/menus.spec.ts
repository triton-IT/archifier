import { test, expect } from "@playwright/test";

const BASE = process.env.ARCHIFIER_URL ?? "http://127.0.0.1:4173";

test.describe("menus desktop", () => {
  test("le survol ouvre, le clic ne referme pas, la sortie referme", async ({
    page,
  }) => {
    await page.goto(BASE + "/#/");
    const trigger = page.locator("summary.context-trigger");
    const panel = page.locator(".context-panel");
    await expect(panel).toBeHidden();
    await trigger.hover();
    await expect(panel).toBeVisible();
    await trigger.click();
    await expect(panel).toBeVisible();
    await page.mouse.move(10, 800);
    await expect(panel).toBeHidden();
  });
});

test.describe("menus mobile", () => {
  test.use({
    viewport: { width: 390, height: 844 },
    hasTouch: true,
    isMobile: true,
  });

  test("le tap ouvre puis referme le contexte", async ({ page }) => {
    await page.goto(BASE + "/#/");
    const trigger = page.locator("summary.context-trigger");
    const panel = page.locator(".context-panel");
    await expect(panel).toBeHidden();
    await trigger.tap();
    await expect(panel).toBeVisible();
    await trigger.tap();
    await expect(panel).toBeHidden();
  });

  test("le tap ouvre le menu Créer", async ({ page }) => {
    await page.goto(BASE + "/#/products");
    const trigger = page.getByRole("button", { name: "Créer", exact: true });
    const menu = page.locator(".quick-create-menu");
    await expect(menu).toBeHidden();
    await trigger.tap();
    await expect(menu).toBeVisible();
    await trigger.tap();
    await expect(menu).toBeHidden();
  });
});
