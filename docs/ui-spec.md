# Spécification d'interface — Le portail Vue d'ensemble et la Carte

| | |
|---|---|
| **Document** | Grammaire visuelle, navigation, lentilles et pages produit / business unit / équipe / value stream / application / infrastructure |
| **Version** | 3.1 — 6 décembre 2026 (Option B livrée : Explorer multi-objets, vue Produits, espace personnel) |
| **Statut** | **v3.1 — cible portail et implémentation Option B ; remplace la destination Portefeuille par l'Explorer ; conserve D-028/D-043 et le value stream comme entrée métier (D-045)** |
| **Sources** | `functional-specifications.md` § « Cible v0.4 », FR-040..086, NFR-021..036 ; `docs/contracts/C-10-produit-carte-navigation.md` ; `docs/technical-specifications-decisions.md` (D-011 à D-045, avenant Option B de D-043) ; `docs/contracts/*` |
| **Opposable en revue** | Oui. Une violation est un motif de NO-GO (voir §16). |
| **Statut documentaire** | **Normatif** pour la grammaire visuelle, les écrans, les gestes et le copy ; **informatif** pour les niveaux, types, routes, tokens et codes exacts, qui appartiennent aux contrats (voir `docs/documentation-governance.md`). |

> **Mise à jour (5 décembre 2026 — D-028 / D-029 / D-042 / D-043).** `/` ouvre le portail
> **Vue d'ensemble** (section « Lecture de l'entreprise »). L'**Explorer** remplace la
> destination **Portefeuille** (`#/explore`) : c'est un annuaire multi-objets dont la vue
> **Produits** reste le catalogue filtrable (`#/products` en alias). La carte est sur
> `#/map`. La navigation principale se limite à **Vue d'ensemble**, **Explorer**, **Carte**.
> L'**Atelier** est une surface secondaire ; l'**Organisation** (business units, géographies)
> est gérée depuis `#/business-units` et `#/sites`. Le **Périmètre** (business unit, géographie)
> et la **Date de référence** sont deux contrôles distincts. Le drill-down — portail → carte →
> produit → application → infrastructure — reste la lecture de référence. La géographie est une
> entité `Site` rattachée aux business units ; l'état d'architecture As-Is / Transition / To-Be
> est porté par chaque vue authored.
> **D-042 : la business unit reste l'unité d'organisation ; le domaine métier séparé est supprimé.**
> **D-045 : le value stream est l'entrée métier ; le portail s'ouvre sur les value streams, la
> carte sur la lentille `VALUE` à L0/L1, et la capability map se lit par périmètre value stream.**
> **Option B : le produit reste le pivot de lecture, mais il n'est plus une destination ; la vue
> Produits est une vue de l'Explorer, à côté des value streams, capacités, applications,
> interfaces, équipes, business units et infrastructure.**

## 0. Portail Vue d'ensemble (accueil `/`)

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ◧ Archifier  Vue d'ensemble  Explorer  Carte   ⋯   Périmètre  Date      │
├──────────────────────────────────────────────────────────────────────────┤
│ Portail d'architecture / Vue d'ensemble                                 │
│ Référentiel · N capacités · N applications · N BU                       │
│ Périmètre : business unit · géographie      Date : JJ/MM/AAAA            │
│ ┌ Lecture de l'entreprise ───────────────────────────────────────────┐  │
│ │ [Value streams] [Capacités] [Organisation]                          │  │
│ │ tuiles de value streams, capacités ou unités d'organisation         │  │
│ └─────────────────────────────────────────────────────────────────────┘  │
│ Perspectives : Business · Solution · Data · Integration · Technology ·  │
│ Security · Transformation & gouvernance                                  │
└──────────────────────────────────────────────────────────────────────────┘
```

- Le portail lit le même référentiel ; il ne crée ni objet ni relation.
- Trois projections : **Value streams** (projection d'ouverture, D-045), **Capacités**
  (tuiles réelles, sans familles inventées), **Organisation** (business units et équipes).
- Chaque tuile ouvre la fiche de l'objet (capacité, value stream, business unit) : c'est le
  premier pas du drill-down. La carte poursuit ensuite jusqu'à l'infrastructure.
- Chaque business unit a une fiche portail (`#/business-units/:id`) : capacités, value
  streams, organisation, applications, interfaces, information, technologie, processus,
  roadmap, décisions, produits de la business unit.
- Les perspectives et le bloc Transformation & gouvernance ouvrent les espaces existants ;
  ils ne créent pas de silos.
- Le **Périmètre** et la **Date de référence** sont persistés et partagés par la coquille.
  La recherche reste locale au portail.
- Limites : les déploiements par application/nœud ne sont pas encore rattachés à une
  géographie ; anomalies, couverture et exports du Contrôle restent globaux.

Ce document décrit le **portail Vue d'ensemble**, l'**Explorer** (vue Produits et espace
personnel), la **Carte**, l'**Atelier** et les **fiches d'objet et de business unit**. Il fixe
ce que l'architecte **voit**, **comprend** et **fait**. Les contrats de données sont dans
`docs/contracts/` ; les routes sont fixées par C-06 et C-10.

---

## 1. Principes

1. **L'accueil est le portail Vue d'ensemble, la Carte est une surface.** `/` ouvre le portail
   (`#/`) ; l'**Explorer** est sur `#/explore` (vue Produits : `#/products`, conservé comme
   alias) ; `/map` ouvre la carte de l'entreprise en lecture Valeur (`MapQuery::map_default()`).
   Jamais un inventaire, un tableau de bord ou une galerie d'intentions (D-028, D-043,
   Option B).
2. **Le produit est le pivot de lecture et de responsabilité, pas le centre du
   référentiel.** Un produit appartient à une équipe ; une application est utilisée par un
   ou plusieurs produits ; une business unit regroupe le produit dans l'organisation, elle ne le possède pas. Une capacité,
   une application, une interface ou une donnée peuvent se lire sans passer par un produit ;
   la société/groupe reste une dimension à part, pas un attribut du produit. **Le produit est
   une vue de l'Explorer, pas une destination de navigation.**
3. **Le zoom est sémantique et géographique.** Cinq niveaux : entreprise, portefeuille,
   produit, application, infrastructure. Franchir un seuil change la requête, pas
   seulement l'échelle.
4. **Une seule géographie, plusieurs lentilles.** Les lentilles changent la couleur, les
   arêtes et les filtres ; elles ne déplacent jamais un objet.
5. **L'Atelier est la surface d'édition secondaire.** On y compose les vues authored, les
   diagrammes narratifs, les Stories et les Revues ; il n'est ni l'écran d'accueil ni une
   destination de lecture de la navigation principale.
6. **Le dessin est la surface, le référentiel est la vérité.** Une forme non identifiée
   est un croquis visible comme tel ; supprimer une forme ne supprime jamais un objet.
7. **Formalisation progressive.** `Croquis → Brouillon formalisé → Objet valide`, visible
   en permanence, sans ambiguïté sur ce qui est publié.
8. **L'inventaire est secondaire.** Bibliothèque et Contrôle existent, jamais comme
   passage obligé ; aucune table n'est le contenu principal de la carte.
9. **Une destination, une fonction.** La navigation principale ne contient que des
   destinations de lecture : **Vue d'ensemble**, **Explorer**, **Carte**. L'Explorer est un
   **annuaire multi-objets** et un espace personnel, pas un catalogue produit ni un
   inventaire. Le contexte filtre (Périmètre, Date), l'Organisation gère (business units,
   géographies), l'Atelier édite. Un objet du modèle n'est pas une destination de navigation ;
   un même mot ne doit pas désigner à la fois une page, un filtre et un onglet (D-043).

## 2. Grille, espace, densité

- Grille de monde : **8 px**, aimantation active par défaut (`grid.size = 8`).
- Espacement d'interface : multiples de `--step` (4 px), tokens `--space-1..8`.
- Une carte commence par **un cadrage lisible** (zoom 0.85–1.0), pas par un zoom à 100 %
  sur un coin vide.
- Les quartiers occupent des zones stables ; un produit peut déborder de son quartier
  (avertissement visuel, pas une erreur).
- L'inspecteur fait `--inspector-width` (320 px) et **réduit** la zone de carte, il ne
  la recouvre pas. La palette de lentilles fait `--palette-width` (232 px), repliable.
