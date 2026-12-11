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

test("la fiche value stream résume sa couverture et renvoie à l'analyse", async ({
  page,
}) => {
  await loadDemo(page);
  await page.locator(".landscape-value-stream").first().click();
  await expect(
    page.getByRole("heading", { name: "Couverture capacitaire" }),
  ).toBeVisible();
  await expect(page.getByText(/Périmètre :/)).toBeVisible();
  await expect(page.locator(".context-icon").first()).toBeVisible();

  await page.getByRole("link", { name: "Analyser la couverture" }).click();
  await expect(page).toHaveURL(/#\/analysis\?vs=/);
  await expect(
    page.getByRole("heading", { name: "Couverture capacitaire" }),
  ).toBeVisible();
});

test("les inventaires sont repliés et les relations restent ouvertes", async ({
  page,
}) => {
  await loadDemo(page);
  await page.locator(".landscape-value-stream").first().click();
  await expect(
    page.getByRole("heading", { name: "Système · contexte visuel" }),
  ).toBeVisible();

  const inventory = page
    .locator(".card.inventory")
    .filter({ has: page.getByRole("heading", { name: "Produits contributeurs" }) });
  await expect(inventory.locator("details")).not.toHaveAttribute("open", "");
  await expect(inventory.locator("summary")).toContainText(/\d+/);
  await expect(inventory.locator(".detail-list")).toBeHidden();

  await inventory.locator("summary").click();
  await expect(inventory.locator("details")).toHaveAttribute("open", "");
  await expect(inventory.locator(".detail-list")).toBeVisible();

  const stages = page
    .locator(".card")
    .filter({ has: page.getByRole("heading", { name: "Étapes ordonnées" }) });
  await expect(stages.locator(".stage-list")).toBeVisible();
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

test("la capability map se filtre par value stream depuis Analyse", async ({
  page,
}) => {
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

  await page.getByRole("link", { name: "Analyser la capability map" }).click();
  await expect(page).toHaveURL(/#\/analysis\?capability=/);
  await expect(
    page.getByRole("heading", { name: "Couverture capacitaire" }),
  ).toBeVisible();
  const selector = page.getByLabel("Value stream de lecture");
  await selector.click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(page.getByText(/Périmètre :/)).toBeVisible();
});

test("le Contrôle filtre par value stream", async ({ page }) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/control");
  const selector = page.getByLabel("Value stream de lecture");
  await expect(selector).toBeVisible();
  await selector.click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#\/control\?vs=/);
  await expect(page.getByText(/Périmètre appliqué/)).toBeVisible();
});

test("une décision qualité se règle et persiste après rechargement", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/control");
  const decision = page.locator(".quality-decision").first();
  await expect(decision).toBeVisible();
  await decision.selectOption("ACKNOWLEDGED");
  await expect(decision).toHaveValue("ACKNOWLEDGED");
  await expect(page.getByText(/acquittée\(s\)/)).toBeVisible();

  const acknowledgedRow = page.locator(".anomaly.quality-acknowledged").first();
  await expect(acknowledgedRow).toBeVisible();
  await page.getByLabel("Masquer les acquittées").check();
  await expect(acknowledgedRow).toBeHidden();
  await page.getByLabel("Masquer les acquittées").uncheck();
  await expect(acknowledgedRow).toBeVisible();

  const editor = page.locator(".quality-editor").first();
  await editor.locator("summary").click();
  await editor.getByLabel("Propriétaire").fill("Architecte test");
  await editor.getByLabel("Note").fill("Arbitrage test");
  await editor.getByRole("button", { name: "Enregistrer la décision" }).click();

  await page.reload();
  await expect(page.locator(".quality-decision").first()).toHaveValue(
    "ACKNOWLEDGED",
  );
  const reloadedEditor = page.locator(".quality-editor").first();
  await reloadedEditor.locator("summary").click();
  await expect(reloadedEditor.getByLabel("Propriétaire")).toHaveValue(
    "Architecte test",
  );
  await expect(reloadedEditor.getByLabel("Note")).toHaveValue("Arbitrage test");
  await expect(reloadedEditor.locator(".quality-history li").first()).toBeVisible();

  await page.getByRole("link", { name: "Décisions" }).click();
  await expect(page).toHaveURL(/#\/control\/decisions/);
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();
  await page
    .getByLabel("Filtrer les décisions par statut")
    .selectOption("ACKNOWLEDGED");
  await expect(
    page.locator(".decisions-table tbody tr.quality-acknowledged").first(),
  ).toBeVisible();
  await page.locator(".quality-owners summary").first().click();
  await expect(page.locator(".quality-owners li").first()).toBeVisible();
  const stats = page.locator(".quality-stats").first();
  await stats.locator("summary").click();
  await expect(stats.getByRole("heading", { name: "Business unit" })).toBeVisible();
  await page
    .getByLabel("Filtrer les décisions par propriétaire")
    .selectOption("Architecte test");
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();
  await page
    .getByLabel("Filtrer les décisions par code")
    .selectOption({ index: 1 });
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();
  await page
    .getByLabel("Filtrer les décisions par échéance")
    .selectOption("NONE");
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();
  await page.locator(".quality-advanced-filters summary").click();
  await page
    .getByLabel("Filtrer les décisions par business unit")
    .selectOption({ index: 1 });
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();
  await page
    .getByLabel("Filtrer les décisions par mise à jour")
    .selectOption("WEEK");
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();

  await page
    .getByLabel("Intervalle de revue par défaut")
    .selectOption("30");
  await expect(page.getByLabel("Intervalle de revue par défaut")).toHaveValue(
    "30",
  );

  const downloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exporter CSV" }).click();
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toMatch(
    /archifier-decisions-\d{4}-\d{2}-\d{2}\.csv/,
  );

  const tsvPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exporter tableur" }).click();
  const tsv = await tsvPromise;
  expect(tsv.suggestedFilename()).toMatch(
    /archifier-decisions-\d{4}-\d{2}-\d{2}\.tsv/,
  );

  await page.getByRole("link", { name: "Anomalies" }).click();
  const anomaliesDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exporter CSV" }).click();
  const anomaliesDownload = await anomaliesDownloadPromise;
  expect(anomaliesDownload.suggestedFilename()).toMatch(
    /archifier-anomalies-\d{4}-\d{2}-\d{2}\.csv/,
  );

  const anomaliesTsvPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exporter tableur" }).click();
  const anomaliesTsv = await anomaliesTsvPromise;
  expect(anomaliesTsv.suggestedFilename()).toMatch(
    /archifier-anomalies-\d{4}-\d{2}-\d{2}\.tsv/,
  );

  const reportPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Rapport qualité consolidé" }).click();
  const report = await reportPromise;
  expect(report.suggestedFilename()).toMatch(
    /archifier-rapport-qualite-\d{4}-\d{2}-\d{2}\.md/,
  );

  const reportCsvPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Rapport qualité CSV" }).click();
  const reportCsv = await reportCsvPromise;
  expect(reportCsv.suggestedFilename()).toMatch(
    /archifier-rapport-qualite-\d{4}-\d{2}-\d{2}\.csv/,
  );

  const reportTsvPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Rapport qualité TSV" }).click();
  const reportTsv = await reportTsvPromise;
  expect(reportTsv.suggestedFilename()).toMatch(
    /archifier-rapport-qualite-\d{4}-\d{2}-\d{2}\.tsv/,
  );

  await page.getByRole("link", { name: "Exports" }).click();
  await expect(page.getByText("Historique des exports qualité")).toBeVisible();
  await expect(page.locator(".link-list li").first()).toBeVisible();
  const historyPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exporter l'historique" }).click();
  const history = await historyPromise;
  expect(history.suggestedFilename()).toMatch(
    /archifier-exports-\d{4}-\d{2}-\d{2}\.csv/,
  );
  await page.getByRole("button", { name: "Effacer l'historique" }).click();
  await expect(page.getByText("Aucun export qualité enregistré.")).toBeVisible();
});

test("une dérogation échue est signalée", async ({ page }) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/control");
  await page.locator(".quality-decision").first().selectOption("WAIVED");

  const editor = page.locator(".quality-editor").first();
  await editor.locator("summary").click();
  await editor.getByLabel("Propriétaire").fill("Julia Rossi");
  const dueInput = editor.getByLabel(/Échéance de revue/);
  await expect(dueInput).toHaveValue(/^\d{4}-\d{2}-\d{2}$/);
  await expect(editor.getByRole("button", { name: "+30 j" })).toBeVisible();
  await dueInput.fill("2020-01-01");
  await editor.getByRole("button", { name: "Enregistrer la décision" }).click();
  await expect(page.getByText("Dérogation à revoir").first()).toBeVisible();
  await expect(page.locator(".nav-alert").first()).toBeVisible();
  await expect(page.locator(".quality-banner")).toBeVisible();
  await expect(page.getByText(/dérogation\(s\) à revoir/).first()).toBeVisible();
  await expect(page.locator(".notification-count")).toBeVisible();
  await page.getByRole("button", { name: "Notifications qualité" }).click();
  await expect(page.locator(".notification-panel")).toBeVisible();
  await page
    .getByLabel("Filtrer les notifications")
    .selectOption("UNREAD");
  await expect(page.locator(".notification-panel li").first()).toBeVisible();
  await page.getByRole("button", { name: "Marquer lu" }).first().click();
  await expect(page.locator(".notification-count")).toHaveCount(0);
  await expect(
    page.getByText("Aucune notification dans ce filtre."),
  ).toBeVisible();
  await page.locator(".notification-backdrop").click();
  await expect(page.locator(".notification-panel")).toHaveCount(0);
  await page.getByLabel("Seulement les dérogations à revoir").check();
  await expect(page.locator(".anomaly.quality-overdue").first()).toBeVisible();

  await page.reload();
  await expect(page.getByText("Dérogation à revoir").first()).toBeVisible();
  await page.getByRole("link", { name: "Décisions" }).click();
  await page.getByLabel("Seulement les dérogations à revoir").check();
  await expect(page.locator(".decisions-table tbody tr.quality-overdue").first()).toBeVisible();

  await page.goto(BASE + "/#/");
  const qualityCard = page.getByRole("link", { name: /Qualité/ }).first();
  await expect(qualityCard).toBeVisible();
  await expect(qualityCard).toContainText(/1 à revoir/);
  await qualityCard.click();
  await expect(page).toHaveURL(/#\/control\/decisions\?overdue=1/);
  await expect(
    page.getByLabel("Seulement les dérogations à revoir"),
  ).toBeChecked();
  await page.locator(".quality-advanced-filters summary").click();
  await page.getByLabel("Revue à partir du").fill("2020-01-01");
  await page.getByLabel("Revue jusqu'au").fill("2020-01-01");
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();

  await page
    .getByRole("button", {
      name: "Reporter les dérogations à revoir selon la politique",
    })
    .click();
  await expect(page.getByText("Dérogation à revoir")).toHaveCount(0);
  await expect(page.locator(".nav-alert")).toHaveCount(0);
  await page.locator(".quality-relances summary").click();
  await expect(page.locator(".quality-relances li").first()).toBeVisible();

  const reviewQueue = page.locator(".quality-review-queue");
  await reviewQueue.locator("summary").click();
  await reviewQueue
    .getByRole("button", { name: "Revue faite" })
    .first()
    .click();
  await expect(
    page.getByText("Revue clôturée ; prochaine revue planifiée."),
  ).toBeVisible();

  const reviewDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exporter le plan de revue" }).click();
  const reviewDownload = await reviewDownloadPromise;
  expect(reviewDownload.suggestedFilename()).toMatch(
    /archifier-revue-qualite-\d{4}-\d{2}-\d{2}\.csv/,
  );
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

test("la gouvernance qualité applique les rôles, les actions groupées et l'audit", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/control");
  const firstDecision = page.locator(".quality-decision").first();
  await expect(firstDecision).toBeVisible();
  await firstDecision.selectOption("ACKNOWLEDGED");
  await expect(firstDecision).toHaveValue("ACKNOWLEDGED");

  await page.goto(BASE + "/#/control/decisions");
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();

  const row = page.locator(".decisions-table tbody tr").first();
  await row.locator('input[type="checkbox"]').check();
  await page
    .getByRole("button", { name: "Rouvrir la sélection" })
    .click();
  await expect(page.locator(".quality-decision").first()).toHaveValue("OPEN");
  await expect(page.getByText(/passée\(s\) en « Ouverte »/)).toBeVisible();

  const audit = page.locator(".quality-audit");
  await audit.locator("summary").click();
  await expect(audit.locator("li").first()).toBeVisible();
  await page
    .getByLabel("Filtrer l'audit par opération")
    .selectOption("QUALITY_DECISION");
  await expect(audit.locator("li").first()).toBeVisible();
  const auditDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exporter l'audit CSV" }).click();
  const auditDownload = await auditDownloadPromise;
  expect(auditDownload.suggestedFilename()).toMatch(
    /archifier-audit-qualite-\d{4}-\d{2}-\d{2}\.csv/,
  );

  await page.locator(".user-select").selectOption("u3");
  await page.goto(BASE + "/#/control");
  const decision = page.locator(".quality-decision").first();
  await expect(decision).toBeVisible();
  await expect(decision.locator('option[value="WAIVED"]')).toBeDisabled();
  await expect(decision.locator('option[value="ACKNOWLEDGED"]')).toBeEnabled();
});

test("le pilotage qualité synthétise les décisions et la tendance", async ({
  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/control");
  await page
    .locator(".quality-decision")
    .first()
    .selectOption("ACKNOWLEDGED");
  await page.goto(BASE + "/#/control/pilotage");
  await expect(page.locator(".quality-pilotage")).toBeVisible();
  await expect(
    page.getByRole("heading", { name: "Tendance sur 8 semaines" }),
  ).toBeVisible();
  await expect(
    page.getByRole("heading", { name: "Qualité des décisions" }),
  ).toBeVisible();
  await expect(page.locator(".quality-trend tbody tr")).toHaveCount(8);
  await expect(page.getByText(/1 décision/).first()).toBeVisible();
});

test("les filtres avancés couvrent les plages de dates et l'équipe", async ({  page,
}) => {
  await loadDemo(page);
  await page.goto(BASE + "/#/control");
  await page
    .locator(".quality-decision")
    .first()
    .selectOption("ACKNOWLEDGED");
  await page.goto(BASE + "/#/control/decisions");
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();

  await page.locator(".quality-advanced-filters summary").click();
  await page.getByLabel("Mise à jour à partir du").fill("2099-01-01");
  await expect(page.getByText("0 décision(s) affichée(s)")).toBeVisible();
  await page.getByLabel("Mise à jour à partir du").fill("");
  await expect(page.getByText("1 décision(s) affichée(s)")).toBeVisible();

  await page.getByLabel("Créée jusqu'au").fill("2000-01-01");
  await expect(page.getByText("0 décision(s) affichée(s)")).toBeVisible();
  await page.getByLabel("Créée jusqu'au").fill("");
  await expect(page.getByText("1 décision(s) affichée(s)")).toBeVisible();

  await page.getByLabel("Revue à partir du").fill("2020-01-01");
  await expect(page.getByText("0 décision(s) affichée(s)")).toBeVisible();
  await page.getByLabel("Revue à partir du").fill("");
  await expect(page.getByText("1 décision(s) affichée(s)")).toBeVisible();

  await page
    .getByLabel("Filtrer les décisions par équipe")
    .selectOption({ index: 1 });
  await expect(page.locator(".decisions-table tbody tr").first()).toBeVisible();
  await expect(
    page.locator(".quality-advanced-filters summary"),
  ).toContainText("actif");
});
