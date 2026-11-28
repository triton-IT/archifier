# ADR-027 — La business unit est un axe d'organisation du portefeuille

| | |
|---|---|
| Statut | **Accepté** |
| Date | 23 novembre 2026 |
| Mise à jour | 24 novembre 2026 — cycle de vie et page de gestion |
| Complète | ADR-024 (produit pivot), ADR-025 (accueil portefeuille) |
| Portée | Modèle produit, catalogue d'accueil, filtres, fiches produit, gestion des unités |
| Décisions liées | C-06, C-09, C-10 |

## Contexte

L'accueil est un **catalogue de produits** (ADR-025). Une grille plate répond à « je
cherche un produit », pas à « comment le portefeuille est-il organisé ? ».

Les dimensions existantes ne suffisent pas à elles seules :

- le **value stream** dit pourquoi le produit existe et où il vit sur la carte ;
- le **domaine métier** classe la connaissance, en many-to-many ;
- l'**équipe accountable** possède le produit ;
- le **portefeuille** regroupe l'investissement, mais n'est pas encore projeté à L0 ;
- la **société / entité juridique** n'est pas un axe de carte (ADR-024 §5).

Il manque un axe **organisationnel** stable, lisible dans le catalogue et compatible avec
un groupe multi-entités : la **business unit**.

## Décision

### 1. La business unit est un objet natif

```text
BusinessUnit
  id
  name
  description?
  parentId?: BusinessUnitId
  revision
```

- Elle est **facultative** : un produit peut ne pas en avoir.
- Elle est **unique** par produit (`BU-001`) : au plus une business unit d'appartenance.
- Elle peut avoir une **business unit parente**, sans imposer une hiérarchie complète.
- Elle ne crée ni équipe, ni domaine métier, ni value stream.

### 2. Elle ne remplace aucun autre axe

| Axe | Question | Cardinalité |
|---|---|---|
| Business unit | Qui porte le portefeuille dans l'organisation ? | 0..1 par produit |
| Value stream | Pourquoi le produit existe ? | 1 principal |
| Domaine métier | Quelle connaissance ? | 0..n |
| Équipe accountable | Qui possède ? | 1 |
| Portefeuille | Comment investit-on ? | 0..1 principal |

La business unit est un **axe d'organisation**, pas une taxonomie. Elle ne déplace pas la
géographie de la carte dans cette tranche : L0 reste groupé par value streams.

### 3. L'accueil groupe par business unit

- Si des business units existent, le catalogue affiche des **sections par business unit**,
  avec le nombre de produits.
- Les produits sans business unit forment le groupe **« Sans business unit »**.
- Si aucune business unit n'existe, le catalogue reste une grille plate et propose
  d'en créer une.
- Un filtre **Business unit** est disponible, sérialisé dans l'URL (`bu=…`).
- La carte produit affiche la business unit dans ses métadonnées.

### 4. Création, gestion et rattachement

- La business unit se crée depuis le panneau **Créer** (`CreateKind::BusinessUnit`), avec
  un nom, une description et une unité parente facultative.
- L'accueil garde une entrée **permanente** : menu « ＋ Créer » et lien « Business units ».
  L'invitation de l'état vide n'est plus le seul chemin.
- La page `#/business-units` couvre le cycle de vie complet : créer, renommer, décrire,
  déplacer dans la hiérarchie, **fusionner** et **supprimer**. Elle liste aussi les
  produits non rattachés et permet de les rattacher en un geste.
- Chaque groupe du catalogue propose « ＋ Produit » (business unit présélectionnée) et
  « Gérer » (ouvre la page sur l'unité concernée).
- Le produit peut être créé avec une business unit, rattaché, détaché ou créé depuis sa
  fiche (`BusinessUnitCreate`), sans quitter la fiche.
- Une suppression détache les produits et fait remonter les sous-unités à la parente ;
  aucune donnée produit n'est supprimée.
- Une fusion déplace produits et sous-unités vers la cible, puis supprime la source ; la
  cible ne peut pas être une descendante de la source.
- Aucun rattachement n'est obligatoire ; l'absence n'est pas une anomalie.

### 5. La carte reste lisible

La business unit ne devient **pas** un quartier L0 dans cette tranche. Elle peut :

- filtrer le catalogue ;
- colorer ou filtrer la carte plus tard (lentille Organisation) ;
- devenir un niveau de regroupement supérieur si le besoin multi-entités est confirmé.

Cela évite de superposer deux hiérarchies (business unit et value stream) sur la même
géographie.

## Conséquences

### Positives

- L'accueil raconte l'organisation du portefeuille, pas seulement une liste.
- Les produits sans business unit ne sont pas perdus : un groupe explicite les accueille.
- Le modèle reste additif : `businessUnitId` est optionnel et sérialisé seulement s'il
  existe.
- La société juridique reste hors du modèle ; la business unit est l'axe organisationnel
  par défaut.

### Négatives, acceptées

- Une business unit mal renseignée crée un groupe inutile ; le filtre, le renommage et la
  fusion permettent de la corriger sans perdre les rattachements.
- La carte L0 ne montre pas encore la business unit comme quartier : c'est une décision
  explicite, pas un oubli.
- Le premier lancement ne demande pas de business unit : elle reste facultative.

## Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Un produit a au plus une business unit | `product_has_at_most_one_business_unit` |
| Le nom d'une business unit est unique | `business_unit_names_are_unique` |
| Le catalogue filtre par business unit | `catalog_filters_by_business_unit` |
| Le catalogue groupe par business unit et isole les non rattachés | `catalog_groups_by_business_unit` |
| Le filtre business unit est restauré depuis l'URL | `home_deep_link_restores_product_filters` |
| La création d'une business unit ne crée rien d'autre | `business_unit_does_not_create_team_or_domain` |
| Une unité peut avoir une parente | `business_unit_can_have_a_parent` |
| Une modification refuse les cycles | `business_unit_update_renames_moves_and_rejects_cycles` |
| Une suppression détache les produits et replace les enfants | `business_unit_delete_detaches_products_and_reparents_children` |
| Une fusion déplace produits et enfants | `business_unit_merge_moves_products_and_children` |
| La page de gestion expose le cycle de vie | `business_units_page_manages_the_full_lifecycle` |
| L'accueil garde une création permanente | `home_has_a_permanent_create_entry_and_group_actions` |

## Références

- `functional-specifications.md` — FR-057, FR-082, FR-083.
- `docs/contracts/C-10-produit-carte-navigation.md` — `BU-001..003`, `ProductQuery`.
- `docs/contracts/C-06-routes.md` — paramètre `bu`.
- `docs/contracts/C-09-repository-surface.md` — `map_create_business_unit`,
  `map_set_product_business_unit`.
- `docs/ui-spec.md` — accueil groupé, fiche produit.
