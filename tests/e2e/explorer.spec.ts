import { test, expect } from "@playwright/test";

const BASE = process.env.ARCHIFIER_URL ?? "http://127.0.0.1:4173";

async function loadDemo(page) {
  await page.goto(BASE + "/#/");
  await expect(
    page.locator(".landscape-empty, #enterprise-landscape-title"),
  ).toBeVisible({ timeout: 15_000 });
  const load = page.getByRole("button", {
    name: /Charger le référentiel d'exemple/i,
  });
  if ((await load.count()) > 0) {
    await load.click();
  }
  await expect(page.locator("#enterprise-landscape-title")).toBeVisible({
    timeout: 15_000,
  });
}

test("l'Explorer liste les types et filtre les favoris par utilisateur", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/explore");

  await expect(
    page.getByRole("heading", { name: "Explorer", exact: true }),
  ).toBeVisible();
  const tabs = page.locator(".explorer-tabs");
  await expect(tabs.getByRole("link", { name: /Produits/ })).toBeVisible();
  await expect(tabs.getByRole("link", { name: /Équipes/ })).toBeVisible();
  await expect(page.locator(".explorer-group").first()).toBeVisible();

  const firstCard = page.locator(".explorer-card").first();
  await firstCard.locator(".favorite-btn").click();
  await page
    .locator(".explorer-personal")
    .getByRole("link", { name: "Favoris" })
    .click();
  await expect(page).toHaveURL(/view=FAVORITES/);
  await expect(page.locator(".explorer-card")).toHaveCount(1);

  await page.locator(".user-select").selectOption("u2");
  await expect(page.locator(".explorer-card")).toHaveCount(0);
  await page.locator(".user-select").selectOption("u1");
  await expect(page.locator(".explorer-card")).toHaveCount(1);
});

test("Mes responsabilités est dérivé de l'appartenance aux équipes", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/explore?view=MINE");
  await expect(page.locator(".explorer-card").first()).toBeVisible();
  await expect(
    page.locator(".explorer-group").getByRole("heading", {
      name: "Produits",
      exact: true,
    }),
  ).toBeVisible();
});

test("une vue Produits peut être sauvegardée et rejouée", async ({ page }) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/explore?type=product&criticality=CRITICAL");
  const saved = page.locator(".explorer-saved");
  await saved.locator("summary").click();
  await saved.locator("input").fill("Produits critiques");
  await saved.getByRole("button", { name: "Enregistrer" }).click();
  await expect(saved.locator(".explorer-saved-list a")).toHaveCount(1);
  await saved.getByRole("link", { name: "Produits critiques" }).click();
  await expect(page).toHaveURL(/saved=/);
  await expect(page.locator(".product-card").first()).toBeVisible();
});

test("la fiche équipe permet de rattacher un membre", async ({ page }) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/explore?type=team");
  await page.locator(".explorer-card").first().getByRole("link", { name: "Ouvrir" }).click();
  await expect(
    page.getByRole("heading", { name: "Membres", exact: true }),
  ).toBeVisible();
  const add = page.locator(".team-member-add");
  await add.locator("select").selectOption("u2");
  await add.getByRole("button", { name: "Ajouter" }).click();
  await expect(page.locator(".team-member-list")).toContainText("Samir Benali");
});

test("un filtre de type de fiche masque le schéma et les conteneurs", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/products");
  await page.locator('a[href^="#/products/"]').first().click();
  await expect(page.locator(".entity-context-svg .context-node").first()).toBeVisible();

  const chip = page.locator(
    '.diagram-filter-chip[data-type-key="map:application"]',
  );
  await expect(chip).toHaveAttribute("aria-pressed", "true");
  const nodesBefore = await page.locator(".entity-context-svg .context-node").count();
  await chip.click();
  await expect(chip).toHaveAttribute("aria-pressed", "false");
  await expect
    .poll(async () => page.locator(".entity-context-svg .context-node").count())
    .toBeLessThan(nodesBefore);

  const panel = page
    .locator(".entity-rail .card")
    .filter({ has: page.getByRole("heading", { name: "Applications utilisées" }) });
  await expect(panel).toBeHidden();
});

test("la fiche produit renvoie au Contrôle filtré sans liste d'anomalies", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/products");
  await page.locator('a[href^="#/products/"]').first().click();
  await expect(page.getByRole("heading", { name: "Qualité" })).toBeVisible();
  await expect(page.locator(".entity-page .anomaly-list")).toHaveCount(0);

  await page.getByRole("link", { name: "Ouvrir dans le Contrôle" }).click();
  await expect(page).toHaveURL(/#\/control\?object=/);
  await expect(page.getByText(/Vue filtrée sur un objet/)).toBeVisible();
});
