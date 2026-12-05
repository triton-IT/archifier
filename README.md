# Archifier — le portail d'architecture de l'entreprise

Archifier est un outil d'architecture d'entreprise qui se parcourt comme une carte :
**de la big picture à l'infrastructure**, en passant par les value streams, les produits,
les applications et les interfaces.

| | |
|---|---|
| **Cible produit** | v0.4 — portail Enterprise Architecture à l'accueil, portefeuille `#/products`, carte `#/map`, contexte transversal, fiches business unit (D-023/024/025/027/028/029/042) |
| **Implémentation présente** | v0.4 : portail Enterprise Landscape, portefeuille filtrable, carte L0–L4, contexte business unit/géographie/date, géographies et état d'architecture, fiches business unit, ontologie native, création inline ; Atelier MVP3 conservé |
| **Statut de ce dépôt** | **Le portail, la carte produit et le contexte géographique sont implémentés et testés** ; les roadmaps/versions d'architecture restent à modéliser. |
| **Front** | Rust + Leptos 0.8 → WebAssembly |
| **Moteur** | `archifier-core` : règles, temporalité, `arch://`, bus `ViewCommand` |
| **Métamodèles** | profils TOML externes (ArchiMate 3.2, BPMN 2.0 Core, UML 2.5.1, natif) |
| **Persistance** | IndexedDB, un enregistrement atomique par écriture |
| **Routage** | fragment (`#/…`), D-012 |
| **Démo** | <https://triton-it.github.io/archifier/> (GitHub Pages, build de `main`) |

## Le changement de cap

Le MVP3 ouvrait sur un **Atelier de vues** et demandait de choisir une intention, puis de
nommer un domaine. Ce parcours est trop guidé : il ne répond pas d'abord à la question
« à quoi ressemble mon entreprise ? », et le mot « domaine » mélange propriété,
classification et regroupement.

La cible v0.4 renverse le parcours (D-023) :

1. `/` ouvre le **portail Enterprise Architecture** (D-028) ; le **portefeuille de produits**
   est sur `#/products` (D-025), groupé par **business unit** lorsqu'il en existe (D-042) ; la
   carte est sur `#/map` ;
2. le **contexte d'architecture** (business unit, date de référence) est partagé et
   persisté ; il filtre le portail, le portefeuille, la Bibliothèque, la Carte, l'inventaire du
   Contrôle et les fiches business unit (D-029) ;
3. on zoome sur un **value stream**, un **produit**, une **application**, puis une
   **infrastructure** ;
4. les **interfaces** sont visibles à chaque niveau, avec fournisseur, consommateurs,
   versions et état ;
5. les **lentilles** (valeur, capacité, organisation, interface, temps, risque…) changent
   la lecture sans déplacer la géographie ;
6. l'**Atelier** reste la surface d'édition des vues authored, atteinte depuis la carte.

La **business unit** est l'unité d'organisation : elle regroupe les produits.
La responsabilité est portée par une **équipe** qui possède des **produits** et opère des
**applications**. Le domaine métier séparé est supprimé (D-042).

| Avant (MVP3) | Après (cible v0.4) |
|---|---|
| Accueil = Atelier, choix d'une intention | Accueil = portail Enterprise Architecture ; portefeuille = `#/products` |
| Domaine = pivot de propriété et de navigation | Produit + équipe ; business unit = unité d'organisation |
| Intention de vue = préalable | Lentille de carte ou action de détail |
| Interface = flèche ou domaine fournisseur | Interface = objet versionné, fournisseur/consommateurs |
| Application = composant ArchiMate | Application = système utilisé par des produits ; composant = partie |
| Une vue = un diagramme | Une carte = projection ; une vue = récit authored |

## La cible v0.4 en un écran

L'accueil est le **portail Enterprise Architecture** (`#/`) ; le portefeuille produits est
sur `#/products` ; la carte ci-dessous est `#/map`.