- La barre d'état fait `--statusbar-height` (28 px) et reste visible en permanence.
- Une carte affiche au plus **500 nœuds** à L0/L1, **200** à L2, **150** à L3/L4.
  Au-delà, la projection **agrège par quartier** : un nœud agrégé porte
  `aggregateCount`, un libellé de quartier et une route de drill-down ; les arêtes
  entre quartiers sont agrégées de la même façon (C-10, `MAP-011`).

## 3. Hiérarchie typographique

| Niveau | Rôle | Taille / graisse | Couleur |
|---|---|---|---|
| 1 | Nom de la carte ou de la page (barre d'outils) | `--text-xl` / `--weight-strong` | `--ink` |
| 2 | Nom de quartier / produit / application | `--node-title-size` / `--node-title-weight` | `--ink` |
| 3 | Type d'objet (produit, application, nœud) | `--node-type-size` / `--weight-regular` | `--ink-soft` |
| 4 | Équipe / business unit | `--node-domain-size` / `--weight-regular` | `--muted` |
| 5 | État temporel ou cycle de vie | `--node-status-size` / `--weight-medium` | badge + motif |
| 6 | Annotation de carte (route, légende, compteur) | `--text-sm` italique | `--muted` |

Une information critique n'existe **jamais** uniquement dans une infobulle ni uniquement
par la couleur. Le type, l'état et le propriétaire sont écrits.

## 4. Zoom sémantique — cinq niveaux

Cinq niveaux structurent la lecture : **Entreprise**, **Portefeuille**, **Produit**,
**Application**, **Infrastructure**. Le contenu obligatoire et les clics sont fixés par
**C-10 §6.4** ; l'UI ne fixe que le rendu et les règles d'interaction ci-dessous.

Règles :

- Le passage d'un niveau à l'autre est **continu** (opacité, taille, apparition), jamais un
  « mode » à activer.
- À l'agrégat, un clic sur un agrégat **zoome** sur son contenu ; il ne l'ouvre pas dans une
  fiche. `Entrée` ouvre la fiche complète.
- Le zoom sémantique ne modifie ni les ancres, ni le cadrage persisté d'une vue authored.
- Un niveau ne montre jamais individuellement un objet d'un niveau inférieur : il affiche
  un compteur (`aggregateCount`) et un badge.
- À L1, une **liste des produits du périmètre** est accessible en panneau ou en mode liste,
  avec nom, équipe, cycle de vie et criticité ; elle ne remplace pas la carte.
- Le fil d'Ariane est toujours visible et cliquable.
- Un changement de niveau met à jour la route (`scope`, `level`) : le niveau courant est
  partageable et le bouton retour du navigateur fonctionne.
- Le retour au niveau précédent restaure le cadrage exact.

## 5. Quartiers, bâtiments, blocs, utilités

Le vocabulaire de la carte (quartier, bâtiment, bloc, utilité, route, port, zone, groupe)
et sa correspondance avec les objets du référentiel sont fixés par **C-10 §2**. L'UI fixe
le traitement visuel et les règles de composition ci-dessous.

Règles :

- Une zone de domaine **ne crée jamais** de domaine ni d'équipe dans le référentiel.
- Un bloc applicatif dessiné dans un produit est un **usage**, pas une possession : une
  application partagée apparaît dans plusieurs produits.
- Un quartier qui représente un value stream affiche ses étapes comme une **bande de lecture**
  en haut du quartier ; les produits restent dans une zone unique et sont reliés aux étapes
  par des arêtes de contribution. Un produit n'est jamais dupliqué dans plusieurs bandes.
- Un quartier qui représente un portefeuille affiche ses produits groupés.
- Un produit n'apparaît qu'**une fois** à L0, dans son value stream principal (ou son
  portefeuille de repli) ; ses contributions aux autres value streams sont des liens de
  contexte, jamais des duplications.
- Une zone peut être repliée ; les ports restent ancrés et visibles sur la frontière.
- Les objets externes au périmètre restent visibles, atténués, pour montrer les dépendances
  sortantes.

### 5.1 Bandes de couches dans l'Atelier

La carte n'utilise pas de bandes de couches : elle a des quartiers, des bâtiments et des
routes. Les **bandes de couches** restent la grammaire des vues authored dans l'Atelier.

- Une bande est un rectangle horizontal nommé, teinté (`--layer-*-bg`), avec un filet
  d'accent à gauche.
- Elle se **déplace** (poignée en tête), se **replie** (`--layer-collapsed-h`), se
  **renomme** (`F2` quand la bande est sélectionnée).
- Une bande repliée montre son nom et le nombre de formes qu'elle contient.
- Une bande n'est **pas** un objet du référentiel : elle n'apparaît ni dans la recherche,
  ni dans l'inventaire, ni dans l'export référentiel. Elle apparaît dans l'export SVG.
- L'ordre des bandes suit le profil (Métier → Applicatif → Technologique → Physique →
  Motivation → Mise en œuvre), sauf réorganisation explicite de la vue.
- Les formes s'aimantent aux bords de bande et aux guides de zone.

## 6. Frontières et ports

- La **frontière** est le périmètre d'un produit (L2) ou d'une application (L3)
  (`--boundary-stroke`, pointillé).
- Un **port** est un petit cercle posé sur la frontière (`--port-*`) ; il représente une
  interface exposée, éventuellement une version précise.
- Poser un port propose immédiatement :
  1. rattacher une interface existante (recherche contextuelle, sans quitter la carte) ;
  2. ou créer une interface (nom + niveau + catégorie) et sa première version dans le même
     geste. Sans l'un des deux : `PRD-024` / `DSG-004`.
- Le port affiche le nom de l'interface au survol **et** un `aria-label` complet ; la
  version (`v2`) apparaît au zoom de détail.
- Une **consommation** est une arête qui traverse la frontière
  (`--port-consumer-stroke`, pointillé). Elle ne crée pas de port côté consommateur : le
  lien part du produit/application consommateur et pointe le port.
- Un port sélectionné montre ses consommateurs en surbrillance, sans ouvrir de fiche.
- Une interface `INTERNAL` n'a pas de port sur la frontière du produit ; elle reste
  visible à L3.

## 7. Routes et agrégation

- Une route à L0/L1 est **agrégée** : elle représente plusieurs interfaces. Son épaisseur
  encode la criticité, son motif encode l'état temporel, sa couleur encode la lentille.
- Le clic ouvre un panneau latéral : interfaces, versions, fournisseurs, consommateurs,
  états. Le panneau ne remplace pas la carte.
- « Déplier » isole le couple fournisseur/consommateur ou descend d'un niveau.
- Une route non dépliable est un défaut (`MAP-ERR-005`).
- Une route stratégique saisie manuellement est marquée `strategic` et visuellement
  distincte ; elle ne remplace jamais une route dérivée.
- À L2, les routes relient des applications ; à L3, des composants ; à L4, des nœuds.

## 8. Temps et cycle de vie dans la carte

Le curseur temporel est dans la barre d'outils : un champ date + « Aujourd'hui » +
« Effacer ». Il ne déplace rien, ne réécrit rien. Les valeurs de tokens temporels sont
fixées par **C-07 §6** ; l'UI ne fixe que leur lecture.

| État | Motif | Texte | Couleur d'appui |
|---|---|---|---|
| `ACTIVE` | trait plein | « Active » | `--temporal-active-stroke` |
| `SCHEDULED` | pointillé `6 4` | « Planifiée » | `--temporal-scheduled-stroke` |
| `EXPIRED` | fantôme + barre | « Expirée » | `--temporal-expired-stroke` |
| Chevauchement | hachures 45° | « v1 et v2 actives du … au … » | `--temporal-overlap-fill` |

Règles :

- Aucun état n'est encodé par la couleur seule (NFR-028).
- La légende temporelle est toujours accessible depuis la barre d'état, jamais une aide
  cachée.
- Changer T ne modifie ni la géométrie, ni les données, ni la révision tant que
  l'autosave n'a pas enregistré le seul champ `temporal_cursor`.
- Le curseur s'applique aux produits (cycle de vie), aux applications, aux interfaces
  (versions) et aux initiatives.
- Les états de cycle de vie (`IDEA`, `DISCOVERY`, `BUILD`, `RUN`, `SUNSET`, `RETIRED`) sont
  distincts des états temporels d'interface et sont toujours écrits.

## 9. Croquis, brouillon, validé

