# ADR-026 — La vue a un sujet facultatif, pas un périmètre obligatoire

| | |
|---|---|
| Statut | **Accepté** |
| Date | 22 novembre 2026 |
| Remplace | Le volet « périmètre obligatoire » de l'Atelier (ADR-022 §4, FR-048) et la question ouverte n° 2 de `docs/ux-audit-2026-11-19.md` |
| Portée | Modèle de vue, création dans l'Atelier, vocabulaire, Bibliothèque |
| Décisions liées | ADR-022 (Atelier), ADR-023 (produit pivot), ADR-024, ADR-025, C-01, C-05 |

## Contexte

L'Atelier demandait de **nommer un « périmètre de vue »** avant de créer la première vue.
Ce formulaire était l'ancien « domaine d'atelier » renommé, sans changement de modèle :

- `Repository::create_domain` créait un `ObjectType::Domain` dans `data.domains` ;
- `create_diagram(domain_id, …)` exigeait cet identifiant ;
- l'objet apparaissait ensuite dans `Bibliothèque > Domaines` sous le libellé
  « Domaine historique MVP3 », et dans l'export sous « Domaine ».

Trois problèmes en découlaient.

1. **La spec se contredisait.** FR-040, FR-052, FR-054 et ADR-022 §2 interdisent un
   formulaire préalable et exigent une première valeur en moins de trois minutes. Le
   verrou « nommez le premier périmètre » était exactement ce parcours.
2. **Le mot recouvrait déjà deux autres notions.** `scope` de la Carte (`MapScope`) et
   étendue représentée par une vue (« Applicatif d'un périmètre », aujourd'hui « Paysage
   applicatif »). « Périmètre de vue » se lisait donc comme un cadrage, pas comme un
   conteneur.
3. **Le modèle restait coupé en deux.** Les domaines métier de la Carte
   (`data.map.domains`) et les domaines historiques (`data.domains`) sont deux objets
   distincts. Le message « il ne crée ni équipe ni domaine métier » était techniquement
   vrai, mais l'objet créé restait affiché comme un domaine ailleurs.

L'audit UX avait déjà tranché la direction : « plus de domaine obligatoire ; le périmètre
de vue est un contexte, pas une taxonomie » (`docs/ux-audit-2026-11-19.md`, §5.1), et
laissait la décision formelle ouverte (§8, question 2).

## Décision

### 1. Aucun objet à créer avant une vue

`/atelier` ouvre directement le choix d'intention et la création. Il ne demande ni nom de
périmètre, ni domaine, ni formulaire préalable. Le premier geste reste « créer une vue ».

### 2. Une vue porte un sujet facultatif

`Diagram` reçoit `subject_id: Option<ObjectId>` (C-01) :

- il désigne l'objet natif que la vue documente : **produit, capacité ou value stream** ;
- `None` signifie **vue libre** — c'est un état normal, pas un manque ;
- le sujet peut être précisé ou retiré plus tard depuis l'en-tête de la vue
  (`set_diagram_subject`), sans migration destructive.

Une **équipe n'est pas un sujet** : c'est un propriétaire. Le sujet dit *ce que la vue
documente*, pas *qui la possède*. Le propriétaire reste traité à la formalisation
(`DSG-001`) et par l'espace de vues.

Le sujet est une **référence**, pas une copie : renommer le produit ne renomme pas la vue
et ne duplique aucune donnée.

### 2 bis. Le sujet est réel, pas décoratif

- Les fiches **produit, capacité et value stream** listent leurs vues authored
  (`views_for_subject`) et proposent « Créer une vue »
  (`#/design/new?subject=<id>`).
- L'en-tête de `/design/:id` permet de changer le sujet à tout moment.
- La Bibliothèque et le titre de la vue reflètent le sujet.

### 2 ter. L'action de création reste visible

L'écran `/atelier` garde une **barre de création collante** en bas : titre vivant de la vue
à créer, **combobox recherchable** « Rattacher à (facultatif) » groupée par type, bouton
« Créer cette vue ». L'utilisateur ne descend plus deux écrans pour trouver l'action. Le
guide de première vue n'apparaît qu'au premier lancement (mémorisé) et peut être rouvert.

