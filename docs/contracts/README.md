# Contrats G0 — Atelier MVP3 et cible produit v0.4

| | |
|---|---|
| **Document** | Registre des contrats gelés à la porte G0, complété par la cible v0.4 |
| **Version** | 1.6 — 23 novembre 2026 |
| **Statut** | **FIGÉ — G0** pour C-01..C-09 ; **C-10 accepté / implémenté (première tranche)** (ADR-023/024/025/026/027) |
| **Entrées** | ADR-022, ADR-023, ADR-024, ADR-025, ADR-026, ADR-027, `functional-specifications.md` (FR-040..083, NFR-021..036), `technical-specifications.md` (§14.4, §15.0..15.6) |
| **Sortie** | 9 contrats gelés + 1 contrat accepté (C-10), référencés par les vagues |

## Règle de gel

Un contrat de ce dossier est **opposable**. Un subagent ne le modifie pas : il signale
l'écart dans son rapport de porte. Toute évolution passe par un ADR et une révision
mineure du contrat (`1.0` → `1.1`) qui liste les champs ajoutés et les tests ajoutés.

Aucun contrat ne peut **retirer** un champ ou renommer une variante entre deux vagues :
seules les évolutions **additives** sont autorisées, avec valeur par défaut.

## Les contrats

| Réf. | Contrat | Fichier | Propriétaire d'écriture |
|---|---|---|---|
| **C-01** | `ViewCommand` : énumération, champs, idempotence, plan d'effets, codes | [`C-01-view-command.md`](C-01-view-command.md) | Dev Atelier (core) |
| **C-02** | `DiagramLayout` schéma 2 : champs, défauts, migration depuis le schéma 1 | [`C-02-layout-schema-2.md`](C-02-layout-schema-2.md) | Dev Atelier (core) |
| **C-03** | `ViewIntent` : 7 variantes et leur configuration | [`C-03-view-intent.md`](C-03-view-intent.md) | UX + orchestrateur |
| **C-04** | `DraftStatus` : `SKETCH \| FORMALIZED \| VALID` et transitions | [`C-04-draft-status.md`](C-04-draft-status.md) | Dev Inspecteur |
| **C-05** | `ViewTemplate` : schéma JSON versionné d'un modèle de vue | [`C-05-view-template.md`](C-05-view-template.md) | UX |
| **C-06** | Table des routes, alias, paramètres de lien partagé | [`C-06-routes.md`](C-06-routes.md) | Dev Navigation |
| **C-07** | Tokens : bandes, zones, frontières, ports, temporalité, statuts | [`C-07-tokens.md`](C-07-tokens.md) | UX |
| **C-08** | Codes `DSG-001..005`, `REV-409`, codes réutilisés | [`C-08-codes.md`](C-08-codes.md) | Orchestrateur |
| **C-09** | Surface `Repository` : gel + évolutions additives approuvées | [`C-09-repository-surface.md`](C-09-repository-surface.md) | Orchestrateur |
| **C-10** | Produit, portefeuille, carte et navigation par zoom : objets, cardinalités, projection, routes | [`C-10-produit-carte-navigation.md`](C-10-produit-carte-navigation.md) | Produit + UX + Navigation + Core (accepté / implémenté, ADR-023/024/025) |

> **C-10 est accepté et implémenté dans sa première tranche.** Il est additif et ne modifie
> aucun champ de C-01..C-09. Ses ajouts restent soumis à la règle de gel : évolution
> additive, test nommé et journal de révision (ADR-024, `MAP-020`).

## Ce que ces contrats ne couvrent pas

- L'algorithme de disposition automatique, le routage avancé des arêtes (hors MVP3).
- Le portefeuille de produits, la projection de carte, les lentilles et les pages
  produit/équipe/value stream : **C-10** (accepté / implémenté, ADR-023/024/025), qui ne
  modifie aucun champ de C-01..C-09.
- La collaboration temps réel sur le layout (ADR-014) : C-01 prépare l'idempotence,
  elle ne l'active pas.
- La charte de marque, les polices, les icônes : C-07 fixe les **noms** de tokens,
  pas un système graphique complet.
- La migration des données existantes : aucune migration destructive n'est autorisée
  (C-02 décrit une migration additive et idempotente).

## Vérification de conformité (porte G0)

```powershell
cargo test --workspace
cargo check -p archifier-ui --target wasm32-unknown-unknown
```

À G0, ces commandes doivent rester vertes **sans modification de code** : les contrats
sont des documents, pas encore du code. Les tests squelettes sont livrés en W0 par le
testeur, en `#[ignore]` explicite tant que le code n'existe pas, puis dé-ignorés vague
par vague. Un test squelette ne prouve rien : il réserve le nom.

## Journal de gel

| Date | Révision | Décision |
|---|---|---|
| 18/11/2026 | 1.0 | Création des neuf contrats, alignés sur ADR-022 et §14.4/§15 |
| 18/11/2026 | 1.1 | Ajout de C-10 (produit, carte, zoom) sous ADR-023 ; C-01..C-09 inchangés |
| 21/11/2026 | 1.2 | C-10 accepté / implémenté ; ajout de `MAP-020` (accueil lecture Produits) sous ADR-024 ; C-01..C-09 inchangés |
| 21/11/2026 | 1.3 | ADR-025 : l'accueil devient le portefeuille de produits ; la carte passe sur `/map` ; C-01..C-09 inchangés |
| 22/11/2026 | 1.4 | ADR-026 : la vue porte un `subject_id` facultatif ; aucun périmètre obligatoire à la création ; C-03, C-05, C-06 et C-09 précisés ; C-01, C-02, C-04, C-07, C-08 et C-10 inchangés |
| 22/11/2026 | 1.5 | ADR-026 (P1) : C-06 expose `subject` sur `/design/new` ; C-09 expose `views_for_subject` ; les fiches objet listent leurs vues authored. |
| 23/11/2026 | 1.6 | ADR-027 : `BusinessUnit`, `Product.businessUnitId` (0..1), filtre `bu`, regroupement du catalogue ; C-06, C-09, C-10 précisés. |