| État | Forme | Badge | Ce que l'utilisateur peut faire |
|---|---|---|---|
| `SKETCH` | contour pointillé, libellé italique | « Croquis » | renommer, déplacer, formaliser, supprimer la représentation |
| `FORMALIZED` | forme pleine | « Brouillon » | compléter les propriétés, publier impossible |
| `VALID` | forme pleine, aucun signal | « Validé » | publier, exporter, raconter |
| Publié | badge « Publié » dans la barre d'état | — | partager, retirer |

Un croquis ne se distingue pas par une teinte « brouillon » : il se distingue par son
**trait**, son **badge** et son **absence d'identité** (pas de type, pas de propriétaire).
Les états, transitions et conditions de publication sont fixés par **C-04 §1–5**.

## 10. Les lentilles

Une lentille est une projection du même graphe. Elle répond à une question et encode une
dimension. Les lentilles se **superposent**.

Le catalogue des lentilles, leurs questions, leur encodage et leurs niveaux disponibles
sont fixés par **C-10 §7**. L'UI fixe la superposition, la légende et les règles de
lisibilité ci-dessous.

Règles :

- Au moins une lentille est active ; la lentille par défaut est **Valeur** à L0/L1 et
  **Interface** à L2/L3 (D-045).
- Une lentille ne modifie jamais la position, la taille ou la hiérarchie.
- Une lentille indisponible au niveau courant est grisée avec sa raison, pas silencieusement
  retirée.
- La légende nomme la lentille, l'encodage et les états.
- **Superposition** : la lentille principale donne la couleur ; chaque lentille
  secondaire ajoute une marque lisible sur le nœud, un style d'arête et sa propre
  légende. La sélection se fait par cases à cocher dans « Calques » ; au moins une
  lentille reste active. Une lentille indisponible au niveau courant est grisée avec
  sa raison.
- Les sept intentions de l'Atelier deviennent des **lentilles ou des actions** :
  Contexte → Valeur ; Applicatif → Applicatif ; Processus → BPMN d'une étape ; Déploiement
  → Technologie ; Capacité → Capacité ; Migration → Temps ; Revue d'interface → Interface.
  Elles ne sont plus un préalable à la création d'une vue.

### 10.1 Les sept intentions de l'Atelier (conservées pour les vues authored)

Le catalogue C-03 reste valable pour les vues authored. Chaque intention a un aperçu
spatial, une palette filtrée, un état vide et un modèle JSON. La configuration exacte
(palette, bandes, modèle, frontières, temporalité) est fixée par **C-03 §2–9** ; le tableau
ci-dessous ne porte que le copy et l'aperçu UI.

| Intention | Ce que la vue doit montrer d'emblée | État vide (phrase d'invitation) |
|---|---|---|
| **Contexte** | pour qui, pourquoi, avec quoi ; bande Motivation dominante | « Posez d'abord les acteurs et les objectifs, puis les composants qui les servent. » |
| **Applicatif** | composants, services, une frontière de produit | « Déposez les composants du produit, nommez-les, reliez-les. » |
| **Processus** | couloirs, événement de début, tâches | « Commencez par l'événement de début, puis les tâches dans l'ordre. » |
| **Déploiement** | nœuds d'exécution, artefacts, environnements | « Placez les nœuds d'exécution, puis glissez les composants déployés. » |
| **Capacité** | services rendus, objectifs, lots | « Cartographiez ce que l'entreprise sait faire comme des services rendus. » |
| **Migration** | existant, cible, lots, curseur temporel ouvert | « Posez l'existant, puis l'état cible ; le curseur montre la bascule. » |
| **Revue d'interface** | frontière, ports, versions, consommateurs | « Dessinez la frontière, posez un port par interface exposée. » |

Aucune intention ne diffère d'une autre **uniquement par son titre** : bandes, palette,
zones et exemple changent.

## 11. Gestes

### 11.1 Carte

| Geste | Souris | Clavier | Résultat | Refus attendu |
|---|---|---|---|---|
| Ouvrir un quartier / produit | clic | `Entrée` | zoome au niveau suivant | `MAP-ERR-002` si niveau incompatible |
| Revenir | bouton fil d'Ariane | `Alt+←` | restaure le cadrage précédent | — |
| Déplier une route | clic | `Entrée` sur la route | panneau d'interfaces | `MAP-ERR-005` si non dépliable |
| Changer de lentille | palette de lentilles | `L` puis flèches | ré-encodage sans déplacement | `MAP-ERR-004` si indisponible |
| Déplacer un objet | glisser (mode édition) | `Maj`+flèches | crée une ancre `pinned` | `MAP-024` si collision |
| Grouper une zone | lasso puis nom | — | crée un groupe visuel authored, sans déplacer les objets | — |
| Créer un produit | bouton « Nouveau produit » | `P` | panneau latéral non modal | `PRD-001` si équipe absente |
| Créer une interface | port sur frontière | `I` | panneau interface + version | `PRD-024` / `PRD-025` |
| Rechercher | barre de recherche | `Ctrl/Cmd+K` | saute à l'objet et zoome | — |
| Curseur temporel | champ date | focus barre, flèches | ré-encodage d'état | `MAP-ERR-006` si date illisible |
| Ouvrir la fiche | double-clic | `Entrée` | page produit/application/interface | — |

### 11.2 Atelier

Les gestes de l'Atelier sont conservés (sélection, dépôt, relation, zone, cadrage,
publication, partage, annuler/rétablir). Trois gestes maximum pour créer un élément typé :
**déposer → nommer → choisir le type** (NFR-022). Le choix du type peut être différé : le
croquis reste, la publication attend.

## 12. Inspecteur et panneaux

Panneau latéral droit, non bloquant, sections dans cet ordre :

1. **Identité** — nom (éditable), type, propriétaire (équipe), cycle de vie, statut de
   formalisation.
2. **Propriétés** — générées depuis le profil ; champ requis marqué ; propriété inconnue
   refusée (`MM-PROP-001`).
3. **Appartenance** — value streams, capacités, business unit.
4. **Applications / interfaces** — usages, exposition, consommation, versions.
5. **Documentation** — Markdown, aperçu filtré.
6. **Liens** — entrants/sortants, `arch://` résolus.
7. **Historique** — révisions, diff à la demande.
8. **Impact** — pour un produit ou une application, calcule les objets impactés à la date
   de référence : version expirée ou pas encore disponible, puis dépendances aval, avec
   interface, version, produit et équipe. Chaque impact affiche son **chemin complet**
   (source → objets intermédiaires → impact), sa profondeur et renvoie vers sa fiche.

Il ne masque jamais la carte (il réduit la zone), ne prend jamais le focus de force, et
`Échap` le referme en rendant le focus à la carte. Un formulaire modal n'existe ni dans la
carte ni dans l'Atelier.

## 13. Écrans

### 13.1 `#/explore` — Explorer

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ◧ Archifier  Vue d'ensemble  Explorer  Carte   ⋯  Périmètre  Date        │
├──────────────────────────────────────────────────────────────────────────┤
│ Explorer                                  [Carte de l'entreprise] [+ Créer]│
│ 128 objets · 12 favoris · 4 responsabilités                              │
│ ┌ Rechercher un objet… ────────────────────────┐  Tri ▾                  │
│ Mon espace : [Favoris] [Mes responsabilités] [Récents] [Vues sauvegardées]│
│ [Tous] [Produits] [Value streams] [Capacités] [Applications] [Interfaces] │
│ [Équipes] [Business units] [Infrastructure]                              │
│ ┌ Facettes du type courant ────────────────────────────────────────────┐  │
│ │ Équipe ▾ · Business unit ▾ · Cycle de vie ▾ · Criticité ▾ · …        │  │
│ └──────────────────────────────────────────────────────────────────────┘  │
│ ┌ Résultats ───────────────────────────────────────────────────────────┐  │
│ │ Produits 24 · Value streams 6 · Capacités 42 · Applications 31 …     │  │
│ │ ┌ Parcours Souscription ─┐ ┌ Hub Paiements ─┐ ┌ Checkout ─┐         │  │
│ │ └ Voir · Carte · ☆ ──────┘ └ Voir · Carte · ☆┘ └ Voir · ☆─┘         │  │
│ └──────────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────────────┘
```

- L'**Explorer** est l'annuaire de lecture du référentiel. Il remplace la destination
  **Portefeuille** : le catalogue produit devient sa **vue Produits**, pas la page entière.
- L'onglet de type est le premier contrôle : **Tous**, Produits, Value streams, Capacités,
  Applications, Interfaces, Équipes, Business units, Infrastructure. Chaque onglet porte son
  compteur. `Tous` regroupe les résultats par type, avec un aperçu et « Voir tout » ; il ne
  déverse pas une table unique de 5 000 lignes.
- À l'ouverture, l'Explorer reprend le **dernier type consulté** par l'utilisateur, sinon
  `Tous`. Il ne s'ouvre pas d'office sur Produits : le produit reste un pivot de lecture,
  pas la destination.
- La **recherche** filtre le type courant sur le nom et le sous-titre. La recherche globale
  (`#/search`, `Ctrl+K`) reste l'entrée transversale vers les vues authored, Stories et
  Revues ; l'Explorer ne la remplace pas.
- Les **facettes** sont propres au type (C-10 §6.5) ; elles se combinent en **OU dans une
  facette, ET entre facettes**. Les filtres actifs sont affichés en chips retirables et
  sérialisés dans l'URL (`#/explore?type=…&q=…&facet=…&sort=…`).
- Chaque résultat est une **carte d'objet** : nom, sous-titre, badges utiles (type, cycle de
  vie, criticité, équipe propriétaire, signaux), action « Ouvrir », « Voir sur la carte »
  lorsqu'une carte existe, et **étoile de favori**. Aucune donnée n'est inventée pour
  remplir une carte.
