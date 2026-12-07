# Audit des doublons documentaires — contrats vs spécifications

| | |
|---|---|
| **Document** | Audit des recouvrements entre `docs/contracts/` et les spécifications fonctionnelle, UI/UX et technique |
| **Date** | 6 décembre 2026 |
| **Statut** | **Audit — corrections appliquées le 6/12/2026** (routes, `MAP-020`/`MAP-026`, `Route`, codes `MAP-ERR-*`, cardinalités, géographie) |
| **Périmètre** | `docs/contracts/C-01..C-10`, `functional-specifications.md`, `docs/ui-spec.md`, `technical-specifications*.md`, `docs/technical-specifications-decisions.md` |
| **Témoin d'implémentation** | `crates/ui/src/router.rs`, `crates/core/src/map.rs`, `crates/core/src/catalog.rs`, `crates/repo/src/map.rs` |
| **Conclusion** | La séparation contrats / specs est justifiée. Les 7 contradictions observées ont été corrigées et la propriété normative est fixée par D-044. |

## 1. Résumé exécutif

- Le corpus principal représente environ **6 700 lignes / 480 Ko** : 2 605 lignes de contrats (≈150 Ko) et 4 061 lignes de specs principales (≈327 Ko), hors addenda de lots et journal de décisions.
- **35 identifiants `PRD-*` / `BU-*` sont présents à la fois dans `functional-specifications.md` et dans C-10**. 30 sur 35 ont un **texte différent**, parfois sur le fond. C-10 ajoute 4 règles `BU-*` absentes de la spec fonctionnelle.
- Les mêmes faits normatifs existent souvent en **2 à 4 exemplaires** : routes, cinq niveaux de carte, lentilles, intentions, états de croquis, codes, schéma de layout, `ViewCommand`.
- La duplication n'est pas théorique : elle a déjà produit des **contradictions sur la route d'accueil**, un **identifiant `MAP-020` utilisé pour deux règles différentes**, un **enum `Route` incomplet** dans C-06, et des extraits de spec technique qui décrivent encore l'ancien modèle.
- Les contrats restent utiles. Ce qui manque n'est pas un dossier de plus, mais une **règle de propriété normative** : chaque fait exact doit avoir un seul document propriétaire ; les autres documents le résument et renvoient vers lui.

## 2. Méthode

1. Lecture ciblée des sections qui se recouvrent : modèle de domaine, carte, routes, layout, commandes, intentions, croquis, tokens, codes, surface `Repository`.
2. Extraction mécanique des identifiants (`PRD-*`, `BU-*`, `MAP-*`, `DSG-*`, `REV-409`), des routes et des noms de types.
3. Comparaison avec le code et les tests actuels, utilisés comme **témoin de l'état implémenté**, pas comme autorité normative.
4. Mesure des volumes par fichier (`lines`, `words`, `KB`).

Limites : l'audit ne juge pas la qualité produit des règles ; il mesure les recouvrements, les divergences et le coût de maintenance. Les addenda de lots (`technical-specifications-lot1..3.md`) et le journal de décisions sont traités comme des sources historiques, pas comme des documents normatifs concurrents.

## 3. Cartographie : qui dit quoi aujourd'hui ?

| Sujet | Où le fait est défini | Propriétaire recommandé | État |
|---|---|---|---|
| Problème, valeur, parcours utilisateur | `functional-specifications.md`, `README.md` | Spec fonctionnelle | sain |
| Exigences `FR-*`, `NFR-*`, scénarios Gherkin | `functional-specifications.md` | Spec fonctionnelle | sain |
| Grammaire visuelle, écrans, gestes, copy | `docs/ui-spec.md` | Spec UI/UX | sain, mais duplique la carte et les routes |
| Architecture, stack, API, sécurité, tests | `technical-specifications.md` | Spec technique | sain, mais duplique les types et les routes |
| Types et commandes de l'Atelier | C-01 | **C-01** | source, spec technique obsolète |
| Schéma de layout 2 | C-02 | **C-02** | source, spec technique obsolète |
| Intentions de vue authored | C-03 | **C-03** | source, UI et tech résument |
| États de croquis | C-04 | **C-04** | source, UI résume |
| Modèles de vue JSON | C-05 | **C-05** | sain |
| Routes, alias, paramètres de lien | C-06, C-10 §9, tech §15.2, UI §13 | **C-06** | éclaté, incohérent |
| Tokens visuels | C-07 (valeurs), UI (noms) | **C-07** | bon exemple de factorisation |
| Codes et anomalies | C-08, C-10 §11, tech §8, functional §Atelier | **C-08** comme registre, contrats pour le détail | éclaté |
| Surface `Repository` | C-09 | **C-09** | sain |
| Modèle de domaine `Product`, `Team`, etc. | C-10 §2–5, functional §4 | **C-10** | dupliqué, 30 textes divergents |
| Projection de carte, lentilles, ancres | C-10 §6–8/§10, functional §5, UI §4–7 | **C-10** | triplé |
| Décisions et justifications | `technical-specifications-decisions.md` | Journal de décisions | sain |

