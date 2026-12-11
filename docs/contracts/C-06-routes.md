# C-06 — Table des routes, alias et liens partagés

| | |
|---|---|
| **Réf.** | C-06 |
| **Version** | 1.13 — 9/12/2026 (séparation Qualité / Analyse : `/analysis` et `/control/links`) |
| **Propriétaire** | Dev « Navigation & espaces » — `crates/ui/src/router.rs` |
| **Sources** | §15.2, §15.4 ; FR-040, FR-048, FR-051, FR-068/069, FR-087 ; VD-01, VD-13, VD-18, VD-19 ; D-012, D-026, D-027 |
| **Dépend de** | C-03 (`ViewIntent`), C-02 (`ViewFraming`) |

> **Avenant D-023, D-024, D-025, D-027, D-028, D-042, D-043, D-044 et D-045.** Le chemin `/` est le **portail Vue d'ensemble** (D-028/D-043) ; la carte est sur `/map` avec `MapQuery::map_default()`. L'Atelier est une surface secondaire (`/atelier`, `/design/:id`, `/view/diagrams/:id`). **C-06 est l'unique registre des routes, alias et paramètres d'URL** ; C-10 définit les requêtes et la projection de carte, et renvoie ici. La page `/business-units` est l'espace **Organisation** (`?focus=<id>`, alias `#/organisation`) ; `/sites` gère les géographies. L'ancienne route `/domains` reste un alias. Aucune route existante n'est supprimée.
>
> **Avenant Option B (6/12/2026) — Explorer remplace Portefeuille comme destination.** La cible expose trois destinations de lecture : **Vue d'ensemble** (`/`), **Explorer** (`/explore`) et **Carte** (`/map`). L'Explorer est un **annuaire multi-objets** : le catalogue produit devient sa **vue Produits** (`type=product`), pas une destination. `#/explore` est la route canonique **implémentée** ; `#/products` reste valide et devient l'**alias** de `#/explore?type=product&…`, en conservant `ProductQuery`, ses filtres et ses liens profonds. `Route::Explore` et `Route::Products` coexistent : le second est conservé pour les liens existants et les tests D-025.
>
> **Avenant séparation Qualité / Analyse (9/12/2026).** Le contrôle qualité et l'analyse de couverture sont deux espaces secondaires distincts. `/control` reste l'unique registre des **contrôles de conformité** (anomalies, liens invalides, inventaire, conformité du métamodèle, exports) ; il expose désormais `/control/links` et accepte `?object=<id>`, `?bu=<id>` et `?vs=<id>` pour les liens profonds et le filtrage de périmètre. `/analysis` est l'espace de **lecture de décision** : couverture capacitaire, maturité, écarts et capacités partagées, avec `?vs=<id>` et `?capability=<id>` pour conserver le contexte. La couverture capacitaire n'est plus rendue comme un tableau de bord dans les fiches value stream ou capacité : ces fiches gardent un résumé et un lien vers `/analysis`. Aucune route existante n'est supprimée.
>
> **Avenant gouvernance qualité (11/12/2026).** Les décisions de `/control/decisions` sont soumises à des **rôles** (`READER`, `CONTRIBUTOR`, `APPROVER`, `ADMIN`) : le contributeur acquitte ou rouvre, l'approbateur déroge et reporte, l'administrateur gère la politique et les rôles. Une dérogation exige une échéance valide et un propriétaire distinct du valideur. Les actions groupées (acquitter, déroger, rouvrir) restent sur la même route ; aucun paramètre d'URL supplémentaire n'est requis. Les changements sont tracés dans le journal d'audit du dépôt et exposés dans le journal des décisions.
>
> **Avenant finitions qualité (11/12/2026).** La politique qualité se surcharge par équipe ou business unit dans les Réglages ; l'historique des exports devient partagé dans le snapshot ; un centre de notifications persistant acquitte les alertes par utilisateur ; les filtres avancés du journal (plages de revue, création, mise à jour, BU, équipe) sont repliés. Aucune route supplémentaire n'est créée.
>
> **Avenant pilotage qualité (11/12/2026).** `/control/pilotage` ajoute un onglet de lecture dans le Contrôle : indicateurs de gouvernance et tendance sur 8 semaines. Aucun indicateur n'est déplacé vers les pages de conception, de lecture ou `/analysis`.

