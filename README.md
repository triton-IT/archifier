# Archifier — le portail d'architecture de l'entreprise

Archifier est un outil d'architecture d'entreprise qui se parcourt comme une carte :
**de la big picture à l'infrastructure**, en passant par les value streams, les produits,
les applications et les interfaces.

| | |
|---|---|
| **Cible produit** | v0.4 (avenant Option B) — portail **Vue d'ensemble** à l'accueil, ouvert sur les value streams, **Explorer** multi-objets `#/explore` (vue Produits `#/products` en alias), espace personnel (favoris, responsabilités, récents, vues sauvegardées), carte `#/map` en lentille `VALUE` à L0/L1, périmètre et date distincts, organisation et fiches business unit (D-023/024/025/027/028/029/042/043/045, Option B) |
| **Implémentation présente** | v0.4 + Option B : navigation à trois destinations (Vue d'ensemble, Explorer, Carte), Explorer multi-objets `#/explore` avec vue Produits `#/products` en alias, favoris, responsabilités dérivées de `Team.memberUserIds`, récents et vues sauvegardées, carte L0–L4, analyse de couverture capacitaire `#/analysis`, périmètre business unit/géographie, date de référence, organisation (business units et géographies), état d'architecture, ontologie native, création inline ; Atelier et Contrôle en surfaces secondaires |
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

La cible v0.4 (avenant Option B) renverse le parcours (D-023, D-028, D-043, Option B) :

1. `/` ouvre le **portail Vue d'ensemble** sur la projection **Value streams** (D-045) ; l’**Explorer**
   est sur `#/explore`, sa **vue Produits** sur `#/products` (alias), groupée par **business unit**
   lorsqu’il en existe (D-042) ; la carte est sur `#/map`, en lentille `VALUE` à L0/L1 ;
2. la navigation principale se limite à **Vue d'ensemble**, **Explorer** et **Carte**.
   L'**Atelier** est une surface secondaire ; l'**Organisation** (business units et
   géographies) se gère hors navigation de lecture ;
3. le **Périmètre** (business unit, géographie) et la **Date de référence** sont deux
   contrôles distincts, partagés et persistés (D-029, D-043) ;
4. on zoome sur un **value stream**, un **produit**, une **application**, puis une
   **infrastructure** ;
5. les **interfaces** sont visibles à chaque niveau, avec fournisseur, consommateurs,
   versions et état ;
6. les **lentilles** (valeur, capacité, organisation, interface, temps, risque…) changent
   la lecture sans déplacer la géographie ;
7. l'**Atelier** reste la surface d'édition des vues authored, atteinte depuis une fiche ou
   un objet.

La **business unit** est l'unité d'organisation : elle regroupe les produits.
La responsabilité est portée par une **équipe** qui possède des **produits** et opère des
**applications**. Le domaine métier séparé est supprimé (D-042).

| Avant (MVP3) | Après (cible v0.4) |
|---|---|
| Accueil = Atelier, choix d'une intention | Accueil = portail Vue d'ensemble ; Explorer = `#/explore`, vue Produits = `#/products` |
| Domaine = pivot de propriété et de navigation | Produit + équipe ; business unit = unité d'organisation |
| Intention de vue = préalable | Lentille de carte ou action de détail |
| Interface = flèche ou domaine fournisseur | Interface = objet versionné, fournisseur/consommateurs |
| Application = composant ArchiMate | Application = système utilisé par des produits ; composant = partie |
| Une vue = un diagramme | Une carte = projection ; une vue = récit authored |

## La cible v0.4 en un écran

L'accueil est le **portail Vue d'ensemble** (`#/`) ; l’**Explorer** multi-objets est
sur `#/explore`, sa vue Produits sur `#/products` (alias) ; la carte ci-dessous est `#/map`.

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
| Valeur | `VALUE` | Quel parcours, quelles étapes, quels produits ? (lentille par défaut à L0/L1) |
| Capacité | `CAPABILITY` | Quelles capacités, couvertes par quoi, où sont les trous ? |
| Produit | `PRODUCT` | Quel portefeuille, quel cycle de vie, quelle criticité ? |
| Organisation | `ORGANIZATION` | Qui possède quoi, où sont les dépendances d'équipe ? |
| Applicatif | `APPLICATION` | Quelles applications, quels composants, quel âge ? |
| Interface | `INTERFACE` | Qui expose/consomme quoi, quelles versions ? |
| Technologie | `TECHNOLOGY` | Quelles plateformes, quelle obsolescence ? |
| Données | `DATA` | Quels objets, quels flux, quelle classification ? |
| Temps | `TIME` | Où en est-on à T, que se passe-t-il ? |
| Risque / coût | `RISK` | Où sont les risques, coûts, dettes ? |

## Navigation

La barre principale ne contient que trois destinations de lecture. Le contexte filtre,
l'Organisation gère, l'Atelier édite (D-043).

| Entrée | Route | Rôle |
|---|---|---|
| **Vue d'ensemble** | `#/` | Portail : capacités, value streams, organisation |
| **Explorer** | `#/explore` (vue Produits : `#/products`) | Annuaire multi-objets et espace personnel |
| **Carte** | `#/map` | Drill-down spatial L0 → L4 |
| **⋯** | — | Atelier, Bibliothèque, Organisation, Contrôle, Recherche, Réglages |
| **Périmètre** | — | Business unit et géographie, persistés |
| **Date** | — | Date de référence, persistée, distincte du périmètre |

Le parcours de référence est **Vue d'ensemble → Carte → Produit → Application →
Infrastructure**. L'Atelier reste joignable depuis les fiches et les vues, mais n'est plus
une destination de lecture. « Business unit » reste le nom de l'objet et du champ de filtre ;
la page de gestion s'appelle **Organisation** (`#/business-units`, `#/sites`).

## La cible documentaire

- `docs/technical-specifications-decisions.md` — décisions d'architecture consolidées
  D-011 à D-045 : produit, carte, zoom, lentilles, place d'ArchiMate/BPMN/UML, portail
  Vue d'ensemble, navigation simplifiée, contexte transversal et priorité métier du
  value stream.
- `functional-specifications.md` § « Cible v0.4 — Le produit, la carte et le zoom » —
  ontologie, règles `PRD-*`, Explorer, carte, lentilles, pages, interfaces, migration,
  FR-055..086, scénarios d'acceptation, trajectoire.
- `docs/ui-spec.md` v3.1 — portail Vue d'ensemble, Explorer, espace personnel, carte, cinq
  niveaux, lentilles, fiches produit/business unit/équipe/value stream/capacité/application/infrastructure,
  analyse de couverture capacitaire `#/analysis`, périmètre et date, états, accessibilité.
- `docs/design-system.md` — fondations, composants partagés (sélecteur filtrable, cartes,
  tonalités) et conventions de migration.
- `docs/contracts/C-10-produit-carte-navigation.md` — objets, cardinalités, Explorer
  (`ExplorerQuery`), vue Produits (`ProductQuery`), espace personnel, projection
  `MapQuery → MapProjection`, agrégation, codes `MAP-ERR-*`/`PRD-*`, tests nommés.
- `docs/contracts/C-06-routes.md` — **unique registre des routes, alias et paramètres
  d'URL**, y compris `/explore`, les paramètres de carte et les URIs `arch://`.
- `docs/documentation-governance.md` — matrice de propriété : contrats normatifs pour les
  faits exacts, specs narratives pour le reste (D-044).
- `technical-specifications.md` §15.0/§15.2 — avenant : le portail est l'accueil (`#/`),
  l'Explorer est sur `#/explore` (vue Produits `#/products` en alias), la carte sur `#/map`,
  l'Atelier reste la surface d'édition secondaire, et la navigation est limitée à trois
  destinations (D-043, Option B). Les routes exactes sont renvoyées à
  `docs/contracts/C-06-routes.md` (D-044).
- `docs/contracts/` — contrats MVP3 gelés (C-01..C-09), conservés ; C-10 est additif.

## État implémenté (v0.4 + MVP3)

L'accueil est le **portail Vue d'ensemble** (`#/`). L'**Explorer** multi-objets est sur
`#/explore` ; sa vue **Produits** est servie sur `#/products` (alias). La **Carte de
l'entreprise** est sur `#/map` (`MapQuery::map_default()`). L'Atelier est une surface
d'édition secondaire.

> **Option B livrée.** `#/explore`, les favoris, les responsabilités dérivées de
> `Team.memberUserIds`, les récents et les vues sauvegardées sont implémentés. `#/products`
> reste un alias de `#/explore?type=product`.

### Le portail Vue d'ensemble (`#/`)

- accueil « Vue d'ensemble », section **Lecture de l'entreprise** ;
- trois projections du même référentiel, ouvertes sur les **value streams** (D-045) :
  value streams, capacités, organisation ;
- tuiles de value streams avec proposition de valeur, propriétaire, étapes, produits,
  capacités et applications ; tuiles de capacités avec maturité, applications, business
  units, criticité ; chaque tuile ouvre sa fiche ;
- perspectives Business, Solution, Data, Integration, Technology, Security et bloc
  Transformation & gouvernance ;
- **Périmètre** (business unit, géographie) et **Date de référence** : deux contrôles
  distincts, partagés et persistés ; recherche locale au portail ;
- sélectionner une business unit parente inclut ses sous-unités dans la lecture du
  portail, de l'Explorer, de la Bibliothèque, de la Carte et du Contrôle ;
- application du périmètre au portail, à l'Explorer, aux listes produits/équipes/value
  streams/capacités de la Bibliothèque, à la Carte, à l'inventaire du Contrôle et aux fiches
  business unit ;
- la date de référence filtre les interfaces de la Carte, des fiches business unit et de
  l'inventaire du Contrôle ;
- fiches business unit : capacités, value streams, organisation, applications, interfaces,
  information, technologie, processus, roadmap, décisions et produits de la business unit ;
- limites : géographie et état As-Is/Transition/To-Be non modélisés.

### L'Explorer (`#/explore`) et la vue Produits (`#/products`)

- annuaire multi-objets : produits, value streams, capacités, applications, interfaces,
  équipes, business units, infrastructure ; onglet de type, recherche et facettes propres
  au type ;
- **vue Produits** (`#/explore?type=product`, alias `#/products`) : liste de cartes produit
  avec recherche et filtres équipe, type, cycle de vie, criticité, business unit, value
  stream, capacité, application, niveau/exposition d'interface, complétude ;
- chaque carte montre l'équipe accountable, le value stream, les compteurs de capacités,
  applications et interfaces, les signaux et les manques ;
- filtres sérialisés dans l'URL (`#/explore?type=product&team=…&lifecycle=…&capability=…`) ;
- actions : ouvrir la fiche produit, voir le produit sur la carte, épingler, créer un produit ;
- **espace personnel** : favoris, « mes responsabilités » dérivées de `Team.memberUserIds`,
  récents et vues sauvegardées, locaux à l'utilisateur et hors du snapshot ;
- l'Explorer reste une surface de navigation, pas un inventaire de contrôle ni une CMDB.

### La carte v0.4 (`#/map`)

- `#/map` ouvre la carte L0 (scope et niveau Entreprise, lentille primaire Valeur) ; à L0,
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
- fiche value stream : **résumé de couverture capacitaire** et lien vers `#/analysis?vs=…`
  (produits principaux ou contributeurs, étapes du stream, écarts et capacités partagées) ;
- espace **Analyse** (`#/analysis`) : capability map complète filtrable par **value stream
  de lecture**, sans retirer les capacités non réalisées de la hiérarchie ;
- bouton « Charger un exemple » pour un référentiel de démonstration (recherche
  technologique, développement pneu, qualification matériau, industrialisation et
  maintien en série d'un manufacturier de pneumatiques), jamais chargé automatiquement et
  jamais destructif.

Preuves : `cargo test -p archifier-core map::`,
`cargo test -p archifier-repo --test map_acceptance`, `cargo test -p archifier-ui`.
Décisions et écarts : `docs/technical-specifications-decisions.md` (D-023 à D-045),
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
- **Grammaire visuelle** : bandes de couches, zones de propriétaire / espace de vues, frontières, ports,
  versions, états temporels (plein / pointillé / fantôme + texte), zoom sémantique,
  aimantation aux guides.
- **Inspecteur non bloquant** : propriétés issues du profil, propriétaire, documentation,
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
- **Contrôle** (`#/control`) : anomalies cliquables, liens invalides, inventaire assumé,
  conformité des métamodèles, exports. Les fiches n'affichent qu'un résumé qualité et un
  lien filtré (`?object=<id>`) ; le Contrôle accepte aussi `?bu=<id>` et `?vs=<id>` pour
  conserver le périmètre. Chaque anomalie peut être **acquittée** ou **dérogée** : la
  décision est persistée dans le snapshot avec propriétaire, note, date, valideur et
  historique, éditable depuis la ligne du Contrôle, avec filtres de visibilité, échéance de
  revue des dérogations (intervalle de revue configurable, planification +30/+90/+180,
  relance individuelle ou groupée), compteur des dérogations
  à revoir, badge discret dans le menu secondaire, bandeau global dismissible et carte
  Qualité sur le portail, un onglet
  **Décisions** dédié, filtrable par code, statut, propriétaire, business unit, équipe,
  échéance, plages de dates de revue et de création, et ancienneté de mise à jour,
  filtrable par équipe propriétaire des anomalies, triable par code/échéance/statut/objet,
  avec compteurs,
  charge par propriétaire et répartition par business unit/équipe recalculés selon les
  filtres, et historique des relances, vue `?overdue=1` et
  export CSV/TSV/Markdown daté ; la liste des anomalies est elle aussi exportable en CSV
  ou TSV/Markdown daté, avec un **rapport qualité consolidé** Markdown, CSV ou TSV (synthèse,
  répartition par business unit/équipe, décisions + historique détaillé + anomalies), et
  un historique **partagé** des exports qualité (auteur, fichier, horodatage) exportable en
  CSV et purgeable par un administrateur.
  La gouvernance applique des **rôles** (lecteur, contributeur, approbateur, administrateur),
  une **échéance obligatoire** et un **propriétaire distinct du valideur** pour toute
  dérogation, des **actions groupées** (acquitter, déroger, rouvrir) et un **journal
  d'audit** du dépôt ; les revues à venir sont rappelées selon une fenêtre configurable et
  un **centre de notifications** persistant, filtrable et fermable au clavier, permet de
  les acquitter. Une revue peut être **clôturée** depuis la file des revues, avec
  replanification automatique selon la politique effective, et le **plan de revue** est
  exportable en CSV. Le **journal d'audit** qualité se filtre par opération, acteur et
  période et s'exporte en CSV. Un onglet **Pilotage** synthétise les indicateurs de
  gouvernance (décisions sans propriétaire ou sans note, dérogations sans échéance, taux de
  revues échues, âge des ouvertes) et la tendance sur 8 semaines. La politique qualité
  peut être surchargée **par équipe ou business unit**. Le journal des décisions replie ses
  **filtres avancés** (plages de revue, création, mise à jour, BU, équipe).
- **Analyse** (`#/analysis`) : couverture capacitaire, maturité, écarts et capacités
  partagées, avec filtre value stream. La heatmap complète n'est plus rendue dans les
  fiches value stream ou capacité.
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

Puis <http://127.0.0.1:4173/>. Le premier lancement ouvre le **portail Vue d'ensemble**
sur un référentiel **vide** : chargez l'exemple, ou commencez par la vue Produits de
l'Explorer. Aucun formulaire de business unit n'est demandé.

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