### 3.1 Scorecard des documents

| Document | Rôle actuel | Duplication | Verdict |
|---|---|---|---|
| `functional-specifications.md` | narration + `FR/NFR` + règles métier | **élevée** : règles `PRD/BU`, carte, routes | à alléger |
| `docs/ui-spec.md` | UI/UX, écrans, gestes | **élevée** : niveaux, grammaire, lentilles, routes | à alléger |
| `technical-specifications.md` | architecture, stockage, API, tests | **élevée** : types, layout, routes | à corriger puis alléger |
| C-01 | commandes | faible | source |
| C-02 | layout | faible | source |
| C-03 | intentions | faible | source |
| C-04 | croquis | faible | source |
| C-05 | modèles JSON | faible | source |
| C-06 | routes | moyenne + incohérences internes | source à réparer |
| C-07 | tokens | faible | **modèle à suivre** |
| C-08 | codes | moyenne | à transformer en registre |
| C-09 | dépôt | faible | source |
| C-10 | domaine + carte + routes + codes | **élevée, y compris interne** | à corriger puis éventuellement scinder |

## 4. Constats P0 — contradictions déjà présentes

### F1. La route d'accueil a quatre versions

La cible D-028/D-043 et le code sont clairs : `/` est le **portail Vue d'ensemble**, `#/products` le **portefeuille**, `#/map` la **carte**. Plusieurs documents disent autre chose.

| Source | Ce qui est affirmé | Statut |
|---|---|---|
| C-06 §2, lignes 35–39 | `/` = Vue d'ensemble, `/products` = portefeuille, `/map` = carte | correct |
| C-06 §6, ligne 160 et §8, ligne 192 | `/` = portefeuille de produits | **obsolète D-025** |
| C-10 §9, ligne 638 | `/` = Carte de l'entreprise | **obsolète pré-D-025** |
| C-10 §6.3 `MAP-020`, ligne 501 | `/` = catalogue produits | **obsolète D-025/D-028** |
| C-10 §12, ligne 752 | `/` = catalogue produits | **obsolète D-025/D-028** |
| `technical-specifications.md` §15.0, ligne 1719 | `/` = Carte | **obsolète** |
| `technical-specifications.md` §15.2, ligne 1785 | `/` = portefeuille de produits | **contredit la ligne 1734** |
| `technical-specifications.md` §15.4, ligne 1826 | « Portefeuille - accueil (`/`) » | **obsolète** |
| `functional-specifications.md` §10, ligne 429 et §14, ligne 595 | « J'ouvre `/`, je vois la carte » | **obsolète** |
| `docs/ui-spec.md` §0/§1 | `/` = portail, `#/products` = portefeuille, `/map` = carte | correct |
| Code `crates/ui/src/router.rs`, lignes 126–132 | `Landscape`, `Products`, `Map` | correct |

Impact : un développeur qui implémente C-10 §9 ou la spec technique §15.0 place la carte à l'accueil, alors que les tests et le routeur font l'inverse. C'est le symptôme exact du coût de la duplication.

**Correctif recommandé** : C-06 devient l'unique registre des routes ; C-10 §9 et tech §15.2 sont remplacés par un lien ; toutes les occurrences de « `/` = carte/portefeuille » sont supprimées.

### F2. `MAP-020` désigne deux règles différentes dans le même contrat