- L'en-tête garde une entrée **permanente** : menu « ＋ Créer » (produit, business unit,
  équipe, value stream, capacité, application, nœud, interface) et lien vers la carte.
- **État vide de référence** : « Aucun objet ne correspond à ces filtres. » + réinitialiser ;
  référentiel vide : créer un produit, charger l'exemple, ouvrir la carte.
- L'Explorer **n'est pas un inventaire de contrôle** : pas de table d'audit, pas d'export,
  pas d'édition en masse. La Bibliothèque et le Contrôle restent les espaces assumés pour
  ces usages.

#### 13.1.1 `#/products` — vue Produits (alias de `#/explore?type=product`)

- La vue Produits conserve le **catalogue filtrable** : recherche, équipe, business unit,
  géographie, type, cycle de vie, criticité, value stream, capacité, application, niveau
  d'interface, exposition, complétude, tri.
- Elle **groupe par business unit** dès qu'il en existe ; les produits sans business unit
  forment « Sans business unit ». Sans aucune business unit, la grille reste plate et
  propose d'en créer une.
- Chaque carte produit montre : nom, type, cycle de vie, criticité, équipe accountable,
  **business unit**, value stream, nombre de capacités/applications/interfaces, signaux et
  manques. Actions : ouvrir la fiche, voir sur la carte, épingler.
- Chaque groupe propose **« ＋ Produit »** (business unit présélectionnée) et **« Gérer »**
  (ouvre la page de la business unit). Le groupe « Sans business unit » n'affiche que
  « ＋ Produit ».
- État vide : « Aucun produit ne correspond à ces filtres. » + réinitialiser ; référentiel
  vide : « Aucun produit dans le référentiel » + créer un produit, charger l'exemple, ouvrir
  la carte.
- Le premier lancement propose d'abord un **premier produit**, puis l'**équipe
  responsable** (§13.13). Aucun formulaire de business unit, aucune galerie d'intentions.
- `#/products?…` reste un **alias** de la vue Produits : les liens profonds existants
  conservent leurs filtres.

#### 13.1.2 Mon espace — favoris, responsabilités, récents, vues sauvegardées

Accessible depuis l'avatar de la coquille et depuis la barre de l'Explorer.

- **Favoris** : étoile sur les cartes et les fiches d'objet. Liste ordonnée par
  ajout, retirable d'un geste. Tous les types d'objets navigables sont éligibles. État vide :
  « Épinglez un objet pour le retrouver ici. »
- **Mes responsabilités** : vue **dérivée**, jamais saisie. Elle liste les produits dont
  l'utilisateur est membre de l'équipe accountable ou d'une équipe contributrice, les value
  streams dont son équipe est propriétaire, les applications que son équipe opère,
  l'infrastructure dont son équipe est fournisseuse et les équipes dont il est membre. Elle
  exige l'appartenance utilisateur↔équipe (`Team.memberUserIds`) ; sans appartenance, l'état
  vide propose « Rattacher cet utilisateur à une équipe ».
- **Récents** : consultation automatique, plafonnée (20 objets), ordonnée du plus récent au
  plus ancien, sans écriture dans le référentiel.
- **Vues sauvegardées** : requête nommée (type, recherche, facettes, tri), créée depuis les
  filtres courants, renommable et supprimable. Une vue sauvegardée est **personnelle** ;
  copier son lien partage la requête, pas l'identité.
- **Bascule d'utilisateur** : favoris, responsabilités, récents et vues sauvegardées changent
  avec l'utilisateur courant ; ils ne fuient pas d'un profil à l'autre.
- **Persistance** : ces quatre listes sont des préférences locales par utilisateur, hors
  `Dataset` et hors export `.archifier.json`. Une réinitialisation du stockage les efface,
  sans toucher au référentiel.
- **Accessibilité** : les onglets de type et les sections personnelles sont des onglets ou
  des listes navigables au clavier ; les compteurs sont annoncés ; l'étoile expose
  `aria-pressed` et un libellé explicite.

#### 13.1.3 `#/business-units` — Organisation : gestion des business units

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ Organisation                     [Géographies] [Explorer] [Carte]       │
│ 4 business units · 9 produits rattachés · 3 sans business unit          │
├──────────────────────────────────────────────┬───────────────────────────┤
│ Groupe                                      │ Nouvelle business unit    │
│ › R&D            3 produits  · Ouvrir …     │ Nom · Parente · Desc.     │
│   › Matériaux    2 produits  · Ouvrir …     │ [Créer la business unit]  │
│ Industrie        4 produits  · Ouvrir …     ├───────────────────────────┤
│                                              │ Produits à rattacher      │
│                                              │ Produit X  [BU ▾] [Ratt.]│
└──────────────────────────────────────────────┴───────────────────────────┘
```

- Espace **Organisation** de la navigation secondaire, pas un second catalogue : les produits
  restent accessibles par leur fiche et l'Explorer. Il regroupe la gestion des business
  units et un accès aux **Géographies** (`#/sites`).
- Création : nom (unique, insensible à la casse), description, parente facultative.
  L'erreur de doublon est affichée **avant** la soumission.
- Chaque business unit expose : renommage, description, déplacement dans la hiérarchie,
  **fusion** dans une autre business unit, **suppression**. Les cibles de fusion et de
  déplacement excluent l'unité et ses descendantes.
- Suppression : les produits sont **détachés** (jamais supprimés) et les sous-unités
  remontent à la parente ou à la racine.
- Fusion : produits et sous-unités sont déplacés vers la cible, puis la source est
  supprimée. Le message indique les compteurs déplacés.
- Le panneau latéral liste les **produits sans business unit** avec un rattachement
  direct, et la création d'une business unit reste accessible en permanence.
- `?focus=<id>` ouvre la business unit concernée (édition dépliée), utilisé par « Gérer » depuis
  un groupe de la vue Produits. `#/business-units/:id` ouvre la fiche de la business unit.

#### 13.1.4 `#/sites` — Géographies

- **Liste** : nom, type (`Région`, `Pays`, `Ville`, `Site`, `Datacenter`, `Cloud`) et
  suppression. Renommage et changement de type en place.
- **Création** : nom, type, description.
- **Rattachement** : chaque business unit reçoit une géographie unique ou « Aucune ».
- Les produits héritent de la géographie de leur business unit ; aucune chaîne libre
  géographique n'est portée par un produit.
- Le contexte global expose les mêmes géographies et filtre les surfaces de lecture.

