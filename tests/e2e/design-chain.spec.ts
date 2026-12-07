// E2E Playwright — chaîne de conception de l'Atelier (VD-22).
//
// Prérequis : build statique (`.\scripts\build.cmd`), serveur
// (`node scripts\serve.mjs 4173`), puis `npx playwright test tests/e2e`.
// Ce fichier n'est pas exécuté par `cargo test` ; il dérive de la spec, pas du
// code livré. Les sélecteurs sont volontairement sémantiques (texte visible).

import { test, expect } from "@playwright/test";

const BASE = process.env.ARCHIFIER_URL ?? "http://127.0.0.1:4173";

test.beforeEach(async ({ page }) => {
  await page.goto(BASE + "/index.html");
  await page.evaluate(() => localStorage.removeItem("archifier:last_view"));
  await page.goto(BASE + "/#/atelier");
});

test("l'accueil ouvre le portail Vue d'ensemble, jamais un inventaire", async ({
  page,
}) => {
  await page.goto(BASE + "/#/");
  await expect(
    page.getByRole("heading", { name: "Vue d'ensemble" }),
  ).toBeVisible({ timeout: 15_000 });
  await expect(
    page.getByRole("link", { name: "Vue Produits" }),
  ).toBeVisible();
  await expect(page.getByText("Nouveau domaine")).toHaveCount(0);
});

test.fixme(
  "chaîne de conception : déposer, nommer, relier, formaliser, publier",
  async ({ page }) => {
  await page.getByRole("button", { name: /Paysage applicatif/ }).click();
  await page.getByRole("button", { name: "Créer cette vue" }).click();
  await expect(page.getByText(/Enregistré · révision/)).toBeVisible();

  // Déposer un composant (un geste).
  await page.locator(".palette-entry", { hasText: "Composant applicatif" }).first().click();
  // Nommer sur place (inspecteur, non bloquant).
  const name = page.locator(".inspector input").first();
  await name.fill("Pricing");
  await name.press("Enter");
  // Formaliser : le type et l'espace responsable sont proposés.
  await page.getByRole("button", { name: "Formaliser" }).click();
  await expect(page.getByText("VALIDÉ")).toBeVisible();

  // Second composant, formalisé.
  await page.locator(".palette-entry", { hasText: "Composant applicatif" }).first().click();
  await page.locator(".inspector input").first().fill("Encaissement");
  await page.locator(".inspector input").first().press("Enter");
  await page.getByRole("button", { name: "Formaliser" }).click();

  // Relier : uniquement les relations autorisées.
  await page.getByRole("button", { name: "Relation", exact: true }).click();
  await page.locator(".node", { hasText: "Pricing" }).click({ force: true });
  await page.locator(".node", { hasText: "Encaissement" }).click({ force: true });
  await expect(page.getByRole("region", { name: "Relier" })).toBeVisible();
  await page.locator(".relation-bar select").selectOption({ index: 0 });
  await page.getByRole("button", { name: "Relier", exact: true }).click();
  await expect(page.locator(".edge")).toHaveCount(1);

  // Frontière et port.
  await page.getByRole("button", { name: "Zone de domaine" }).click();
  await page.locator(".zone-domain").last().click();
  await page.locator(".inspector select").selectOption({ label: "Payment API" });
  await page.getByRole("button", { name: "Rattacher une interface" }).click();
  await expect(page.locator(".port")).toHaveCount(1);

  // Curseur temporel : état lisible sans fiche.
  await page.locator(".temporal-input").fill("2027-08-01");
  await expect(page.locator(".node-state")).toContainText("Expirée");

  // Publier (après avoir retiré les croquis restants).
  for (const draft of await page.locator(".draft").all()) {
    await draft.click();
    await page.getByRole("button", { name: "Retirer de la vue" }).click();
  }
  await page.getByRole("button", { name: "Publier" }).click();
  await expect(page.getByText("Publié")).toBeVisible();

  // Lien partagé : posture lecture, cadrage et curseur restitués.
  await page.getByRole("button", { name: "Copier le lien" }).click();
  const shared = await page.locator(".banner.info input").inputValue();
  await page.goto(shared);
  await expect(page.getByRole("link", { name: "Modifier" })).toBeVisible();
  await expect(page.locator(".temporal-input")).toHaveValue("2027-08-01");
  await expect(page.locator(".palette")).toHaveCount(0);

  // Bibliothèque et Contrôle : espaces secondaires.
  await page.getByRole("link", { name: "Bibliothèque" }).click();
  await expect(page.locator(".cover").first()).toBeVisible();
  await page.getByRole("link", { name: "Contrôle" }).click();
  await expect(page.getByRole("link", { name: "Inventaire" })).toBeVisible();
  await expect(page.getByRole("button", { name: /Créer/ })).toHaveCount(0);
});