| Emplacement | Sens de `MAP-020` |
|---|---|
| C-10 §6.3, ligne 501 | L'accueil `/` est le catalogue produits |
| C-10 §10, ligne 716 | Une ancre est persistée par objet et par niveau |
| `crates/core/src/map.rs`, ligne 1207 | Ancre persistée (`MAP-020`) |
| `docs/contracts/README.md`, ligne 70 | `MAP-020` = accueil lecture Produits |

Impact : la traçabilité des tests, des anomalies et du journal de gel est cassée. Le code a tranché pour l'ancre ; la règle d'accueil doit disparaître ou être renumérotée.

**Correctif recommandé** : conserver `MAP-020` = ancre (aligné sur le code), supprimer la règle d'accueil devenue sans objet, ou la renuméroter `MAP-026` si elle garde une valeur historique. Mettre à jour le journal du README.

### F3. L'enum `Route` de C-06 ne correspond ni à sa table ni au code

C-06 §2 liste `/`, `/products`, `/map`, `/business-units`, etc. Mais l'enum C-06 §3 (lignes 74–97) ne contient ni `Landscape`, ni `Products`, ni `Map`, ni `Product`, ni `Team`, ni `ValueStream`, ni `BusinessUnit`, ni `BusinessUnits`, ni `Sites`. Il contient encore `DomainSummary`. Le code, lui, expose bien ces variantes (`crates/ui/src/router.rs`, lignes 126–170).

Autre écart : C-06 déclare `ViewEditor { link: Option<ViewLink> }` (ligne 81) alors que le code utilise `ViewLink` non optionnel (ligne 176). La table C-06 mentionne `/sites` dans l'avenant mais aucune ligne de route ne le décrit.

Impact : le contrat n'est pas implémentable tel quel ; il ne peut pas servir de source pour régénérer le routeur.

**Correctif recommandé** : régénérer l'enum depuis le code, ajouter toutes les routes de C-10, aligner `ViewLink`, et faire de C-06 le seul propriétaire des chemins et alias.

### F4. L'URL canonique des filtres produits est ambiguë

- C-10 §6.5, ligne 561 : `#/?team=…&lifecycle=…`
- C-10 §12, ligne 770 : `#/?team=…&lifecycle=…&sort=…`
- C-06 §8, ligne 193 : `#/?team=…&bu=…&lifecycle=…&sort=…`
- `technical-specifications.md` §15.4, ligne 1828 : `#/?team=…`
- D-028/D-043, `docs/ui-spec.md` et C-06 §2 : le portefeuille est sur `#/products`.
- Le code accepte `#/products` comme forme canonique et `#/?…` comme alias historique (`crates/ui/src/router.rs`, test `home_deep_link_restores_product_filters`, ligne 843).

Impact : les liens partagés générés et documentés divergent. Deux tests peuvent passer tout en validant deux URL différentes.

**Correctif recommandé** : `#/products?…` est la forme canonique ; `#/?…` est un alias de compatibilité explicitement marqué. Un seul test de chaque.

### F5. Les règles `PRD-*` / `BU-*` existent en double avec des textes différents

- `functional-specifications.md` : 35 identifiants uniques.
- C-10 : 39 identifiants uniques.
- Intersection : **35 identifiants**.
- Textes identiques : **5 sur 35**. Les 30 autres diffèrent.

Exemples de divergences qui changent le sens :

| ID | Spec fonctionnelle | C-10 |
|---|---|---|
| `PRD-005` | « utilise des applications ; ne les possède pas » | ajoute la relation `PRODUCT_USES_APPLICATION` |
| `PRD-007` | « expose au moins une interface » | ajoute l'anomalie `PLATFORM_WITHOUT_INTERFACE` |
| `PRD-009` | « exactement une équipe qui l'opère » | ajoute « une application partagée reste opérée par une seule équipe » |
| `PRD-015` | « la contribution est datable » | « datée si elle est planifiée » |
| `PRD-021` | « composée de composants, ou feuille assumée » | ajoute « `componentIds` peut être vide » |
| `PRD-024` | fournisseur « produit, application, composant ou nœud » | nomme `providerObjectId` |
| `PRD-028` | « peut être exposée au niveau produit sans être dupliquée » | ajoute `exposure=PRODUCT` et `providerProductId` |
| `PRD-029` | « n'est jamais `PARTNER` ou `PUBLIC` » | « ne peut pas être exposée `PARTNER` ou `PUBLIC` » |
| `PRD-030` | « les consommateurs restent sur l'ancienne » | « une consommation existante reste attachée à l'ancienne version » |
| `BU-001` | business unit « facultative » | « axe d'organisation, pas une taxonomie » |