### 13.2 `/map` — Carte de l'entreprise (L0)

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ◧ Archifier  Vue d'ensemble  Explorer  Carte   ⋯  Périmètre  Date       │
├───────────────┬──────────────────────────────────────────────────────────┤
│ LENTILLES     │  ENTREPRISE › Commande client › Paiement › …             │
│ ● Produit     │  ┌ quartier Commande client ───────────────────────────┐ │
│ ▸ Organisation│  │  ▣ Checkout     ▣ Paiement      ▣ Facturation       │ │
│ ▸ Interface   │  │      ╲            │              ╱                  │ │
│ ▸ Capacité    │  │       ╲──── Payment API v2 ────╱                    │ │
│ ▸ Temps       │  └─────────────────────────────────────────────────────┘ │
│               │  ┌ quartier Parcours client ──────────────────────────┐ │
│               │  │  ▣ Site      ▣ Mobile      ▣ Boutique             │ │
│               │  └─────────────────────────────────────────────────────┘ │
├───────────────┴──────────────────────────────────────────────────────────┤
│ 42 produits · 7 quartiers · 128 interfaces · 3 anomalies        − 100 % │
└──────────────────────────────────────────────────────────────────────────┘
```

- `/map` applique `MapQuery::map_default()` : scope et niveau Entreprise, lentille primaire
  **Valeur** (D-045 ; le produit reste le nœud et l'unité de responsabilité, D-024). Un lien
  profond explicite (`scope`, `level`, `lens`, `date`) reste prioritaire.
- Les quartiers sont des value streams ; le quartier portefeuille et le quartier d'unité
  d'organisation sont des cibles de projection (la première tranche projette value streams,
  plateformes partagées et « Non rattaché »). Les bâtiments sont des produits ; les
  utilités sont des plateformes. À L0, les seuls nœuds sont des produits : les quartiers
  sont le contexte de lecture.
- Les routes sont agrégées et dépliables.
- Paramètres : `scope`, `level`, `lens`, `date`, `focus`, `filter`, `mode`, `caption`
  (C-06 §4.1). Un scope inconnu retombe sur l'entreprise avec `MAP-ERR-001`, sans perdre le lien.
  Un niveau incompatible est corrigé vers le niveau le plus proche avec `MAP-ERR-002`.
- Les **filtres de carte** (type de produit, cycle de vie, criticité, équipe accountable,
  niveau/type/exposition d'interface, objets externes, interfaces expirées) sont exposés dans
  « Calques » ; ils sont sérialisés dans le lien profond par `filter=…`. Les filtres de
  contexte (business unit) restent appliqués en amont et ne sont pas effaçables depuis ce
  panneau.
- Quand une lentille secondaire **Risque** ou **Interface** est active, un filtre rapide
  associé apparaît : « Risque : critique et élevé » ou « Inclure les interfaces expirées ».
- Les **signaux** de la carte ne s'ouvrent pas dans un panneau de contrôle : « Calques »
  affiche un compteur et un lien vers `/control`. La carte reste une surface de lecture ;
  la liste canonique des anomalies, liens et validations vit dans le Contrôle.
- La section **Groupes** liste les groupes authored : renommage en place, suppression et
  bouton de retour à la taille automatique. Le cadre se redimensionne par sa poignée
  bas-droit ; sa taille est persistée et respectée par la projection.
- Chaque **quartier** et chaque **cadre de groupe** porte une icône qui choisit qui porte
  les liaisons : par défaut le conteneur les porte et masque les liaisons internes ;
  activée, l'icône rend les liaisons aux objets enfants, qui les dessinent vers leurs
  éléments liés. Le quartier est le conteneur extérieur : tant qu'il est replié, il porte
  les liaisons à la place des groupes qu'il contient.
- Au-delà du seuil du niveau (500 à L0/L1, 200 à L2, 150 à L3/L4), la projection agrège
  par quartier en nœuds `aggregateCount`, agrège les arêtes entre quartiers et expose un
  drill-down. L'UI affiche le bandeau de contexte et un inspecteur dédié, non éditable.
- Le mode **Grouper** trace un lasso et encadre les objets sélectionnés dans un groupe
  authored nommé. Le groupe est persisté, se dessine par une boîte englobante et ne déplace
  aucun nœud.
- Le mode `edit` exige la capacité d'édition ; le mode `read` est le défaut des liens
  partagés.

### 13.3 `/products/:id` — Page produit (L2)

- **Bandeau** : nom, type, cycle de vie, criticité, équipe accountable, **business unit**,
  value streams, qualité signalée.
- **Carte** : frontière du produit, ports d'interfaces exposées, applications à
  l'intérieur, produits/applications externes atténués, socle technique en bas.
- **Panneau** : valeur, utilisateurs, objectifs, capacités, applications, interfaces,
  données, risques, roadmap, décisions.
- **Sections** : Vue d'ensemble · Valeur & clients · Capacités · Applications · Interfaces ·
  Données · Équipe & organisation · Cycle de vie & roadmap · Risques & conformité ·
  Vues, Stories, décisions.
- **Actions** : ajouter une application, exposer une interface, rattacher une capacité,
  rattacher une business unit, changer le cycle de vie, ouvrir une vue authored, lancer une
  analyse d'impact.
- **Qualité** : un résumé local (signaux à arbitrer, points de complétude) et un lien
  « Ouvrir dans le Contrôle » filtré sur le produit. La liste d'anomalies n'est pas rendue
  dans la fiche.
- **État vide** : « Ce produit n'a pas encore d'application. Ajoutez la première, ou
  rattachez-en une existante. »

### 13.4 `/teams/:id` — Page équipe

- **Bandeau** : nom, topologie, mission, unité d'organisation (cible, non implémentée).
- **Carte** : produits possédés, applications opérées, interfaces fournies/consommées,
  dépendances vers d'autres équipes.
- **Sections** : Produits · Applications · Interfaces · Dépendances · Modes d'interaction ·
  Membres · Charge & criticité.
- **Membres** : liste des utilisateurs membres de l'équipe, avec
  rattachement et retrait. Cette appartenance (`Team.memberUserIds`) alimente la vue
  « Mes responsabilités » de l'Explorer ; elle ne crée aucune propriété individuelle sur les
  objets. Un utilisateur peut appartenir à plusieurs équipes.
- **Signal** : une équipe qui possède trop de produits critiques ou d'applications
  partagées est un signal de charge cognitive, pas une faute.

### 13.5 `/value-streams/:id` — Page value stream

- **Bandeau** : nom, client, proposition de valeur, équipe propriétaire.
- **Lecture** : la proposition de valeur est au-dessus du schéma ; les produits
  contributeurs, les capacités habilitantes et les étapes ordonnées sont en dessous.
- **Carte L1** : étapes de gauche à droite, produits contributeurs, capacités habilitantes,
  interfaces critiques, applications de support.
- **Sections** : Étapes · Produits · Capacités · Couverture capacitaire · Interfaces
  critiques · Processus BPMN · Indicateurs · Initiatives.
- **Couverture capacitaire** : la fiche affiche un **résumé** (`capacités · couvertes ·
  écarts · partagées`) et un lien « Analyser la couverture ». La heatmap complète, le
  périmètre value stream et les capacités non réalisées restent visibles dans
  `#/analysis?vs=<id>`, pas dans la fiche. La fiche ne devient jamais un tableau de bord.
- **Action** : ouvrir le processus BPMN d'une étape (`REALIZES` / `DESCRIBES`).

### 13.6 `/capabilities/:id` — Page capacité

- **Bandeau** : repère de type « Capacité », nom, niveau, maturité, criticité ; le fil
  d'Ariane remonte les capacités parentes.
- **Identité** : type, niveau, criticité, maturité et capacité parente dans le panneau
  latéral, pour que la nature de l'objet reste lisible sans le bandeau.
- **Carte** : hiérarchie, chaleur de couverture, produits réalisateurs, applications de
  support, étapes de value stream habilitées.
- **Capability map** : la fiche affiche un **résumé** (couvertes, écarts, partagées) et un
  lien « Analyser la capability map ». La heatmap complète — profondeur, maturité,
  compteurs produit/application/étape, couverture, signaux « Écart » / « Partagée » — est
  rendue dans `#/analysis?capability=<id>`. La fiche ne porte pas le tableau de bord.
- **Périmètre de lecture** : le sélecteur « Value stream de lecture » vit dans
  `/analysis`. Il recalcule les compteurs et les écarts sans retirer de capacité de la
  hiérarchie. Le périmètre business unit global reste appliqué en plus.
- **Deux lectures** : la carte des produits réalisateurs reste dans la fiche ; la
  **capability map** hiérarchique complète est une lecture d'analyse, dans `/analysis`.
- **Sections** : Décomposition · Couverture · Produits · Applications · Value streams ·
  Écarts et duplications · Roadmap.
- **Usage** : identifier les capacités sans produit, les duplications d'applications et les
  investissements à arbitrer.

### 13.7 `/applications/:id` — Page application (L3)

- **Bandeau** : nom, type, cycle de vie, criticité, équipe opératrice, produits servis,
  partagée ou non.