```text
L0  Entreprise        quartiers = value streams / portefeuilles
                      bâtiments = produits
                      utilités  = produits plateformes
                      routes    = interfaces agrégées
 │
 ├─ L1  Portefeuille  produits du périmètre, plateformes, interfaces produit à produit
 │
 ├─ L2  Produit       frontière, ports, applications, interfaces applicatives
 │
 ├─ L3  Application   composants, services, interfaces, données, déploiement
 │
 └─ L4  Infrastructure nœuds, environnements, réseaux, applications déployées
```

| Dimension | Lentille | Question |
|---|---|---|
| Valeur | `VALUE` | Quel parcours, quelles étapes, quels produits ? |
| Capacité | `CAPABILITY` | Quelles capacités, couvertes par quoi, où sont les trous ? |
| Produit | `PRODUCT` | Quel portefeuille, quel cycle de vie, quelle criticité ? |
| Organisation | `ORGANIZATION` | Qui possède quoi, où sont les dépendances d'équipe ? |
| Applicatif | `APPLICATION` | Quelles applications, quels composants, quel âge ? |
| Interface | `INTERFACE` | Qui expose/consomme quoi, quelles versions ? |
| Technologie | `TECHNOLOGY` | Quelles plateformes, quelle obsolescence ? |
| Données | `DATA` | Quels objets, quels flux, quelle classification ? |
| Temps | `TIME` | Où en est-on à T, que se passe-t-il ? |
| Risque / coût | `RISK` | Où sont les risques, coûts, dettes ? |

## La cible documentaire

- `docs/technical-specifications-decisions.md` — décisions d'architecture consolidées
  D-011 à D-029 : produit, carte, zoom, lentilles, place d'ArchiMate/BPMN/UML, portail
  Enterprise Landscape et contexte transversal.
- `functional-specifications.md` § « Cible v0.4 — Le produit, la carte et le zoom » —
  ontologie, règles `PRD-*`, portefeuille, carte, lentilles, pages, interfaces, migration,
  FR-055..082, scénarios d'acceptation, trajectoire.
- `docs/ui-spec.md` v2.5 — portail Enterprise Landscape, portefeuille, carte, cinq niveaux,
  lentilles, fiches produit/business unit/équipe/value stream/capacité/application/infrastructure,
  contexte transversal, états, accessibilité.
- `docs/contracts/C-10-produit-carte-navigation.md` — objets, cardinalités, portefeuille
  (`ProductQuery`), projection `MapQuery → MapProjection`, routes, agrégation, codes
  `MAP-*`/`PRD-*`, tests nommés.
- `technical-specifications.md` §15.0/§15.2 — avenant : le portail est l'accueil (`#/`), le
  portefeuille est sur `#/products`, la carte sur `#/map`, l'Atelier reste la surface
  d'édition.
- `docs/contracts/` — contrats MVP3 gelés (C-01..C-09), conservés ; C-10 est additif.

## État implémenté (v0.4 + MVP3)

L'accueil est le **portail Enterprise Architecture** (`#/`). Le **portefeuille de produits**
est sur `#/products` (`ProductQuery::home()`, D-025). La **Carte de l'entreprise** est sur
`#/map` (`MapQuery::map_default()`). L'Atelier reste la surface d'édition des vues authored.

### Le portail Enterprise Architecture (`#/`)

- header « Enterprise Architecture » et section **Enterprise Landscape** ;
- trois projections du même référentiel : capacités, value streams, business units ;
- tuiles de capacités avec maturité, applications, business units, criticité et liens vers les
  fiches capacité ;
- perspectives Business, Solution, Data, Integration, Technology, Security et bloc
  Transformation & gouvernance ;
- **contexte d'architecture** partagé et persisté : business unit, date de
  référence ; recherche locale au portail ;
- application du contexte au portail, au portefeuille, aux listes produits/équipes/value
  streams/capacités de la Bibliothèque, à la Carte, à l'inventaire du Contrôle et aux fiches
  business unit ;
- la date de référence filtre les interfaces de la Carte, des fiches business unit et de
  l'inventaire du Contrôle ;
- fiches business unit : capacités, value streams, organisation, applications, interfaces,
  information, technologie, processus, roadmap, décisions et produits de la business unit ;