`PRD-031` et `PRD-032` existent comme règles dans la spec fonctionnelle, mais seulement comme codes/anomalies dans C-10 §11. `BU-003..006` n'existent que dans C-10.

Impact : deux validateurs, deux tests ou deux relecteurs peuvent appliquer deux règles différentes. La règle de gel des contrats ne protège pas contre une copie divergente dans une spec.

**Correctif recommandé** : C-10 §4 devient la source unique des règles de domaine ; la spec fonctionnelle garde les `FR-*`, les scénarios et un résumé de 5 lignes avec lien. Si `PRD-031/032` sont réellement fonctionnelles, les intégrer à C-10 plutôt que de les laisser orphelines.

### F6. `ViewCommand` n'a pas la même forme dans C-01 et dans la spec technique

- C-01 §2 : `struct ViewCommand { command_id, view_id, expected_revision, body: ViewCommandBody }`, avec `command_id` d'idempotence, `new_object_id`, `new_relationship_id`, `attachment`, etc.
- `technical-specifications.md` §14.4.2 : `pub enum ViewCommand { PlaceDraft, PlaceExisting, … }`, sans `command_id`, `view_id`, `expected_revision`, ni identités de création.
- C-01 §2, lignes 125–130, documente elle-même l'écart au lieu de mettre la spec à jour.

Impact : la spec technique n'est pas implémentable ; elle contredit les invariants d'idempotence et de conflit de révision.

**Correctif recommandé** : remplacer le bloc §14.4.2 par un résumé de 5 lignes + lien vers C-01. Ne pas recopier les types dans la spec technique.

### F7. Le schéma de layout de la spec technique est l'ancien schéma

- `technical-specifications.md` §14.4.1 (lignes 1616–1642) : JSON sans `viewport`, `grid`, `tone`, `layer_id`/`zone_id`/`port`/`style_override` sur les nœuds, `scope` limité à `DOMAIN`, drafts incomplets.
- C-02 §2 (lignes 24–86) : schéma 2 complet, avec migration, défauts et champs additifs.

Impact : un développeur qui suit la spec technique produit un layout que C-02 refuse ou migre différemment. Les tests de migration ne peuvent pas être dérivés de la spec.

**Correctif recommandé** : la spec technique garde §14.1 (schéma 1 historique) et un renvoi de 5 lignes vers C-02 pour le schéma 2.

### F8. Les noms de tests de C-06/C-10 ne sont plus ceux du code

- C-06 §8 et C-10 §12 déclarent `home_opens_product_catalog`.
- Le code a renommé le test en `home_opens_landscape_and_products_catalog` (`crates/ui/src/router.rs`, ligne 814).
- C-06 et C-10 décrivent encore `#/?…` comme lien de filtres, alors que le code et l'UI utilisent `#/products?…`.

Impact : les contrats « noms figés » ne sont plus la référence ; un test peut être supprimé/renommé sans que le contrat le sache.

**Correctif recommandé** : mettre à jour les noms et les URL dans C-06/C-10, ou décider explicitement que le nom du test est un détail d'implémentation et retirer cette promesse des contrats.

## 5. Constats P1 — duplication structurelle