test("la palette et les croquis affichent les icônes de type", async ({ page }) => {
  await page.getByRole("button", { name: /Paysage applicatif/ }).click();
  await page.getByRole("button", { name: "Créer cette vue" }).click();
  await expect(page.locator(".palette-entry-icon").first()).toBeVisible();
  await page
    .locator(".palette-entry", { hasText: "Composant applicatif" })
    .first()
    .click();
  await expect(page.locator(".draft-icon").first()).toBeVisible();
});

test("le pincement du pavé tactile zoome le schéma, pas la page", async ({ page }) => {
  await page.getByRole("button", { name: /Paysage applicatif/ }).click();
  await page.getByRole("button", { name: "Créer cette vue" }).click();
  const canvas = page.locator("svg.canvas");
  await expect(canvas).toBeVisible();
  const stage = canvas.locator("g").first();
  const before = await stage.getAttribute("transform");

  const prevented = await canvas.evaluate((element) => {
    const event = new WheelEvent("wheel", {
      bubbles: true,
      cancelable: true,
      ctrlKey: true,
      deltaY: -10,
    });
    return !element.dispatchEvent(event);
  });

  expect(prevented).toBe(true);
  expect(await stage.getAttribute("transform")).not.toBe(before);
});

test("un glisser déplace un nœud du schéma et persiste sa position", async ({
  page,
}) => {
  await page.getByRole("button", { name: /Paysage applicatif/ }).click();
  await page.getByRole("button", { name: "Créer cette vue" }).click();
  await page
    .locator(".palette-entry", { hasText: "Composant applicatif" })
    .first()
    .click();
  const name = page.locator(".inspector input").first();
  await name.fill("Pricing");
  await name.press("Enter");
  await page.getByRole("button", { name: "Formaliser" }).click();

  const canvas = page.locator("svg.canvas");
  await expect(canvas).toBeVisible();
  const node = canvas.locator(".node").first();
  await expect(node).toBeVisible();
  const before = await node.getAttribute("transform");
  const box = await node.boundingBox();
  if (!box) throw new Error("nœud sans boîte");

  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(
    box.x + box.width / 2 + 80,
    box.y + box.height / 2 + 40,
    { steps: 6 },
  );
  await page.mouse.up();

  const moved = await node.getAttribute("transform");
  expect(moved).not.toBe(before);
  expect(
    await page.evaluate(() => window.getSelection()?.toString() ?? ""),
  ).toBe("");

  // Le déplacement est commité par le bus de commandes puis sauvegardé.
  await expect(page.getByText(/Enregistré · révision/)).toBeVisible();
  await page.reload();
  await expect(page.locator("svg.canvas .node").first()).toHaveAttribute(
    "transform",
    moved!,
  );
});

test("DSG-001 : formaliser sans type est refusé et laisse le croquis", async ({ page }) => {
  await page.getByRole("button", { name: "Créer cette vue" }).click();
  await page.locator(".palette-entry", { hasText: "Composant applicatif" }).first().click();
  await page.locator(".inspector select").first().selectOption("");
  await page.getByRole("button", { name: "Formaliser" }).click();
  await expect(page.locator(".banner.error")).toContainText("DSG-001");
  await expect(page.locator(".draft")).toHaveCount(3); // 2 du modèle + 1 posé
});

test("DSG-003 : publier avec des croquis est refusé", async ({ page }) => {
  await page.getByRole("button", { name: "Créer cette vue" }).click();
  await page.getByRole("button", { name: "Publier" }).click();
  await expect(page.locator(".banner.error")).toContainText("DSG-003");
});

test("les routes arch:// connues restent résolues", async ({ page }) => {
  await page.goto(BASE + "/#/library/stories");
  await expect(
    page.getByRole("heading", { name: "Bibliothèque" }),
  ).toBeVisible();
  await expect(page.getByText("Page introuvable")).toHaveCount(0);
});
