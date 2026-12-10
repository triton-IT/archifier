#!/usr/bin/env node
/**
 * Vérifie la cohérence documentaire fixée par D-044.
 *
 * Contrôles :
 * 1. liens relatifs Markdown ;
 * 2. définitions d'identifiants de règles dans plusieurs documents ;
 * 3. routes canoniques présentes dans C-06 ;
 * 4. statut documentaire des documents courants ;
 * 5. alignement minimal C-06 / router.rs ;
 * 6. absence des anciennes formulations de la route d'accueil.
 */

import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(resolve(root, path), "utf8");

const docs = {
  functional: "functional-specifications.md",
  ui: "docs/ui-spec.md",
  technical: "technical-specifications.md",
  contracts: "docs/contracts/README.md",
  c06: "docs/contracts/C-06-routes.md",
  c10: "docs/contracts/C-10-produit-carte-navigation.md",
  c08: "docs/contracts/C-08-codes.md",
  router: "crates/ui/src/router.rs",
};

const errors = [];
const fail = (message) => errors.push(message);

// 1. Liens relatifs Markdown.
const localDocs = [
  docs.functional,
  docs.ui,
  docs.technical,
  docs.contracts,
  docs.c06,
  docs.c10,
  docs.c08,
  "docs/documentation-governance.md",
];

const withoutCodeFences = (text) =>
  text.replace(/```[\s\S]*?```/g, "");

for (const doc of localDocs) {
  const text = withoutCodeFences(read(doc));
  for (const match of text.matchAll(/\[[^\]]*\]\(([^)]+)\)/g)) {
    const target = match[1].trim();
    if (
      target.startsWith("http://") ||
      target.startsWith("https://") ||
      target.startsWith("mailto:") ||
      target.startsWith("#") ||
      target.includes("*") ||
      target.includes("<") ||
      target.includes(">") ||
      target.startsWith("/")
    ) {
      continue;
    }
    const clean = decodeURIComponent(target.split("#")[0]);
    if (!clean) continue;
    const absolute = resolve(root, dirname(doc), clean);
    if (!existsSync(absolute)) {
      fail(`${doc} : lien relatif cassé « ${target} »`);
    }
  }
}

// 2. Une règle ne doit pas être définie dans deux documents.
const ruleFiles = [
  docs.functional,
  docs.ui,
  docs.technical,
  docs.c06,
  docs.c10,
  docs.c08,
];
const rulePattern = /^\|\s*`((?:PRD|BU|TT|MAP|DSG|REV|CMD|DGM|LINK|TPL|OAS|BR|MM)-[A-Z0-9.-]+)`\s*\|/gm;
const ruleOwners = new Map();

for (const doc of ruleFiles) {
  const text = read(doc);
  for (const match of text.matchAll(rulePattern)) {
    const id = match[1];
    const owners = ruleOwners.get(id) ?? new Set();
    owners.add(doc);
    ruleOwners.set(id, owners);
  }
}

for (const [id, owners] of ruleOwners) {
  if (owners.size > 1) {
    fail(`règle ${id} définie dans plusieurs documents : ${[...owners].join(", ")}`);
  }
}

// 3. Les routes implémentées doivent être dans C-06.
const implementedRoutes = [
  "/",
  "/explore",
  "/products",
  "/map",
  "/map/enterprise",
  "/products/:id",
  "/teams/:id",
  "/value-streams/:id",
  "/value-streams/:id/stages/:stageId",
  "/capabilities/:id",
  "/applications/:id",
  "/applications/:id/components/:compId",
  "/infrastructure/:id",
  "/interfaces/:id",
  "/business-units",
  "/business-units/:id",
  "/sites",
  "/atelier",
  "/design/new",
  "/design/:id",
  "/view/diagrams/:id",
  "/model/diagrams/:id",
  "/library",
  "/library/views",
  "/library/products",
  "/library/teams",
  "/library/value-streams",
  "/library/capabilities",
  "/library/business-units",
  "/library/objects",
  "/library/interfaces",
  "/library/stories",
  "/library/reviews",
  "/library/domains/:id",
  "/view/domains/:id",
  "/search",
  "/control",
  "/control/links",
  "/control/decisions",
  "/control/inventory",
  "/control/coverage",
  "/control/exports",
  "/analysis",
  "/view/elements/:id",
  "/view/relationships/:id",
  "/view/interfaces/:id",
  "/view/versions/:id",
  "/view/stories/:id",
  "/view/reviews/:id",
  "/view/at/:timestamp",
  "/graph/:id",
  "/settings",
];

const c06 = read(docs.c06);
for (const route of implementedRoutes) {
  if (!c06.includes(`\`${route}`)) {
    fail(`C-06 ne documente pas la route implémentée « ${route} »`);
  }
}

// 4. Statut documentaire.
for (const doc of [docs.functional, docs.ui, docs.technical, docs.contracts]) {
  if (!read(doc).includes("Statut documentaire")) {
    fail(`${doc} : statut documentaire absent`);
  }
}

// 5. Alignement minimal C-06 / router.rs.
const router = read(docs.router);
const requiredRouterTests = [
  "fn home_opens_overview_portal",
  "fn explore_route_opens_explorer",
  "fn products_route_opens_catalog",
  "fn products_route_is_explore_product_alias",
  "fn map_opens_enterprise_map",
];
for (const test of requiredRouterTests) {
  if (!router.includes(test)) {
    fail(`router.rs : test attendu absent « ${test} »`);
  }
}

const requiredRouteVariants = [
  "Landscape",
  "Products",
  "Map",
  "ApplicationComponent",
  "Version",
  "BusinessUnits",
  "Sites",
  "Analysis",
];
for (const variant of requiredRouteVariants) {
  if (!c06.includes(variant)) {
    fail(`C-06 : variante de route absente « ${variant} »`);
  }
}

// 6. Anciennes formulations de la route d'accueil.
const forbidden = [
  ["`/` est la **Carte", "l'accueil ne doit plus être décrit comme la Carte"],
  ["`/` est le **portefeuille", "l'accueil ne doit plus être décrit comme le portefeuille"],
  ["Portefeuille - accueil (`/`)", "l'ancien titre d'accueil portefeuille subsiste"],
  ["home_opens_product_catalog", "l'ancien nom de test d'accueil subsiste"],
];
for (const [needle, message] of forbidden) {
  for (const doc of [docs.functional, docs.ui, docs.technical, docs.c06, docs.c10]) {
    if (read(doc).includes(needle)) {
      fail(`${doc} : ${message} (« ${needle} »)`);
    }
  }
}

// 7. Le registre C-08 doit couvrir les familles principales.
for (const family of ["PRD-*", "BU-*", "MM-*", "BR-001..012", "MAP-ERR-*"]) {
  if (!read(docs.c08).includes(family)) {
    fail(`C-08 : famille de codes absente du registre « ${family} »`);
  }
}

if (errors.length > 0) {
  console.error(`check-docs : ${errors.length} erreur(s)\n`);
  for (const error of errors) console.error(`- ${error}`);
  process.exit(1);
}

console.log("check-docs : OK");