| Sujet dupliqué | Copies | Volume approximatif | Risque | Cible |
|---|---|---|---|---|
| Règles `PRD/BU` | functional §4, C-10 §4/§11/§12, code | 35 règles, 30 textes divergents | **élevé** | C-10 |
| Cinq niveaux de carte | functional §5.2, UI §4, C-10 §6.4 | 3 tableaux de 5 lignes | moyen | C-10 |
| Grammaire urbaine (quartier, bâtiment, bloc, route, port) | functional §5.1, UI §5, C-10 §2 | 2 tableaux + vocabulaire | moyen | C-10 + UI pour le rendu |
| Lentilles | functional §6, UI §10, C-10 §7 | 3 tableaux de 10 lignes | **élevé** | C-10 |
| Routes et liens profonds | C-06, C-10 §9, tech §15.2, UI §13, functional `FR-*` | 3 tableaux + 16 titres d'écran | **élevé** | C-06 |
| Intentions authored | C-03, UI §10.1, tech §14.4.1 | 3 listes de 7 | moyen | C-03 |
| États de croquis | C-04, UI §9, C-01/C-02 | 2 tableaux + types | moyen | C-04 |
| États temporels | C-07, UI §8, tech `BR-001..012` | 2 tableaux + 12 règles | moyen | C-07 + C-02 |
| Codes et anomalies | C-08, C-10 §11, tech §8, functional §Atelier | 3 tableaux + 5 codes | **élevé** | C-08 registre + contrats |
| Schéma de layout | C-02, tech §14.4.1 | 2 JSON + 2 tableaux | **élevé** | C-02 |
| `ViewCommand` | C-01, tech §14.4.2 | 2 blocs Rust | **élevé** | C-01 |
| Tokens visuels | C-07 (valeurs), UI (noms) | 169 tokens dans C-07, valeurs non recopiées dans UI | faible | **bon modèle** |
| Surface `Repository` | C-09, tech §15.3 | listes de méthodes | faible | C-09 |
| Tests nommés | C-06/C-10/C-08, Gherkin, rapports | dizaines de noms | moyen | Contrats + Gherkin |

Deux nuances importantes :

1. **Tout n'est pas à supprimer.** Les specs doivent garder la narration, les scénarios, les écrans, les gestes, les critères d'acceptation et le *pourquoi*. Ce sont les **tableaux normatifs de valeurs exactes** qui doivent être factorisés.
2. **C-07 montre la bonne pratique** : la spec UI utilise les noms de tokens (`--inspector-width`, `--temporal-active-stroke`) sans recopier leurs valeurs hexadécimales ou leurs pixels. C-07 reste la source unique des valeurs. C'est le modèle à généraliser.

## 6. Proposition de réduction

### 6.1 Règle d'or

> **Un fait normatif = un document propriétaire.**  
> Les autres documents peuvent le résumer en trois lignes maximum, avec un lien explicite et la mention « informatif ».

Chaque document doit porter un statut en en-tête :

- **Normatif** : le fait est opposable ; un écart est un défaut.
- **Informatif** : le document raconte, illustre ou résume ; en cas de doute, le contrat gagne.
- **Dérivé** : le document est généré ou recopié ; il doit citer sa source et être testé.

### 6.2 Matrice de propriété cible

| Sujet | Autorité normative | Documents dérivés / informatifs |
|---|---|---|
| Types, commandes, idempotence | **C-01** | tech §14.4.2 (résumé), UI §11 (gestes) |
| Layout schéma 2, migration | **C-02** | tech §14.1/§14.4.1 (historique + lien) |
| Intentions authored | **C-03** | UI §10.1, tech §14.4.1 |
| Croquis / brouillon / validé | **C-04** | UI §9, C-01 |
| Modèles de vue JSON | **C-05** | `assets/view-templates/` |
| Routes, alias, paramètres d'URL | **C-06** | UI §13 (noms d'écran), tech §15.2 (lien), C-10 §9 (supprimé) |
| Tokens et valeurs visuelles | **C-07** | UI (noms uniquement) |
| Registre des codes | **C-08** | tech §8, functional §Atelier, C-10 §11 |
| Surface `Repository` | **C-09** | tech §15.3 |
| Domaine `Product`, `Team`, etc. | **C-10 §2–5** | functional §4 (résumé + `FR-*`) |
| Projection, lentilles, ancres | **C-10 §6–8/§10** | functional §5 (parcours), UI §4–7 (rendu) |
| Décisions et justifications | **Journal de décisions** | contrats (journal de révision), specs (contexte) |

Règle de chaîne : **décision → contrat → spec dérivée**. Aujourd'hui, plusieurs contrats citent les specs comme « sources » alors que les specs renvoient aux contrats ; la chaîne est circulaire. La source racine doit être la décision, pas le document qui la raconte.

### 6.3 Édits concrets, par priorité

#### Lot 0 — Décider et figer la propriété (0,5 jour)

1. Adopter la matrice §6.2 comme règle de revue.
2. Ajouter à chaque document un en-tête `Normatif` / `Informatif` / `Dérivé de C-xx`.
3. Ouvrir une décision `D-044` « source unique documentaire » qui autorise les révisions de contrats nécessaires (C-06 1.8, C-10 1.7, éventuellement C-08 1.1).