### 3. L'ancien domaine devient un espace interne, jamais demandé

Les vues ont toujours besoin d'un `responsible_domain_id` pour l'intégrité du référentiel.
`ensure_free_view_domain()` garantit un espace unique, `Vues libres`
(`vues-libres`), créé à la demande. Il est :

- invisible dans le parcours de création ;
- filtré de la liste des espaces de la Bibliothèque ;
- disponible pour la formalisation (`DSG-001`) tant que l'utilisateur n'a pas choisi un
  propriétaire réel.

Les anciens domaines restent lisibles comme **espaces de vues** ; ils ne sont plus le
prérequis d'une vue.

### 4. Le propriétaire se décide à la publication, pas à la création

`DSG-001` continue d'exiger un domaine responsable pour formaliser une forme. Cette
décision appartient à l'inspecteur, au moment où l'utilisateur publie un objet — pas à
l'écran d'ouverture. La création d'une vue n'engage aucune propriété.

### 5. Vocabulaire

| Notion | Terme retenu | Terme abandonné |
|---|---|---|
| Ce que la vue documente | **Sujet** (facultatif) | « périmètre de vue » |
| Vue sans sujet | **Vue libre** | « domaine d'atelier » |
| Conteneur de vues historique | **Espace de vues** | « domaine historique » |
| Étendue d'une projection de Carte | **Périmètre** (`scope`) | — |

« Périmètre » reste réservé au `scope` de la Carte et au cadrage d'une vue. Il ne désigne
plus un objet du référentiel créé dans l'Atelier.

## Conséquences

### Positives

- Première valeur sans prérequis : l'Atelier ne demande plus de nommer une taxonomie.
- Un seul vocabulaire par notion ; « domaine métier » reste réservé à la Carte.
- Les vues libres sont représentables et publiables sans créer de faux domaine.
- Le modèle reste additif : `subject_id` est `Option`, sérialisé seulement s'il existe.

### Négatives, acceptées

- Une vue libre n'a pas de propriétaire explicite avant sa première formalisation ; c'est
  assumé, et `DSG-001` le signale au bon moment.
- Les anciens domaines restent dans les snapshots ; ils sont relus comme des espaces, pas
  migrés.
- Changer le sujet ne renomme pas automatiquement la vue : son titre reste un choix
  éditorial. La Bibliothèque distingue le titre et le sujet.

## Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Aucun formulaire de périmètre dans l'Atelier | `atelier_does_not_require_a_perimeter` |
| Une vue libre crée un seul espace interne, sans demander | `free_view_creates_one_internal_workspace_without_asking` |
| Une vue sans sujet reste valide | `view_without_subject_is_a_free_view` |
| Le sujet est persisté et peut être retiré | `view_subject_is_persisted_and_can_be_changed` |
| Un sujet inconnu est refusé | `unknown_subject_is_rejected` |
| La Bibliothèque expose le sujet, pas l'espace interne | `view_card_exposes_the_subject_not_the_internal_workspace` |
| Les fiches objet listent leurs vues authored | `authored_views_are_listed_for_their_subject` |
| L'action de création est toujours visible | `atelier_does_not_require_a_perimeter` (barre collante) |
| Le sujet est éditable depuis l'en-tête | `view_subject_is_editable_from_the_design_header` |
| Le sélecteur est recherchable et groupé | `subject_picker_is_searchable_and_grouped` |
| Les fiches produit, capacité et value stream listent les vues | `object_pages_list_authored_views` |

## Références

- `functional-specifications.md` — FR-040, FR-048, FR-052, FR-054, `DSG-001`.
- `docs/ux-audit-2026-11-19.md` — §5.1, §6 (Sprint 4), §8 (question 2).
- `docs/contracts/C-01-view-command.md`, `docs/contracts/C-05-view-template.md`.
- `crates/core/src/model.rs` — `Diagram::subject_id`.
- `crates/repo/src/lib.rs` — `ensure_free_view_domain`, `create_diagram_with_subject`,
  `set_diagram_subject`.
- `crates/ui/src/routes/atelier.rs` — création directe, sujet facultatif.
