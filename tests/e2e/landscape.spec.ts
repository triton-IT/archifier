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

test("le portail s'ouvre sur les value streams", async ({ page }) => {
  await loadDemo(page);
  const views = page.getByRole("group", {
    name: "Représentation de l'entreprise",
  });
  await expect(views.getByRole("button", { name: "Value streams" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(views.getByRole("button", { name: "Capacités" })).toHaveAttribute(
    "aria-pressed",
    "false",
  );
  await expect(page.locator(".landscape-value-stream").first()).toBeVisible();
});

test("la fiche value stream expose sa couverture capacitaire", async ({ page }) => {
  await loadDemo(page);
  await page.locator(".landscape-value-stream").first().click();
  await expect(
    page.getByRole("heading", { name: "Couverture capacitaire" }),
  ).toBeVisible();
  await expect(page.getByText(/Périmètre :/)).toBeVisible();
  await expect(page.locator(".context-icon").first()).toBeVisible();
});

test("un glisser déplace un nœud du contexte système sans sélectionner le texte", async ({
  page,
}) => {
  await loadDemo(page);
  await page.locator(".landscape-value-stream").first().click();
  await expect(
    page.getByRole("heading", { name: "Système · contexte visuel" }),
  ).toBeVisible();

  const node = page.locator(".entity-context-svg .context-node").first();
  const rect = node.locator("rect").first();
  const before = await rect.getAttribute("x");
  const url = page.url();
  const label = node.locator(".map-node-label").first();
  const box = await label.boundingBox();
  if (!box) throw new Error("nœud sans boîte");

  await page.mouse.move(box.x + 3, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + 90, box.y + box.height / 2 + 30, {
    steps: 8,
  });
  await page.mouse.up();

  await expect.poll(() => rect.getAttribute("x")).not.toBe(before);
  expect(
    await page.evaluate(() => window.getSelection()?.toString() ?? ""),
  ).toBe("");
  expect(page.url()).toBe(url);

  // Un clic simple continue d'ouvrir la fiche.
  await page.locator(".entity-context-svg .context-node").nth(1).click();
  await expect.poll(() => page.url()).not.toBe(url);
});

test("la fiche value stream expose une aide contextuelle", async ({ page }) => {
  await loadDemo(page);
  await page.locator(".landscape-value-stream").first().click();

  const trigger = page.getByLabel(/^Aide : Qu'est-ce qu'un value stream/);
  await trigger.click();

  const panel = page.getByRole("note");
  await expect(panel).toBeVisible();
  await expect(
    panel.getByRole("heading", { name: "Qu'est-ce qu'un value stream ?" }),
  ).toBeVisible();
  await expect(panel.getByText("Son périmètre")).toBeVisible();
  await expect(panel.getByText(/les produits contribuent/)).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
});

test("la capability map se filtre par value stream", async ({ page }) => {
  await loadDemo(page);
  const views = page.getByRole("group", {
    name: "Représentation de l'entreprise",
  });
  await views.getByRole("button", { name: "Capacités" }).click();
  await page.locator(".landscape-capability-link").first().click();
  await expect(
    page.getByRole("heading", { name: "Capability map" }),
  ).toBeVisible();
  await expect(page.locator(".entity-kind")).toContainText("Capacité");
  await expect(page.getByRole("heading", { name: "Identité" })).toBeVisible();
  const selector = page.getByLabel("Value stream de lecture");
  await selector.click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(page.getByText(/Périmètre :/)).toBeVisible();
});

test("le portail mène à la vue Produits de l'Explorer", async ({ page }) => {
  await loadDemo(page);
  await expect(page.getByText(/Référentiel ·/)).toBeVisible();
  await page.getByRole("link", { name: "Vue Produits" }).click();
  await expect(page).toHaveURL(/#\/explore\?type=product/);
  await expect(
    page.getByRole("heading", { name: "Produits" }),
  ).toBeVisible();
});

test("la navigation principale expose trois destinations et un menu secondaire", async ({
  page,
}) => {
  await page.goto(BASE + "/#/");
  const nav = page.getByRole("navigation", { name: "Navigation principale" });
  await expect(
    nav.getByRole("link", { name: "Vue d'ensemble" }),
  ).toHaveAttribute("aria-current", "page");
  await expect(nav.getByRole("link", { name: "Explorer" })).toBeVisible();
  await expect(nav.getByRole("link", { name: "Carte" })).toBeVisible();
  await expect(nav.getByRole("link", { name: "Atelier" })).toHaveCount(0);

  await page.locator('summary[aria-label="Plus d\'espaces"]').click();
  await expect(page.getByRole("link", { name: "Atelier" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Organisation" })).toBeVisible();
  await expect(
    page.getByRole("link", { name: "Business units" }),
  ).toHaveCount(0);
});

test("le contexte d'architecture persiste après rechargement", async ({
  page,
}) => {
  await loadDemo(page);
  await page.locator("summary.date-trigger").click();
  const panel = page.locator(".date-panel");
  await expect(panel).toBeVisible();
  await panel.getByLabel("Date de référence").fill("2027-07-01");
  await panel.getByLabel("Date de référence").press("Tab");

  await page.reload();
  await page.locator("summary.date-trigger").click();
  await expect(
    page.locator(".date-panel").getByLabel("Date de référence"),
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
  await expect(page.locator(".map-node-icon").first()).toBeVisible();
  await page.locator("summary.map-chip", { hasText: "Calques" }).click();
  await expect(page.locator(".map-lens-toggle.primary")).toContainText(
    "Parcours de valeur",
  );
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
  await page.locator("summary.scope-trigger").click();
  await page.getByLabel("Géographie").click();
  await expect(page.getByRole("option", { name: /Europe/ })).toBeVisible();
});

test("la carte suit le doigt et se zoome au pincement", async ({ page }) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/map");
  const svg = page.locator("svg.map-svg");
  await expect(svg).toBeVisible();

  const viewBox = async () =>
    ((await svg.getAttribute("viewBox")) ?? "").split(" ").map(Number);
  const box = await svg.boundingBox();
  if (!box) throw new Error("carte sans dimensions");
  const cx = box.x + box.width / 2;
  const cy = box.y + box.height / 2;

  // Événements pointeur synthétiques : le navigateur enverrait exactement ce
  // flux au doigt, sans dépendre du pilotage tactile de Playwright.
  const gestures = (events: Array<[string, number, number, number]>) =>
    page.evaluate((events) => {
      const target = document.querySelector("svg.map-svg");
      if (!target) throw new Error("carte absente");
      for (const [type, pointerId, clientX, clientY] of events) {
        target.dispatchEvent(
          new PointerEvent(type, {
            bubbles: true,
            cancelable: true,
            composed: true,
            pointerId,
            pointerType: "touch",
            isPrimary: pointerId === 1,
            button: 0,
            buttons: type === "pointerup" ? 0 : 1,
            clientX,
            clientY,
          }),
        );
      }
    }, events);

  const before = await viewBox();
  await gestures([
    ["pointerdown", 1, cx, cy],
    ["pointermove", 1, cx + 120, cy],
    ["pointerup", 1, cx + 120, cy],
  ]);
  const afterPan = await viewBox();
  expect(afterPan[0]).toBeLessThan(before[0]);

  await gestures([
    ["pointerdown", 11, cx - 50, cy],
    ["pointerdown", 12, cx + 50, cy],
    ["pointermove", 11, cx - 100, cy],
    ["pointermove", 12, cx + 100, cy],
    ["pointerup", 11, cx - 100, cy],
    ["pointerup", 12, cx + 100, cy],
  ]);
  const afterPinch = await viewBox();
  expect(afterPinch[2]).toBeLessThan(afterPan[2] * 0.8);
});

test("le pincement du pavé tactile zoome la carte, pas la page", async ({ page }) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/map");
  const svg = page.locator("svg.map-svg");
  await expect(svg).toBeVisible();

  const viewBoxWidth = async () =>
    Number(((await svg.getAttribute("viewBox")) ?? "").split(" ")[2]);
  const before = await viewBoxWidth();

  // Chrome/Edge signalent un pincement du pavé tactile comme un `wheel` avec
  // `ctrlKey`. L'événement doit être consommé par la carte, pas par la page.
  const prevented = await svg.evaluate((element) => {
    const rect = element.getBoundingClientRect();
    const event = new WheelEvent("wheel", {
      bubbles: true,
      cancelable: true,
      ctrlKey: true,
      deltaY: -10,
      clientX: rect.left + rect.width / 2,
      clientY: rect.top + rect.height / 2,
    });
    return !element.dispatchEvent(event);
  });

  expect(prevented).toBe(true);
  expect(await viewBoxWidth()).toBeLessThan(before);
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