- **Carte** : composants, services, interfaces, données, déploiement, consommateurs.
- **Sections** : Vue d'ensemble · Composants · Interfaces · Données · Déploiement ·
  Produits servis · Consommateurs · Risques & dette · Historique.
- **Qualité** : un résumé local et un lien vers `/control?object=<id>` ; pas de liste
  d'anomalies dans la fiche.
- **Notations** : ArchiMate par défaut ; UML Component/Class/Sequence pour le détail.
- **État vide** : « Cette application n'a pas encore de composant. Ajoutez le premier, ou
  déclarez-la comme application feuille (COTS/SaaS). »

### 13.8 `/infrastructure/:id` — Page infrastructure (L4)

- **Bandeau** : nom, type, environnement, équipe, cycle de vie, criticité, **géographie**.
- **Carte** : nœuds, réseaux, environnements, applications déployées, interfaces techniques.
- **Sections** : Nœuds · Applications déployées · Interfaces techniques · **Géographie du
  déploiement** · Résilience · Obsolescence · Coûts · Incidents.
- **Usage** : répondre à « qu'est-ce qui tourne où ? », « qui dépend de ce nœud ? »,
  « qu'est-ce qui est obsolète ? ».

### 13.9 `/interfaces/:id` — Page interface

- Onglets : Identité · Versions · Calendrier · Contrat · Consommateurs · Dépendances ·
  Documentation · Historique.
- Fournisseur et consommateurs sont des **objets** (produit, application, composant, nœud),
  pas seulement des domaines.
- Le calendrier est une frise horizontale avec `now` en repère, une bande par version,
  coloration `SCHEDULED`/`ACTIVE`/`EXPIRED`, périodes de chevauchement hachurées.
- L'onglet Contrat affiche « Aucun contrat OpenAPI » pour une interface non HTTP, sans
  proposer d'export factice.

### 13.10 `/atelier` et `/design/:id` — Atelier

**`/atelier` — Nouvelle vue**

- Dernière vue éditée, sinon sept intentions avec vignette et aperçu.
- Une **barre de création collante** en bas reste visible : titre vivant de la vue,
  **combobox recherchable** **« Rattacher à (facultatif) »** — produit, capacité ou value
  stream, groupée par type — et bouton « Créer cette vue ». « Aucun — vue libre » est le
  défaut.
- Le guide de première vue ne s'affiche qu'au **premier lancement** (mémorisé) et peut être
  rouvert depuis le pied de page.
- Aucun champ de périmètre, aucun formulaire préalable. L'espace interne `vues-libres` est
  créé à la demande et n'est pas présenté comme un domaine.
- Une équipe n'est pas proposée comme sujet : c'est un propriétaire, pas ce que la vue
  documente.

**`/design/:id` — Conception**

- Palette à gauche (repliable), canevas au centre, inspecteur à droite (repliable).
- Barre d'outils : titre de vue éditable, intention (badge, cliquable pour changer avec
  avertissement), sélecteur de **sujet** (produit, capacité, value stream, vue libre),
  sélecteur d'**état d'architecture** (`As-Is`, `Transition`, `To-Be`) porté par la vue,
  outils, curseur temporel, bascule lecture, menu de vue.
- Barre d'état : `Enregistré · révision N`, nombre de croquis, alerte de conflit, légende
  temporelle, zoom.
- Aucun bouton « Enregistrer » principal ; `Ctrl/Cmd+S` est un secours discret.
- L'Atelier est atteint depuis l'Explorer, la carte, la Bibliothèque ou un lien
  authored ; il n'est plus le point d'entrée.

**Fiches produit, capacité et value stream**

- Le schéma **« Système · contexte visuel »** occupe toute la largeur de la fiche ; les
  panneaux de lecture sont répartis en bandes au-dessus et en dessous.
- Un bouton **« + »** dans le schéma ouvre la liste des objets liables (équipe, application,
  capacité, interface, produit, étape… selon le type de fiche). Choisir un type ouvre une
  **boîte modale** qui porte le formulaire de propriétés ; une création réussie referme la
  boîte et met à jour le schéma. La carte « Créer et lier » sous le schéma disparaît.
- Les types d'objets de la fiche sont exposés en **puces directement cliquables**, sans
  menu « Filtres » intermédiaire : un clic masque ou réaffiche le type. Le même filtre
  s'applique au schéma **et** aux listes de la fiche ; il n'est jamais limité au schéma.
  Une carte dont tous les objets sont filtrés disparaît avec son conteneur.
- La boîte centrale du schéma porte une icône qui choisit qui porte les liaisons : par
  défaut le conteneur les porte vers les objets liés et l'intérieur reste propre ; activée,
  l'icône rend les liaisons aux objets englobés (étapes, composants…).
- Une carte **« Vues authored »** liste les vues dont le sujet est l'objet, avec leur
  intention.
- L'action **« Créer une vue »** ouvre `/design/new?subject=<id>` et présélectionne le
  sujet dans la barre de création.
- L'état vide ne crée pas d'anomalie : une fiche sans vue est normale.

### 13.11 `/view/diagrams/:id` — Atelier (lecture)

- Même rendu, chrome réduit : pas de palette, pas de poignées, pas d'outils de création.
- Le cadrage du lien est appliqué à l'ouverture.
- Clic sur une forme : aperçu latéral + « Ouvrir la fiche ». `Entrée` ouvre la fiche.
- Navigation par dépendances sans quitter la vue (surbrillance des chemins).
- Bascule « Modifier » ramène en conception **avec le même cadrage**.

### 13.12 `/library` et `/control` — Espaces secondaires

- **Bibliothèque** : recherche transversale (produits, équipes, value streams, capacités,
  applications, interfaces, vues, Stories, Revues), filtres par type, équipe, cycle de vie,
  lentille, état temporel, **état d'architecture** (`As-Is`, `Transition`, `To-Be`).
- Les produits et applications sont présentés comme des **couvertures** (nom, équipe,
  cycle de vie, vignette de carte), pas comme des lignes de table.
- **Contrôle** : onglets Anomalies · Liens · Décisions · Inventaire · Conformité
  métamodèle · Exports.
  L'inventaire est assumé ici : c'est le seul endroit où un tableau est le contenu principal.
  `?object=<id>`, `?bu=<id>`, `?vs=<id>`, `?team=<id>` et `?overdue=1` filtrent le
  contrôle sur un objet, une business unit, un value stream, une équipe propriétaire ou
  les dérogations à revoir ; le périmètre global s'applique par défaut.
- Chaque anomalie pointe vers la carte, l'objet ou la forme concernée.
- L'onglet **Anomalies** filtre la liste par **équipe propriétaire** de l'objet et
  exporte la liste courante en **CSV**, **TSV** ou **Markdown** (fichiers datés) : code,
  message, bloqueur, complétude, objet, décision, échéance et historique.
  Un **rapport qualité consolidé** Markdown, CSV ou TSV ajoute la synthèse des décisions, la
  répartition par business unit/équipe et leur journal au même export ; le Markdown inclut
  l'historique détaillé des changements de décision.
- Chaque anomalie porte une **décision de traitement** : `Ouverte`, `Acquittée` ou
  `Dérogée`. Le bandeau résume les trois compteurs et deux filtres permettent de masquer
  les acquittées ou les dérogées. Un détail replié permet d’éditer le propriétaire, la
  note et l'**échéance de revue** d’une dérogation (proposée selon l’intervalle configuré,
  90 jours par défaut, avec planification rapide +30/+90/+180 jours), puis d’enregistrer,
  et affiche l’historique des changements avec leur acteur. Une dérogation dont l’échéance
  est passée porte le badge « Dérogation à revoir » et un bouton « Reporter selon la
  politique ».
  L’onglet Décisions propose une **relance groupée** de toutes les dérogations échues, avec
  une synthèse des statuts en tête de journal. La décision est persistée dans le snapshot avec propriétaire
  et date ; elle ne supprime jamais l'anomalie. Le filtre « Seulement les dérogations à
  revoir » isole les échéances dépassées, et le bandeau du Contrôle en affiche le nombre.