- limites : géographie et état As-Is/Transition/To-Be non modélisés.

### Le portefeuille de produits (`#/products`)

- liste de cartes produit avec recherche et filtres : équipe, type, cycle de vie,
  criticité, business unit, value stream, capacité, application,
  niveau/exposition d'interface, complétude ;
- chaque carte montre l'équipe accountable, le value stream, les compteurs de capacités,
  applications et interfaces, les signaux et les manques ;
- filtres sérialisés dans l'URL (`#/products?team=…&lifecycle=…&capability=…`) ;
- actions : ouvrir la fiche produit, voir le produit sur la carte, créer un produit.

### La carte v0.4 (`#/map`)

- `#/map` ouvre la carte L0 (scope et niveau Entreprise, lentille primaire Produit) ; à L0,
  les seuls nœuds sont des produits, les quartiers sont le contexte ;
- cinq niveaux : `ENTERPRISE`, `PORTFOLIO`, `PRODUCT`, `APPLICATION`,
  `INFRASTRUCTURE` ;
- dix lentilles : valeur, capacité, produit, organisation, applicatif, interface,
  technologie, données, temps, risque ;
- quartiers = value streams / plateformes / non rattaché / environnements ;
- lignes agrégées depuis les consommations d'interface, dépliables dans le panneau ;
- lien profond `#/map?scope=…&level=…&lens=…&date=…&focus=…` ;
- liste accessible des objets et recherche intégrée ;
- création inline non modale : produit, équipe, value stream, application, interface,
  capacité, nœud ;
- pages d'objet : produit, équipe, value stream, étape, capacité, application,
  composant, interface, infrastructure, business unit ;
