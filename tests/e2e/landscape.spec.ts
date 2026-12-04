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

test("le portail mène au portefeuille de produits", async ({ page }) => {
  await loadDemo(page);
  await expect(page.getByText(/Référentiel ·/)).toBeVisible();
  await page.getByRole("link", { name: "Portefeuille produits" }).click();
  await expect(page).toHaveURL(/#\/products/);
  await expect(page.getByRole("heading", { name: "Produits" })).toBeVisible();
});

test("le contexte d'architecture persiste après rechargement", async ({
  page,
}) => {
  await loadDemo(page);
  await page.locator("summary.context-trigger").click();
  const panel = page.locator(".context-panel");
  await expect(panel).toBeVisible();
  await panel.getByLabel("Date de référence").fill("2027-07-01");
  await panel.getByLabel("Date de référence").press("Tab");

  await page.reload();
  await page.locator("summary.context-trigger").click();
  await expect(
    page.locator(".context-panel").getByLabel("Date de référence"),
  ).toHaveValue("2027-07-01");
});

test("la carte expose les filtres et la superposition de lentilles", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/map");
  await expect(
    page.getByRole("heading", { name: "Carte de l'entreprise" }),
  ).toBeVisible();
  await page.locator("summary.map-chip", { hasText: "Calques" }).click();
  await expect(page.getByLabel("Type de produit")).toBeVisible();
  await page.getByLabel("Type de produit").selectOption("PLATFORM");
  await expect(page).toHaveURL(/filter=kind/);

  await page.locator("summary.map-chip", { hasText: "Calques" }).click();
  await expect(
    page.locator(".map-lens-toggle", { hasText: "Équipe" }),
  ).toBeVisible();
  await page
    .locator(".map-lens-toggle", { hasText: "Équipe" })
    .locator("input")
    .check();
  await expect(page).toHaveURL(/lens=/);
});

test("une vue porte son état d'architecture", async ({ page }) => {
  await page.goto(BASE + "/#/atelier");
  await page.getByRole("button", { name: /Paysage applicatif/ }).click();
  await page.getByRole("button", { name: "Créer cette vue" }).click();
  const state = page.getByLabel("État d'architecture");
  await expect(state).toHaveValue("AS_IS");
  await state.selectOption("TO_BE");
  await page.reload();
  await expect(page.getByLabel("État d'architecture")).toHaveValue("TO_BE");
  await page.goto(BASE + "/#/library/views");
  await page.getByLabel("État d'architecture").selectOption("TO_BE");
  await expect(page.locator(".cover").first()).toBeVisible();
  await expect(
    page.locator(".cover .badge", { hasText: "To-Be" }).first(),
  ).toBeVisible();
});

test("une géographie se crée et apparaît dans le contexte", async ({ page }) => {
  await page.goto(BASE + "/#/sites");
  await page.getByLabel("Nom de la nouvelle géographie").fill("Europe");
  await page
    .getByLabel("Type de la nouvelle géographie")
    .selectOption("REGION");
  await page.getByRole("button", { name: "Créer" }).click();
  await expect(page.getByLabel("Nom de la géographie").first()).toHaveValue(
    "Europe",
  );

  await page.goto(BASE + "/#/");
  await page.locator("summary.context-trigger").click();
  await expect(page.getByLabel("Géographie")).toContainText("Europe");
});

test("un produit expose son analyse d'impact", async ({ page }) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/map");
  const node = page.locator(".map-node").first();
  await expect(node).toBeVisible();
  await node.click();
  const impact = page.getByRole("button", { name: "Impact" });
  await expect(impact).toBeVisible();
  await impact.click();
  await expect(page.getByText(/Impact au/)).toBeVisible();
});