- **Gouvernance des décisions** : rôles `Lecteur` (consultation), `Contributeur`
  (acquittement, réouverture), `Approbateur` (dérogation, report) et `Administrateur`
  (politique et rôles). Une dérogation exige une **échéance valide** et un **propriétaire
  distinct du valideur** : l'auto-validation est refusée avec un message explicite.
  Chaque changement est signé et inscrit dans le **journal d'audit du dépôt**, consultable
  en bas du journal des décisions, filtrable par opération, acteur et plage de dates, et
  exportable en CSV daté. Les rôles se gèrent dans les Réglages système.
- **Politique qualité locale** : une surcharge d'intervalle de revue et de rappel peut être
  définie par **équipe** ou **business unit** dans les Réglages. La résolution applique
  équipe → business unit → global ; l'échéance proposée et la relance groupée suivent cette
  politique effective.
- Une **sélection multiple** dans le journal permet d'**acquitter**, **déroger** ou
  **rouvrir** plusieurs décisions en une fois ; le bilan distingue les lignes appliquées
  et les refus motivés (rôle, propriétaire, échéance).
- Les **revues à venir** sont rappelées dans une fenêtre configurable (7 jours par défaut,
  ou surcharge locale) : liste dédiée dans le journal, compteur du bandeau global et carte
  Qualité du portail.
- Les **revues programmées** (échues et à venir) sont listées dans le journal avec une
  action **« Revue faite »** : la prochaine échéance est créée selon la politique effective
  de l’objet, l’événement est historisé et audité. Le plan de revue s’exporte en **CSV daté**
  et alimente l’historique partagé des exports.
- Un **centre de notifications** persistant est accessible depuis la barre supérieure :
  dérogations échues et revues à venir, compteur non lu, panneau consultable, filtres par
  état de lecture et par type, acquittement individuel ou global. Il se ferme par clic
  extérieur ou touche Échap. La lecture est mémorisée **par utilisateur** dans le snapshot
  et n'efface jamais l'anomalie.
- L'onglet **Exports** conserve un **historique partagé des exports qualité** dans le
  snapshot : type de rapport, nom du fichier, horodatage et auteur. L'historique peut être
  exporté en CSV ou purgé par un administrateur.
- L'onglet **Décisions** est le journal de ces décisions : code de l'anomalie, objet,
  dernière mise à jour, statut, propriétaire, note et historique. Il respecte les filtres
  `object`, `bu` et `vs`, se filtre par code, statut, propriétaire, échéance (à revoir,
  sous 7/30 jours, sans échéance), puis par **filtres avancés repliés** : plages de dates
  de revue, de création et de mise à jour, business unit et équipe. Le résumé indique le
  nombre de filtres actifs. Le journal se trie par code, échéance, statut ou objet, affiche
  des compteurs, une charge par propriétaire et une répartition par business unit/équipe
  **recalculés selon les filtres**, ainsi que l'historique des relances, et exporte le
  journal en **CSV**, **TSV** ou **Markdown** daté (échéances et dérogations à revoir
  incluses).
- L'onglet **Pilotage** donne les indicateurs de gouvernance (décisions sans
  propriétaire ou sans note, dérogations sans échéance, taux de revues échues, âge des
  décisions ouvertes) et la **tendance sur 8 semaines** des créations, acquittements,
  dérogations, réouvertures et revues. Il renvoie au journal filtré ; aucun indicateur
  n'est posé sur les pages de conception ou de lecture.
- L'**intervalle de revue par défaut** (30, 60, 90 ou 180 jours) et la **fenêtre de
  rappel** (3, 7, 14 ou 30 jours) sont réglables dans le journal, réservés aux
  administrateurs ; ils pilotent l'échéance proposée, la relance groupée et les rappels.
- Un **badge discret** dans le menu secondaire (entrée « Contrôle ») affiche le nombre de
  dérogations à revoir. Un **bandeau global dismissible** reprend les dérogations à revoir
  et les revues à venir. Le portail Vue d'ensemble expose une carte **Qualité** avec les
  compteurs de décisions et un lien vers le journal (ou vers `?overdue=1` si des
  dérogations sont échues). Ce sont des signaux, pas un tableau de bord.
- Aucun bouton de création d'objet hors carte/Atelier.
- **Analyse** (`#/analysis`) : couverture capacitaire, maturité, écarts et capacités
  partagées. C'est une lecture de décision, pas un contrôle de conformité. Le périmètre
  business unit global s'applique ; `?vs=<id>` et `?capability=<id>` conservent le contexte.

### 13.12.1 Philosophie des contrôles — quatre modes, quatre surfaces

Le contrôle qualité n'est pas une couche permanente posée sur les pages d'architecture.
Il se lit à quatre moments distincts, avec des surfaces et des gestes différents :

| Mode | Surface | Ce qu'on y met | Ce qu'on n'y met pas |
|---|---|---|---|
| **Créer / modifier** | Atelier, formulaires | Validation inline, erreurs bloquantes, pré-vol avant publication | Listes d'anomalies, KPI, heatmap |
| **Lire / explorer** | Carte, fiches, Explorer | Un signal local discret (badge/compteur) et un lien | Panneaux de contrôle, tableaux d'anomalies |
| **Contrôler** | `/control` | Worklist de conformité, filtres, liens de correction, inventaire | Couverture capacitaire, analyse de portefeuille |
| **Analyser** | `/analysis` | Couverture, maturité, écarts, capacités partagées | Anomalies, validations, liens cassés |

Règles opposables :

1. Une page de conception ou de lecture n'affiche **jamais** une liste d'anomalies ni une
   heatmap de contrôle comme contenu principal. Elle peut afficher **un** signal local,
   actionnable, qui ouvre l'espace compétent avec le contexte.
2. Les **validations bloquantes** restent au point d'action : on ne déplace pas une erreur
   de formulaire dans le Contrôle. Elles s'accompagnent d'un pré-vol avant publication.
3. `/control` est l'**unique registre** des anomalies, liens invalides, inventaires, de la
   conformité du métamodèle et des exports. Les Réglages ne gardent que l'administration
   système (stockage, sauvegarde, réinitialisation).
4. `/analysis` est l'**unique rendu complet** de la couverture capacitaire. Les fiches value
   stream et capacité gardent un résumé d'une ligne et un lien « Analyser… ».
5. Chaque signal a une **destination** : pas de compteur sans lien de correction ou de
   lecture. Les liens profonds conservent objet, business unit, value stream et date.
6. Les **revues** gardent leurs constats propres (anomalies de la revue, comparaison) :
   elles ne remplacent pas le contrôle global et ne le dupliquent pas.
7. Une anomalie a **un seul rendu canonique**. Les autres surfaces n'en affichent qu'un
   signal ou un lien, jamais une seconde liste complète.
8. Le contrôle est un **mode**, pas un passage obligé : aucune création, publication ou
   lecture ne dépend de la visite de `/control` ou `/analysis`.
9. Une anomalie peut être **acquittée** ou **dérogée**, jamais supprimée. La décision est
   persistée avec son propriétaire et sa date ; rouvrir l'anomalie remet le statut à
   `Ouverte`.

### 13.13 Onboarding

Trois gestes guidés, dans l'Explorer, sans modal : **créer un produit**, **créer son
équipe responsable**, **le rattacher à un value stream** (facultatif). Le produit est
proposé en premier (D-024/025) ; si aucune équipe n'existe, le formulaire de produit
explique la condition `PRD-001` et propose de la créer. La carte (`/map`) reste accessible
à tout moment. Objectif : première valeur en moins de 3 minutes. « Passer » est toujours
visible et n'a pas de conséquences. Le premier lancement ne demande **jamais** de créer un
business unit ni de choisir une intention.

### 13.14 `/_design` — Galerie interne

Page de référence du design system : tokens, primitives, états (croquis, brouillon, validé,
publié, temporel, conflit, erreur, vide, chargement), quartiers, bâtiments, routes, ports,
lentilles. Elle n'est pas dans la navigation produit. Elle sert de test visuel et de
contrat.

### 13.15 `/business-units/:id` — Business unit (unité d'organisation)

- **Bandeau** : nom, business unit parente, description, compteurs produits/capacités/applications/interfaces.
- **Carte** : produits de la business unit (y compris sous-unités), capacités, applications,
  interfaces ; équipes et sous-unités dans la carte Organisation.
- **Sections** : Produits · Capacités · Value streams · Organisation · Applications ·
  Interfaces · Information · Technologie · Processus · Roadmap · Décisions.
- **État vide** : « Aucun produit rattaché à cette business unit. Rattachez-lui un produit ou
  créez une sous-unité. »