- bouton « Charger un exemple » pour un référentiel de démonstration (recherche
  technologique, développement pneu, qualification matériau, industrialisation et
  maintien en série d'un manufacturier de pneumatiques), jamais chargé automatiquement et
  jamais destructif.

Preuves : `cargo test -p archifier-core map::`,
`cargo test -p archifier-repo --test map_acceptance`, `cargo test -p archifier-ui`.
Décisions et écarts : `docs/technical-specifications-decisions.md` (D-030 à D-041),
`docs/v0.4/implementation-report.md`.

### L'Atelier (`#/atelier`, `#/design/:id`)

- **Création sans périmètre** : sept intentions, un **sujet facultatif** (produit, capacité
  ou value stream) et « Vue libre », dans une barre de création collante. Le sujet est
  modifiable dans l'en-tête de la vue ; les fiches produit, capacité et value stream listent
  leurs vues authored. L'espace interne `vues-libres` est créé à la demande ; aucun
  formulaire de domaine ne précède la première vue (D-026).
- Bus de commandes (`ViewCommand`) validé par `archifier-core` avant projection : pose de
  croquis, objet existant, renommage, formalisation, connexion, reconnexion, déplacement,
  redimensionnement, zone, cadrage, curseur temporel, publication, suppression de
  représentation.
- **Croquis → brouillon → objet valide** : badge et motif permanents ; un croquis n'est
  jamais publié (`DSG-003`) ; une relation interdite est refusée avant création
  (`DSG-002`) ; un port sans interface est refusé (`DSG-004`) ; supprimer une forme ne
  supprime jamais l'objet (`DSG-005`).
- **Grammaire visuelle** : bandes de couches, zones de domaine, frontières, ports,
  versions, états temporels (plein / pointillé / fantôme + texte), zoom sémantique,
  aimantation aux guides.
- **Inspecteur non bloquant** : propriétés issues du profil, domaine, documentation,
  liens, historique.
- **Curseur temporel** : ré-encode `SCHEDULED` / `ACTIVE` / `EXPIRED` sans déplacer une
  forme et sans écrire de donnée métier.
- **Édition fluide** : annulation/rétablissement (100 entrées), enregistrement immédiat
  après chaque commande, indicateur `Enregistré · révision N`, `Ctrl/Cmd+S` en secours,
  conflit `REV-409` avec recharger / comparer / forcer.
- **Clavier** : `V` `E` `R` `Z` `N` `F` `F2` `Échap`, `Ctrl/Cmd+K`, `Ctrl/Cmd+Z`,
  `Ctrl/Cmd+Maj+Z`, `Suppr`.
- **Partage** : lien avec cadrage et curseur, export SVG et Markdown, ajout à une Story,
  capture dans une Revue, publication / retrait.

### Espaces secondaires

- **Bibliothèque** (`#/library`) : couvertures de vues, filtres, recherche, synthèse
  d'espace de vues.
- **Contrôle** (`#/control`) : anomalies cliquables, inventaire assumé, couverture des
  métamodèles, exports.
- **Fiches** : élément, relation, interface, version, Story, Revue — atteintes depuis une
  vue, la Bibliothèque, la recherche ou `arch://`.
- **`/_design`** : galerie des tokens, primitives et états.

## Démarrage

Prérequis : Rust ≥ 1.88 (toolchain épinglée), cible `wasm32-unknown-unknown`,
`wasm-bindgen-cli` 0.2.130, Node ≥ 20.

```powershell
.\scripts\build.cmd
node scripts\serve.mjs 4173
```

Puis <http://127.0.0.1:4173/>. Le premier lancement ouvre le **portail Enterprise
Architecture** sur un référentiel **vide** : chargez l'exemple, ou commencez par le
portefeuille de produits. Aucun formulaire de business unit n'est demandé.

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
npm ci
npx playwright install chromium
npm run test:e2e
```

## Architecture

```text
crates/core        moteur pur : modèle, validation, view_command, temporalité
crates/metamodel   profils TOML + registre de relations
crates/repo        index mémoire, IndexedDB, recherche, cartes de vue
crates/collab      spike CRDT headless
crates/ui          Leptos : design/*, canvas/*, inspector/*, routes/*, library, control
```

Règles vérifiées par `crates/ui/tests/architecture.rs` :

- `canvas/**` ne lit pas le dépôt et n'écrit jamais le layout ;
- `inspector/**` ne fait aucune écriture dépôt ;
- toute écriture de layout passe par `design/commands.rs` ;
- la surface `Repository` reste gelée (six méthodes additives : C-09) ;
- `IdbStore` n'est connu que de `boot.rs`.

La carte v0.4 utilise un module de **projection de carte** (requête, agrégation, ancres)
distinct du layout authored. Il ne réutilise pas `DiagramLayout` : la carte a sa propre
géométrie stable (C-10 §6 et §10).

## Limites assumées

- **Groupe multi-sociétés** : aucune `OrganizationUnit` native n'est encore projetée ;
  une société n'est pas un périmètre de carte à ce jour (D-024 §5).
- **Géographie** : entité `Site` rattachée aux business units et aux nœuds de déploiement.
  Un produit est géolocalisé par sa BU ou par les nœuds où ses applications sont déployées.
  L'état d'architecture As-Is / Transition / To-Be est porté par chaque vue authored,
  jamais par le produit.
- **E2E Playwright** : la suite portail / contexte / carte / impact tourne en CI ; la
  chaîne historique de l'Atelier reste en `fixme` jusqu'à sa réécriture.
- **État d'architecture** : porté par les vues, filtrable dans la Bibliothèque. Les
  roadmaps et versions d'architecture restent à modéliser.
- **Budgets de performance non mesurés** : les fixtures 200/500 formes existent, le
  protocole est décrit, la mesure instrumentée reste à exécuter (VD-20).
- **i18n partielle sur les écrans historiques** : l'Atelier, la Bibliothèque, le Contrôle,
  les erreurs et les intentions passent par `i18n/fr.json` ; les fiches lot 1/2 conservent
  des libellés en dur (VD-25 partiel).
- **Pas de disposition automatique** ni de routage avancé des arêtes.
- **Pas d'IA générative** : aucune clé dans le navigateur (D-013).
- **Collaboration temps réel** : commandes idempotentes prêtes, UI non activée (D-014).
- **Sécurité simulée** : identités commutables, pas de RBAC.
- Les données sont propres à ce navigateur et à cette origine.