#### Lot 1 — Corriger les contradictions P0 (1 jour)

1. **C-06** : régénérer la table et l'enum depuis le code ; ajouter `/sites`, `/products/:id`, `/teams/:id`, `/value-streams/:id`, `/capabilities/:id`, `/applications/:id`, `/infrastructure/:id`, `/business-units/:id`, `/portfolios/:id` ; aligner `ViewLink`.
2. **C-10** : supprimer §9 (routes) et §11 (codes dupliqués) ; remplacer par des renvois. Corriger `MAP-020` : garder l'ancre, supprimer la règle d'accueil obsolète. Mettre à jour §12 (tests et URL).
3. **Spec technique** : remplacer §14.4.1–14.4.4 par un résumé + liens C-01/C-02/C-03/C-04 ; remplacer §15.2 par un lien C-06 ; corriger toutes les phrases « `/` = carte/portefeuille ».
4. **Spec fonctionnelle** : corriger les deux occurrences « J'ouvre `/`, je vois la carte » (§10 et §14).
5. **UI spec** : vérifier qu'aucune phrase ne contredit C-06 ; elle est déjà correcte sur `/`, `#/products`, `#/map`.

#### Lot 2 — Dédupliquer les specs (2 jours)

1. **Spec fonctionnelle §4** : garder les `FR-*`, les scénarios et un résumé des règles de domaine ; supprimer le tableau `PRD/BU` au profit de C-10 §4. Si `PRD-031/032` restent fonctionnelles, les déplacer dans C-10.
2. **Spec fonctionnelle §5** : garder le récit de la carte, les parcours et les critères ; supprimer le tableau des cinq niveaux, la grammaire urbaine et le détail d'agrégation, déjà dans C-10 et l'UI.
3. **UI spec §4–7** : garder la composition visuelle, les gestes, les états et le copy ; remplacer les tableaux de niveaux/grammaire/lentilles par des liens + les deltas propres au rendu.
4. **UI spec §10.1** : garder les libellés et états vides ; renvoyer à C-03 pour la configuration exacte.
5. **UI spec §8–9** : garder les motifs et badges ; renvoyer à C-07/C-04 pour les valeurs et transitions.
6. **C-08** : devenir un registre `code → contrat propriétaire → test` ; déplacer les détails `DSG-*` restants dans C-01/C-04, les `MAP-*`/`PRD-*` dans C-10, les `BR-*` dans C-02/tech.
7. **Spec technique §8** : garder les règles temporelles et métamodèle ; renvoyer à C-08 pour les codes.

#### Lot 3 — Outiller la non-régression (0,5–1 jour)

1. Ajouter `scripts/check-docs.mjs` :
   - extraire toutes les routes et vérifier qu'elles existent dans C-06 ;
   - extraire les IDs `PRD/BU/MAP/DSG` et signaler toute définition multiple avec un texte différent ;
   - vérifier que `/`, `#/products`, `#/map` ne sont décrits que dans C-06 ;
   - vérifier que les extraits Rust de C-01/C-02 ne sont pas recopiés dans la spec technique.
2. Ajouter `npm run check:docs` et l'appeler dans la porte G0/G1.
3. Ajouter un test de lien Markdown (`cargo test` ou script) pour les renvois `docs/contracts/*`.

### 6.4 Gain attendu

| Élément | Aujourd'hui | Après |
|---|---|---|
| Règles `PRD/BU` | 2 définitions, 35 IDs, 30 divergences | 1 définition (C-10), résumé fonctionnel |
| Routes | 3 tableaux + 5 sources de phrases | 1 registre (C-06) + liens |
| Cinq niveaux / lentilles | 3 copies | 1 définition (C-10) + rendu UI |
| `ViewCommand` / layout | 2 définitions, dont 1 obsolète | 1 définition (C-01/C-02) |
| Codes | 4 listes | 1 registre (C-08) + détails par contrat |
| Volume | ≈480 Ko de corpus principal | **−20 à −25 Ko**, et surtout **−7 contradictions** |
| Maintenance | chaque changement à 3–5 endroits | 1 endroit + liens |

Le gain en volume n'est pas spectaculaire (environ 5 %), mais le gain en **fiabilité** l'est : chaque fait exact a un propriétaire, et un écart est détectable mécaniquement.

### 6.5 Critères d'acceptation