- **Règle** : la business unit est une unité d'organisation ; elle ne possède pas le produit.
  La propriété reste l'équipe accountable.
- **Alias** : `#/domains/:id`, `#/business-domains/:id`, `#/library/domains/:id`, `#/view/domains/:id`.

### 13.16 `/portfolios/:id` — Portefeuille (objet natif, cible)

- **Bandeau** : nom, type (value stream, BU, thème, plateforme, ligne produit), nombre de
  produits, criticité agrégée.
- **Carte L1** : produits groupés par ligne/équipe, plateformes partagées, interfaces
  produit à produit, signaux de cycle de vie.
- **Sections** : Produits · Plateformes · Interfaces · Équipes · Cycle de vie · Risques ·
  Investissements.
- **Usage** : revue de portefeuille, arbitrage d'investissement, rationalisation.
- **État vide** : « Ce portefeuille ne contient encore aucun produit. »
- **Distinction** : cette page est celle de l'**objet natif `Portfolio`**, cible non exposée
  en v0.4. Elle ne se confond pas avec la destination **Explorer** ; le mot « portefeuille »
  ne désigne plus une destination de navigation.

## 14. Matrice d'états

| Écran | Chargement | Vide | Erreur | Conflit | Partiel |
|---|---|---|---|---|---|
| `/` Vue d'ensemble | squelette de tuiles | onboarding premier produit | « Impossible de lire le portail » + réessayer | — | périmètre vide → réinitialiser |
| `#/explore` Explorer (vue Produits : `#/products`) | squelette de cartes d'objet | onboarding premier produit | « Impossible de lire l'Explorer » + réessayer | — | filtres sans résultat → réinitialiser |
| `/map` Carte | squelette de quartiers | invitation à créer un produit | `MAP-ERR-001` + retour entreprise | — | `MAP-ERR-002` → niveau corrigé |
| `/products/:id` | frontière + blocs squelettes | « Ce produit n'a pas d'application » + ajouter | produit introuvable → carte + recherche | `REV-409` | application manquante → bloc fantôme |
| `/teams/:id` | liste + carte squelettes | « Cette équipe ne possède pas encore de produit » | équipe introuvable → carte | — | produit retiré → bandeau |
| `/value-streams/:id` | étapes squelettes | « Ajoutez la première étape » | value stream introuvable | — | étape sans produit → signal |
| `/capabilities/:id` | hiérarchie squelettes | « Aucune capacité réalisée » | capacité introuvable | — | couverture partielle → signal |
| `/applications/:id` | composants squelettes | « Application feuille » + ajouter un composant | application introuvable | — | nœud manquant → badge |
| `/infrastructure/:id` | nœuds squelettes | « Aucun nœud décrit » | nœud introuvable | — | application non déployée → signal |
| `/business-units/:id` | liste squelettes | « Aucun produit rattaché » | business unit introuvable | — | produit sans business unit → signal |
| `/portfolios/:id` | liste squelettes | « Aucun produit » | portefeuille introuvable | — | produit sans portefeuille → signal |
| `/interfaces/:id` | versions squelettes | « Aucune version » + créer | interface introuvable | — | version non publiée → bandeau |
| `/design/:id` | canevas + barre d'état | croquis d'exemple du modèle | vue introuvable → Atelier + recherche | `REV-409` : recharger/comparer/forcer | objets manquants → formes fantômes |
| `/library` | couvertures squelettes | recherche + filtres | erreur de lecture → bandeau | — | 0 résultat → élargir les filtres |
| `/control` | tables squelettes | « Aucune anomalie » + conformité | erreur → code + action | — | conformité partielle → profil manquant |
| `/analysis` | heatmap squelettes | « Aucune capacité dans ce périmètre » | erreur → code + action | — | périmètre sans produit → écarts visibles |
| Story / Revue | blocs squelettes | invitation à ajouter une vue | vue source retirée → bloc « source retirée » | — | cadrage orphelin → cadrage par défaut |

Aucun état vide n'affiche « aucune donnée » nu (NFR-027) : chaque état vide porte une
phrase et une action.

## 15. Accessibilité

- Parité clavier complète (tableau §11) ; aucun geste de navigation ou de conception
  exclusivement souris.
- Focus visible partout (`--focus-ring`, 2 px, offset 2 px) ; l'ordre de tabulation suit
  lentilles → carte → inspecteur → barre d'état.
- Contrastes AA ; les états temporels, les cycles de vie et les statuts ont motif + texte.
- `prefers-reduced-motion` : transitions à 0 ms, aucun mouvement automatique.
- La carte expose une **liste alternative** des objets du niveau courant (mode « liste »)
  pour les lecteurs d'écran et la navigation clavier linéaire.
- Les changements d'état sont annoncés (`aria-live="polite"`) : enregistrement, refus,
  zoom, publication, conflit.
- Aucun piège de focus : `Échap` ferme toujours l'élément contextuel.

## 16. Anti-CMDB, anti-tableau de bord — checklist de revue

Une porte est **NO-GO** si l'une de ces réponses est fausse :

1. `/` montre-t-il le portail **Vue d'ensemble**, `#/explore` l'Explorer (vue Produits
   `#/products` en alias) et `/map` la carte de l'entreprise, sans inventaire, tableau de
   bord ou galerie d'intentions ? La navigation principale se limite-t-elle à ces trois
   destinations, avec l'Atelier en secondaire et l'Organisation dans un espace de gestion
   distinct ?
2. Peut-on zoomer de l'entreprise à l'infrastructure sans changer d'outil ni perdre le
   contexte ?
3. Les lentilles changent-elles l'encodage sans déplacer aucun objet ?
4. Une route agrégée se déplie-t-elle vers des interfaces et versions réelles ?
5. Un produit est-il possédé par une équipe, et non par une business unit ?
6. Une application est-elle utilisée par des produits, et non possédée par eux ?
7. Peut-on créer un produit, une application ou une interface depuis la carte sans modal et
   sans changer de route ?
8. La suppression d'une forme laisse-t-elle l'objet intact ?
9. La palette est-elle dérivée du métamodèle chargé, sans classe codée en dur ?
10. Les bandes, quartiers, frontières et ports sont-ils des objets de la carte, pas des
    réglages cachés ?
11. Le croquis est-il visible comme croquis, et refusé à la publication ?
12. Les états temporels et les cycles de vie sont-ils lisibles sans couleur seule ni fiche ?
13. La Bibliothèque et le Contrôle sont-ils des espaces secondaires ?
14. L'Explorer reste-t-il un **annuaire de navigation** (types, facettes, favoris,
    responsabilités, vues sauvegardées), et non un tableau d'inventaire, un export ou une
    surface d'édition en masse ?
15. Aucune dépendance nouvelle (layout, graphe, icônes, virtualisation) sans décision ?
16. Aucune chaîne en dur, aucun token en dur, aucun accès dépôt depuis une vue ?
17. Une page de conception ou de lecture affiche-t-elle au plus **un signal local + un
    lien**, jamais une liste d'anomalies ou une heatmap de contrôle ?
18. `/control` est-il l'**unique registre** des anomalies, liens invalides, inventaires,
    conformité du métamodèle et exports ? Les Réglages sont-ils limités au système ?
19. La couverture capacitaire complète est-elle rendue dans `/analysis`, et non dans les
    fiches value stream/capacité ?
20. Chaque signal a-t-il une destination contextuelle (objet, business unit, value stream,
    date) sans dupliquer le contrôle ?

## 17. Légende de carte (toujours accessible)

La légende est un panneau discret de la barre d'état, jamais un modal :

- quartiers, bâtiments, blocs, utilités ;
- routes agrégées et routes dépliées ;
- ports et consommations ;
- lentilles actives et encodages (couleur, épaisseur, motif) ;
- états temporels (motif + mot) et cycles de vie ;
- statuts de formalisation (croquis, brouillon, validé, publié).

Elle est aussi rendue dans `/_design` et dans l'export Markdown de la carte.

## 18. Ce que ce document ne fixe pas

- Les polices exactes et la marque (tokens, hors périmètre).
- Le contenu rédactionnel des exemples (analyste, `i18n/fr.json`).
- L'algorithme de placement des nouveaux objets et le routage avancé des arêtes.
- Les icônes normatives : aucune reproduction (risque de licence) ; les glyphes du profil
  restent des pictogrammes internes.
- La taxonomie produit au-delà de trois niveaux.
- La synchronisation CMDB et la découverte automatique (hors cible v0.4).