## 1. Décision de transport : routage par fragment (inchangé)

Le produit reste en **routage par fragment** (`#/…`), conformément à D-012 : aucun
serveur n'a besoin de réécrire les URL, et un lien `arch://` se résout en ancre. Les
chemins de ce contrat sont des **chemins logiques** ; la forme réelle est `#/<chemin>`.

> **Écart historique corrigé le 6/12/2026.** Les anciennes §15.1/§15.2 décrivaient un
> routage `history` avec repli SPA. D-012 impose le fragment ; la spec technique renvoie
> désormais ici et ne décrit plus un transport concurrent. Voir
> `technical-specifications-lot3.md` §2 pour l'historique.

Conséquences :

- Toute route ci-dessous est atteignable par `#` + chemin.
- Un serveur statique suffit (`node scripts/serve.mjs 4173`).
- Les alias restent valides **sans redirection d'historique** : on peut coller un ancien
  lien et atterrir sur le bon écran ; les liens générés utilisent la forme canonique.

## 2. Table exacte

Les routes ci-dessous sont **implémentées** dans `crates/ui/src/router.rs`. Les routes
cibles non encore parsées sont listées séparément en §2.1.

| Chemin logique | Fragment | Écran | Posture | Source de vérité |
|---|---|---|---|---|
| `/` | `#/` | **Vue d'ensemble** — portail de lecture (alias : `#/landscape`) | lecture | D-028, D-043 |
| `/explore` | `#/explore` | **Explorer** — annuaire multi-objets et espace personnel (`?type=…&view=…&saved=…&q=…&facet=…&sort=…`) | lecture | Option B |
| `/products` | `#/products` | **Vue Produits de l'Explorer**, filtrable (`ProductQuery`) — alias de `/explore?type=product`. Forme canonique : `#/explore?type=product&…` ; `#/products?…` et `#/?…` restent des alias de compatibilité. | lecture | D-025, avenant Option B |
| `/map` | `#/map` | **Carte de l'entreprise** (`MapQuery::map_default()`) | lecture | C-10, D-023/024 |
| `/map/enterprise` | `#/map/enterprise` | **Alias** de `/map?scope=ENTERPRISE&level=ENTERPRISE` | lecture | C-10 |
| `/products/:id` | `#/products/:id` | Page produit (L2) | lecture | C-10 |
| `/teams/:id` | `#/teams/:id` | Page équipe | lecture | C-10 |
| `/value-streams/:id` | `#/value-streams/:id` | Page value stream | lecture | C-10 |
| `/value-streams/:id/stages/:stageId` | `#/value-streams/:id/stages/:stageId` | Étape de value stream, processus BPMN éventuel | lecture | C-10 |
| `/capabilities/:id` | `#/capabilities/:id` | Page capacité | lecture | C-10 |
| `/applications/:id` | `#/applications/:id` | Page application (L3) | lecture | C-10 |
| `/applications/:id/components/:compId` | `#/applications/:id/components/:compId` | Composant applicatif | lecture | C-10 |
| `/infrastructure/:id` | `#/infrastructure/:id` | Page nœud (L4) | lecture | C-10 |
| `/interfaces/:id` | `#/interfaces/:id` | Page interface depuis la carte | lecture | C-10 |
| `/business-units?focus=` | `#/business-units?focus=<id>` | **Organisation** — gestion des business units : création, hiérarchie, fusion, suppression, rattachement. Alias : `#/domains`, `#/organisation` | lecture/écriture | D-042, D-043, C-09 |
| `/business-units/:id` | `#/business-units/:id` | Fiche business unit (unité d'organisation). Alias : `#/domains/:id`, `#/business-domains/:id` | lecture | C-10, D-042 |
| `/sites` | `#/sites` | **Géographies** — gestion des sites | lecture/écriture | D-029, D-043 |
| `/atelier` | `#/atelier` | Atelier : dernière vue éditée, sinon « Nouvelle vue » | conception | `localStorage: archifier:last_view` |
| `/design/new?intent=&subject=` | `#/design/new?intent=<intent>&subject=<id>` | Création depuis une intention et/ou un sujet (produit, capacité, value stream) | conception | C-03, C-05, D-026 |
| `/design/:id` | `#/design/:id` | Atelier, édition | **conception** | C-01, C-02 |
| `/view/diagrams/:id` | `#/view/diagrams/:id` | Atelier, lecture partagée | **lecture** | C-01, C-02 |
| `/model/diagrams/:id` | `#/model/diagrams/:id` | **alias** de `/design/:id` | conception | §15.2 |
| `/library` | `#/library` | Bibliothèque, onglet Vues | — | §15.4 |
| `/library/views` | `#/library/views` | Vues filtrées (couvertures) | — | VD-15 |
| `/library/products` | `#/library/products` | Bibliothèque, onglet Produits | — | §15.4 |
| `/library/teams` | `#/library/teams` | Bibliothèque, onglet Équipes | — | §15.4 |
| `/library/value-streams` | `#/library/value-streams` | Bibliothèque, onglet Value streams | — | §15.4 |
| `/library/capabilities` | `#/library/capabilities` | Bibliothèque, onglet Capacités | — | §15.4 |
| `/library/business-units` | `#/library/business-units` | Bibliothèque, onglet Business units & espaces (alias `#/library/domains`) | — | §15.4 |
| `/library/objects` | `#/library/objects` | Bibliothèque, onglet Objets | — | §15.4 |
| `/library/interfaces` | `#/library/interfaces` | Bibliothèque, onglet Interfaces | — | §15.4 |
| `/library/stories` | `#/library/stories` | Bibliothèque, onglet Stories | — | §15.4 |
| `/library/reviews` | `#/library/reviews` | Bibliothèque, onglet Revues | — | §15.4 |
| `/library/domains/:id` | `#/library/domains/:id` | **alias** de `/business-units/:id` | — | §15.4 |
| `/view/domains/:id` | `#/view/domains/:id` | **alias** de `/business-units/:id` | — | §15.2 |
| `/search?q=` | `#/search?q=` | Recherche transversale | — | FR-016 |
| `/control?object=&bu=&vs=&team=` | `#/control?object=<id>&bu=<id>&vs=<id>&team=<id>` | Contrôle, onglet Anomalies, filtré sur un objet, un périmètre ou une équipe | — | VD-16 |
| `/control/links?object=&bu=&vs=` | `#/control/links?…` | Liens invalides et références archivées | — | VD-16 |
| `/control/decisions?object=&bu=&vs=&overdue=` | `#/control/decisions?…&overdue=1` | Décisions de traitement ; `overdue=1` isole les dérogations à revoir | — | VD-16, FR-088 |
| `/control/pilotage` | `#/control/pilotage` | Pilotage qualité : indicateurs de gouvernance et tendance sur 8 semaines | — | VD-16, FR-104 |
| `/control/inventory?object=&bu=&vs=` | `#/control/inventory?…` | Inventaire assumé | — | VD-16 |
| `/control/coverage?object=&bu=&vs=` | `#/control/coverage?…` | Conformité du métamodèle | — | VD-16 |
| `/control/exports?object=&bu=&vs=` | `#/control/exports?…` | Exports / imports | — | VD-16 |
| `/analysis` | `#/analysis?vs=<id>&capability=<id>` | **Analyse** — couverture capacitaire, maturité, écarts | lecture | VD-16, FR-060, FR-068/069 |
| `/view/elements/:id` | `#/view/elements/:id` | Fiche d'élément | — | VD-19 |
| `/view/relationships/:id` | `#/view/relationships/:id` | Fiche de relation (type, extrémités) | — | VD-19, `arch://` |
| `/view/interfaces/:id` | `#/view/interfaces/:id` | Fiche d'interface | — | VD-19 |
| `/view/versions/:id` | `#/view/versions/:id` | Fiche d'interface, version ciblée | — | VD-19, `arch://` |
| `/view/stories/:id` | `#/view/stories/:id` | Lecteur de Story | — | VD-13 |
| `/view/reviews/:id` | `#/view/reviews/:id` | Revue | — | VD-13 |
| `/view/at/:timestamp` | `#/view/at/2027-08-01T00:00:00Z?view=<id>` | Lecture à la date T | lecture | VD-12 |
| `/graph/:id` | `#/graph/:id` | Graphe de dépendances (secondaire) | — | FR-028 |
| `/settings` | `#/settings` | Profil, fuseau, à propos | — | §15.2 |

### 2.1 Routes cibles (contrat, non encore dans `Route`)

| Chemin logique | Écran | Statut |
|---|---|---|
| `/products/:id/applications/:appId` | Application dans le contexte du produit | cible v0.4 |
| `/sites/:id` | Fiche site | cible v0.4 |
| `/portfolios/:id` | Page portefeuille | cible v0.4 |
| `/login` | Authentification serveur | cible serveur |
| `/_design`, `/_design/...` | Galerie du design system (interne) | cible interne |

Une route cible ne doit pas être utilisée comme si elle était implémentée : elle est
documentée pour réserver le chemin et l'écran, pas pour prouver un parcours.

Routes **supprimées** : aucune. `#/products` reste valide et devient l'alias de la vue
Produits de l'**Explorer** (`#/explore?type=product`) ; l'Explorer est la destination
canonique cible. `#/` ouvre le **portail Vue d'ensemble** ; la carte est sur `#/map`.
L'Atelier reste sur `#/atelier` et conserve `#/design/:id` / `#/view/diagrams/:id` ;
`#/organisation` est un alias de gestion des business units.

## 3. Type de route (contrat)

```rust
pub enum Route {
    /// Portail Enterprise Landscape, accueil `/`.
    Landscape,
    /// Explorer, annuaire multi-objets, `#/explore` (Option B).
    Explore(ExplorerQuery),
    /// Vue Produits de l'Explorer, `#/products` (D-025) — alias de
    /// `#/explore?type=product`.
    Products(ProductQuery),
    /// Carte de l'entreprise et navigation par zoom (D-023/025).
    Map(MapQuery),
    Product { id: ObjectId },
    Team { id: ObjectId },
    ValueStream { id: ObjectId },
    ValueStreamStage { value_stream: ObjectId, stage: ObjectId },
    Capability { id: ObjectId },
    Application { id: ObjectId },
    ApplicationComponent { application: ObjectId, component: ObjectId },
    Infrastructure { id: ObjectId },
    MapInterface { id: ObjectId },
    BusinessUnit { id: ObjectId },
    BusinessUnits { focus: Option<ObjectId> },
    Sites,
    Atelier,
    ViewNew {
        intent: Option<ViewIntent>,
        subject: Option<ObjectId>,
    },
    ViewEditor { id: ObjectId, link: ViewLink },
    ViewReader { id: ObjectId, link: ViewLink },
    Library { tab: LibraryTab },
    DomainSummary { id: ObjectId },
    Search { q: String },
    Control {
        tab: ControlTab,
        query: ControlQuery,
    },
    Analysis {
        value_stream: Option<ObjectId>,
        capability: Option<ObjectId>,
    },
    Element { id: ObjectId },
    Relationship { id: ObjectId },
    Interface { id: ObjectId, version: Option<ObjectId> },
    Version { id: ObjectId },
    Story { id: ObjectId },
    Review { id: ObjectId },
    ViewAt { at: String, view: Option<ObjectId> }, // `at` = RFC 3339
    Graph { id: ObjectId },
    Settings,
    NotFound(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ControlQuery {
    pub object: Option<ObjectId>,
    pub business_unit: Option<ObjectId>,
    pub value_stream: Option<ObjectId>,
    pub team: Option<ObjectId>,
    pub overdue: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewLink {
    pub zoom: Option<f64>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub focus: Vec<String>,     // NodeId
    pub dim: bool,
    pub caption: Option<String>,
    pub t: Option<String>,      // curseur temporel, RFC 3339
}
```

`LibraryTab` ∈ `Views | Products | Teams | ValueStreams | Capabilities | BusinessUnits | Objects | Interfaces | Stories | Reviews`.
`ControlTab` ∈ `Anomalies | Links | Decisions | Inventory | Coverage | Exports`.

`ProductQuery` et `MapQuery` sont définis par C-10. `ExplorerQuery` est défini par C-10
§6.5. `Route::Landscape` rend le portail Vue d'ensemble ; `Route::Explore` rend l'Explorer
`#/explore` ; `Route::Products` rend la vue Produits `#/products`, alias de
`#/explore?type=product`. Les deux variantes coexistent ; les liens générés utilisent
`Explore`. Toute divergence est un écart de contrat, pas une liberté d'implémentation.

## 4. Paramètres de lien partagé

Forme **canonique** générée par « Copier le lien » d'une vue en lecture :

```text
#/view/diagrams/01J…?zoom=0.9&x=120&y=40&focus=n1,n4&dim=1&t=2027-08-01T00:00:00Z&caption=Migration%20v1
```

| Paramètre | Type | Défaut | Règle |
|---|---|---|---|
| `zoom` | décimal `0.25..4` | absent = cadrage persisté | Hors bornes : ignoré, avertissement `LINK-002`. |
| `x`, `y` | décimal | `0` | Pan en coordonnées monde, avant `zoom`. |
| `focus` | `NodeId` séparés par `,` | vide | Un id inconnu est ignoré individuellement (`LINK-003`), les autres s'appliquent. |
| `dim` | `0`/`1` | `0` | Atténuation des non-focus. |
| `t` | RFC 3339 | absent | Curseur temporel du lien ; n'écrit **aucune** donnée. |
| `caption` | texte URL-encodé | vide | Légende de cadrage, affichée en lecture. |

Règles :

1. Un lien partagé ouvre **toujours** la posture lecture, même si le demandeur est
   l'auteur : c'est un contrat de lecture, pas d'édition.
2. Le cadrage du lien **prime** sur le cadrage persisté, sans le réécrire. Fermer le lien
   ne modifie pas la vue.
3. Le cadrage est restitué **à l'identique** (NFR-030) : zoom, pan, focus, atténuation,
   légende, curseur.
4. `focus` est canonicalisé (ordre lexicographique, doublons retirés) pour produire des
   liens reproductibles.
5. Aucun paramètre ne transporte de secret, de sélection d'édition ni d'historique.

### 4.1 Paramètres de carte (`#/map`)

C-10 définit `MapQuery`, la projection et les lentilles ; C-06 fixe la sérialisation URL.

| Paramètre | Type | Défaut | Règle |
|---|---|---|---|
| `scope` | `ENTERPRISE` ou `KIND:id` | `ENTERPRISE` | Inconnu → `ENTERPRISE` + `MAP-ERR-001`. |
| `level` | `MapLevel` | déduit du scope | Incompatible → niveau le plus proche + `MAP-ERR-002`. |
| `lens` | `MapLens` répétable | `VALUE` à L0/L1, `INTERFACE` à L2/L3, `TECHNOLOGY` à L4 (D-045) | Au moins une ; inconnue ignorée avec avertissement. |
| `date` | RFC 3339 | absent | Date illisible → `MAP-ERR-006`, carte sans curseur. |
| `focus` | IDs séparés par `,` | vide | IDs inconnus ignorés individuellement. |
| `filter` | `clé:valeur` séparés par `,` | vide | Filtre inconnu ignoré avec avertissement. |
| `caption` | texte URL-encodé | vide | Légende de lien partagé. |

Règles :

1. Un lien de carte ouvre toujours en lecture, même pour l'auteur.
2. Le lien ne transporte ni sélection d'édition, ni secret, ni état de formulaire, ni
   `mode=edit`. Le mode est une préférence de session, jamais un paramètre partagé.
3. Le lien est reproductible : mêmes paramètres + même révision ⇒ même projection.
4. La forme canonique est `#/map?scope=…&level=…&lens=…` ; `#/map/enterprise` est un alias
   de `scope=ENTERPRISE&level=ENTERPRISE`.

### 4.2 Paramètres de l'Explorer (`#/explore`)

C-10 §6.5 définit `ExplorerQuery`, les facettes par type et les vues personnelles ; C-06
fixe la sérialisation URL.

| Paramètre | Type | Défaut | Règle |
|---|---|---|---|
| `type` | `ALL` ou type d'objet navigable | dernier type consulté, sinon `ALL` | Type inconnu → `ALL` + avertissement. |
| `view` | `ALL` \| `FAVORITES` \| `MINE` \| `RECENT` | `ALL` | Vue personnelle ; `MINE` exige l'appartenance utilisateur↔équipe. |
| `saved` | identifiant de vue sauvegardée | absent | Vue inconnue → `ALL` + avertissement ; ne révèle pas les vues d'un autre utilisateur. |
| `q` | texte URL-encodé | vide | Recherche transversale sur le nom et les sous-titres. |
| `facet` | `clé:valeur` séparés par `,` | vide | Facette inconnue ignorée avec avertissement ; les clés autorisées dépendent de `type`. |
| `sort` | énumération propre au type | défaut du type | Tri inconnu → défaut. |

Règles :

1. La vue Produits est la forme canonique `#/explore?type=product&…` ; `#/products?…` est
   l'alias qui applique `type=product` et conserve les filtres produit existants.
2. Un lien profond restaure `type`, `view`, `saved`, `q`, `facet` et `sort`, sans écrire de
   préférence utilisateur.
3. Les vues personnelles (`FAVORITES`, `MINE`, `RECENT`) et les vues sauvegardées sont
   **locales à l'utilisateur courant** ; elles ne sont ni exportées dans le snapshot ni
   partagées par un lien. Le lien partage la requête, jamais l'identité.
4. La recherche transversale ne remplace pas la recherche globale `#/search` : elle filtre
   l'Explorer courant.

## 5. Alias et liens `arch://`

| `arch://` | Route résolue | Note |
|---|---|---|
| `arch://domain/{id}` | `#/library/domains/{id}` | Changement de cible : ancienne `#/view/domains/{id}` reste valide. |
| `arch://element/{id}` | `#/view/elements/{id}` | Inchangé. |
| `arch://relationship/{id}` | `#/view/relationships/{id}` | **Route ajoutée** : elle manquait et produisait « page introuvable ». |
| `arch://interface/{id}` | `#/view/interfaces/{id}` | Inchangé. |
| `arch://version/{id}` | `#/view/versions/{id}` | **Route ajoutée** : résout l'interface porteuse puis cible la version. |
| `arch://story/{id}` | `#/view/stories/{id}` | Inchangé. |
| `arch://review/{id}` | `#/view/reviews/{id}` | Inchangé. |
| `arch://diagram/{id}` | `#/view/diagrams/{id}` | Lecture ; `ArchUri::route()` reste inchangé. |

### 5.1 URIs cibles (non encore dans `ArchKind`)

| URI | Route résolue | Statut |
|---|---|---|
| `arch://product/{id}` | `#/products/{id}` | cible v0.4 |
| `arch://team/{id}` | `#/teams/{id}` | cible v0.4 |
| `arch://value-stream/{id}` | `#/value-streams/{id}` | cible v0.4 |
| `arch://stage/{id}` | `#/value-streams/{valueStreamId}/stages/{id}` | cible v0.4 |
| `arch://capability/{id}` | `#/capabilities/{id}` | cible v0.4 |
| `arch://application/{id}` | `#/applications/{id}` | cible v0.4 |
| `arch://node/{id}` | `#/infrastructure/{id}` | cible v0.4 |
| `arch://site/{id}` | `#/sites/{id}` | cible v0.4 |
| `arch://business-unit/{id}` | `#/business-units/{id}` | cible v0.4 |

Une URI cible n'est pas encore résolue par `ArchUri` ; elle ne doit pas être utilisée dans
un document ou un test comme si elle l'était.

Un lien `arch://` vers un objet archivé s'ouvre avec un bandeau « objet archivé » ; il
n'est **pas** une erreur 404. Seul un identifiant inexistant produit `LINK-001`.

## 6. Règles de rendu de la coque

- `/` ne rend **jamais** une liste de domaines, un tableau de bord ni un inventaire : c'est
  le portail **Vue d'ensemble**. Tests bloquants : `home_opens_overview_portal`.
- `#/explore` rend l'**Explorer** : annuaire multi-objets et espace personnel, jamais la
  carte ni l'Atelier. La vue Produits est `#/explore?type=product`. Test bloquant :
  `explore_route_opens_explorer`.
- `#/products` rend la **vue Produits** (`ProductQuery`), jamais la carte ni l'Atelier ; la
  route est l'alias de `#/explore?type=product` et conserve les filtres existants. Tests
  bloquants : `products_route_opens_catalog`,
  `home_deep_link_restores_product_filters` ; test d'alias :
  `products_route_is_explore_product_alias`.
- La Bibliothèque et le Contrôle sont accessibles par la barre latérale, jamais imposés.
- La coque ne contient plus « Domaines » comme entrée de navigation principale ; elle expose
  **Vue d'ensemble · Explorer · Carte**, puis **Bibliothèque · Contrôle · Organisation ·
  Recherche · Réglages**. L'Atelier est une surface secondaire.
- La bascule conception ↔ lecture est un **geste de barre d'outils** qui navigue de
  `#/design/:id` à `#/view/diagrams/:id` (et retour) en **sérialisant le cadrage courant**
  dans le lien. La sélection est conservée en mémoire de session par `view_id`.
- L'écran introuvable propose « Retour à l'accueil » et « Rechercher », jamais « Retour
  aux domaines ».
- `NotFound` conserve la chaîne demandée dans `detail` pour le diagnostic, jamais dans le
  titre affiché.

## 7. Parsing — ordre et robustesse

1. Retirer le `#` initial ; couper à `?` ; découper le chemin sur `/`.
2. Décoder les pourcentages (`%xx`) ; `+` reste un `+` (un fragment n'est pas un
   formulaire). Un encodage invalide : paramètre ignoré, `LINK-002`.
3. Appliquer les alias (`model` → `design`, `view/domains` → `library/domains`).
4. Résoudre la route ; un identifiant invalide produit `NotFound`, jamais un panic.
5. Parser la requête en `BTreeMap<String, String>` (ordre stable).
6. Une route inconnue produit `NotFound` avec la chaîne d'origine.

Aucune route ne dépend de l'ordre d'insertion d'une `HashMap` : les liens générés sont
déterministes (test `share_link_roundtrip_is_reproducible`).

## 8. Tests obligatoires (noms figés)

| Test | Prouve |
|---|---|
| `home_opens_overview_portal` | D-028/D-043 : `/` ouvre le portail Vue d'ensemble, pas le catalogue, la carte ni un inventaire |
| `explore_route_opens_explorer` | Option B : `#/explore` ouvre l'Explorer multi-objets, pas la carte ni l'Atelier |
| `products_route_is_explore_product_alias` | Option B : `#/products?…` ouvre la vue Produits de l'Explorer et conserve ses filtres |
| `products_route_opens_catalog` | D-025 : `#/products` ouvre la vue Produits, pas l'Atelier ni un inventaire |
| `home_deep_link_restores_product_filters` | D-025 : `#/products?team=…&bu=…&lifecycle=…&sort=…` restaure les filtres |
| `map_opens_enterprise_map` | D-023/025 : `/map` ouvre la carte en lecture Produits |
| `design_routes_parse` | VD-01 |
| `model_diagrams_alias_maps_to_design` | VD-01 |
| `legacy_domain_routes_still_resolve` | VD-01 |
| `relationship_and_version_routes_parse` | VD-01 |
| `map_deep_link_restores_context` | VD-13 |
| `share_link_roundtrip_is_reproducible` | C-06 §4 |
| `share_link_opens_read_posture` (cible) | FR-040 |
| `unknown_focus_node_is_ignored_not_fatal` (cible) | LINK-003 |
| `posture_switch_preserves_framing_and_selection` (cible) | FR-048 |
| `library_and_control_routes` | VD-01, VD-15, VD-16 |
| `unknown_routes_are_not_found` | §15.4 |

> `home_opens_overview_portal` remplace le test historique d'accueil au nom obsolète :
> l'ancien nom doit être retiré avec l'ancienne sémantique « `/` = catalogue ».
> Les tests annotés **(cible)** ne sont pas encore présents ; ils sont planifiés avec la
> posture lecture partagée et le protocole de focus.