- Toutes les routes documentées existent dans C-06 et dans `crates/ui/src/router.rs`.
- `/` = portail, `#/products` = portefeuille, `#/map` = carte, dans **tous** les documents.
- Aucun ID `PRD/BU/MAP/DSG` n'a deux définitions textuelles différentes.
- Chaque sujet de la matrice §6.2 a exactement un propriétaire.
- Les specs ne contiennent plus de bloc Rust/JSON normatif recopié d'un contrat.
- `cargo test --workspace` reste vert ; `npm run check:docs` passe.
- Toute suppression de contenu dans un contrat est une révision mineure documentée (journal de gel), pas une édition silencieuse.

### 6.6 Risques et précautions

- **Contrats gelés** : C-06 et C-10 ne peuvent pas être modifiés comme de simples docs. Les corrections P0 doivent passer par une révision (`C-06 1.8`, `C-10 1.7`) avec journal et tests nommés. C'est légitime : les contrats sont déjà en contradiction avec D-028/D-043.
- **Ne pas supprimer les scénarios** : les tableaux normatifs peuvent disparaître des specs, mais les parcours, les critères d'acceptation et les cas limites doivent rester.
- **C-10 est gros** : 41 Ko, 688 lignes, quatre propriétaires. Après déduplication, envisager un split `C-10` (domaine) / `C-11` (projection de carte) si la revue reste difficile. Ne pas le faire dans le même lot que les corrections P0.
- **Journal de décisions** : ne pas réécrire l'historique ; ajouter D-044 et laisser les anciennes décisions raconter l'évolution.

## 7. Annexes

### A. Volumes

| Fichier | Lignes | Mots | Ko |
|---|---:|---:|---:|
| `docs/contracts/C-01..C-10` + README | 2 605 | 20 796 | ≈150 |
| `functional-specifications.md` | 1 358 | 18 540 | 127,6 |
| `docs/ui-spec.md` | 655 | 7 421 | 52,7 |
| `technical-specifications.md` | 2 048 | 19 178 | 146,7 |
| `docs/technical-specifications-decisions.md` | 2 732 | 27 747 | 182,6 |
| Addenda lot 1/2/3 | 1 490 | 16 013 | 111,5 |

### B. Règles `PRD/BU` : mode de calcul

- Extraction des identifiants entre backticks dans `functional-specifications.md` et C-10.
- 35 IDs uniques dans la spec fonctionnelle, tous présents dans C-10.
- 39 IDs uniques dans C-10 ; 4 supplémentaires (`BU-003..006`).
- Comparaison textuelle ligne à ligne : 5 lignes identiques, 30 différentes.
- Les différences incluent l'encodage, mais aussi des ajouts de fond (anomalies, noms de relations, champs, cardinalités).

### C. Arborescence cible proposée

```text
docs/
  contracts/
    README.md              # index + matrice de propriété + journal de gel
    C-01..C-09             # inchangés ou révisés mineurement
    C-10-...               # domaine + carte, ou scindé plus tard
  specs/
    functional.md          # pourquoi, parcours, FR/NFR, scénarios
    ui-ux.md               # écrans, gestes, copy, états
    technical.md           # architecture, stockage, API, sécurité
  decisions/
    decision-log.md        # source racine des arbitrages
  audits/
    contracts-audit-2026-12-06.md
```

Le déplacement physique n'est pas nécessaire dans l'immédiat ; la matrice et les statuts suffisent. Un renommage `contracts/` → `interfaces/` n'apporterait pas de gain fonctionnel.

## 8. Recommandation finale

Garder `docs/contracts/`. Ce n'est pas un doublon des specs : c'est la couche des **interfaces exactes** et des **tests opposables**. Mais il faut trancher la propriété :

1. **Les contrats possèdent les faits exacts** : types, schémas, routes, tokens, codes, cardinalités, tests nommés.
2. **Les specs possèdent le récit et l'intention** : problème, parcours, écrans, gestes, `FR/NFR`, scénarios, architecture.
3. **Chaque fait exact n'a qu'un propriétaire** ; les autres documents le résument et renvoient vers lui.

Sans cette règle, le prochain changement de route ou de règle métier recréera les mêmes contradictions. Avec elle, le dossier `contracts/` devient ce qu'il aurait dû être : un point d'ancrage, pas une cinquième copie des spécifications.
