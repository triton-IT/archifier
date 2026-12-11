# Spécification fonctionnelle — La carte produit de l'entreprise (cible v0.4, base MVP1)

| | |
|---|---|
| **Statut documentaire** | **Normatif** pour la vision, les parcours, les `FR-*`, les `NFR-*` et les scénarios d'acceptation ; **informatif** pour les types, cardinalités, routes et codes exacts, qui appartiennent aux contrats (voir `docs/documentation-governance.md`). |

## Cadre, objectifs et décisions structurantes

Cette spécification décrit la cible **v0.4** d’un référentiel de modélisation d’architecture d’entreprise collaboratif, adossée au MVP1/MVP3 existant. Le produit doit permettre à plusieurs équipes de construire et de posséder leurs produits, de publier les interfaces qu’ils exposent aux autres produits, de réutiliser les objets publiés sans les dupliquer, de documenter l’architecture et de la parcourir de l’entreprise jusqu’à l’infrastructure. L’interrogation en langage naturel et les propositions IA sont une **cible non livrée en v0.4** (D-013), pas une condition d’acceptation du lot courant.

Archifier possède un **portail Vue d'ensemble** à l’accueil (`#/`), un **Explorer** multi-objets (`#/explore`) dont la **vue Produits** reprend le catalogue filtrable (`#/products`, alias), une surface de navigation spatiale, la **Carte de l’entreprise** (`#/map`), et une surface d’édition, l’**Atelier de vues**, qui conserve deux postures : **CONCEPTION**, orientée création et modification, et **LECTURE**, orientée navigation, recherche, consultation historique, comparaison, storytelling et revue des interfaces. Un espace secondaire de **Contrôle** héberge inventaires, anomalies et couverture. Archifier est un outil d’architecture, pas une CMDB : on y navigue en zoomant et on y conçoit en dessinant ; le référentiel se remplit comme conséquence du geste de conception.

> **Révision de cohérence (6 décembre 2026).** Les routes canoniques sont `/` = portail Vue d'ensemble, `#/explore` = Explorer (vue Produits : `#/products`), `#/map` = Carte. Le domaine métier n'existe plus : la **business unit** est l'unité d'organisation, `Domain` est un espace de vues interne. Les relations `0..n` signalent une anomalie ; seules les obligations marquées « requis à la publication » bloquent. Les détails opposables sont dans `docs/contracts/C-10-produit-carte-navigation.md` et `docs/contracts/C-06-routes.md`. **D-044** retire de cette spec les tableaux `PRD/BU`, les routes et les codes déjà possédés par les contrats ; ils sont résumés ici et définis là-bas.

Le référentiel est la source de vérité ; une carte ou une vue est une **représentation d’objets du référentiel**. La suppression d’une occurrence graphique ne supprime donc jamais implicitement l’objet qu’elle représente. Inversement, un même objet peut apparaître dans plusieurs cartes, plusieurs vues, plusieurs histoires et plusieurs contextes produits. Cette séparation est ce qui permet à la surface d’être fluide sans que la vérité devienne approximative.

### Statut d’ArchiMate 4

Il faut recadrer explicitement la cible ArchiMate 4. Au **17 novembre 2026**, les sources officielles de The Open Group que j’ai pu vérifier continuent d’indiquer **ArchiMate 3.2 comme dernière version du standard**. Le programme de certification officiel reste nommé « ArchiMate 3 » et The Open Group décrit 3.2 comme la version la plus récente du standard. Je n’ai trouvé aucune spécification ArchiMate 4 publiée officiellement par The Open Group à cette date.

La cible doit donc avoir **ArchiMate 4 comme cible explicite**, mais **ne doit inventer aucun métamodèle ArchiMate 4**. L’implémentation initiale doit être conforme au métamodèle ArchiMate 3.2 disponible, avec une architecture permettant de charger ultérieurement un métamodèle `archimate:4.x` sans migration destructive du référentiel.

La décision de conception est donc :

| Sujet | Décision cible |
|---|---|
| Cible métier | ArchiMate 4 |
| Métamodèle effectivement implémenté au lancement | ArchiMate 3.2 |
| Identifiant de métamodèle | `archimate:3.2` |
| Préparation ArchiMate 4 | métamodèle versionné et externe au code métier |
| Migration future | mapping explicite 3.2 → 4.x après publication officielle |
| Communication UI | « Cible ArchiMate 4 — règles actuellement basées sur ArchiMate 3.2 » |
| Interdiction | aucune classe, relation ou règle dite « ArchiMate 4 » ne peut être créée avant publication normative |

Cette séparation est d’autant plus importante qu’ArchiMate définit de vraies contraintes de métamodèle : tous les types de relations ne sont pas autorisés entre tous les types d’éléments. The Open Group présente également explicitement les couches Business, Application et Technology comme des dimensions centrales du langage.

BPMN sera basé sur **BPMN 2.0.2**, qui reste la spécification formelle publiée par l’OMG avec métamodèles et XSD normatifs. UML sera basé sur **UML 2.5.1**, également publié avec métamodèle XMI normatif.

**Hypothèses de la cible.** Une instance correspond à un référentiel d’entreprise. Les utilisateurs sont identifiés individuellement afin d’assurer auteur, historique et commentaires. Tous les utilisateurs ont exactement les mêmes capacités ; la « posture lecture » est un mode d'affichage, pas un rôle. Une **équipe** est l’unité de responsabilité ; une **business unit** est une unité d’organisation, pas une frontière de sécurité.

**Hors périmètre MVP1.** Il n’existe ni RBAC, ni ABAC, ni workflow d’approbation obligatoire, ni restriction de modification par domaine. Aucun connecteur applicatif tiers n’est fourni, à l’exception de l’import/export OpenAPI. La synchronisation temps réel de type édition simultanée caractère par caractère est **reportée au MVP2** (voir « Collaboration temps réel ») ; l’IA générative (FR-022 à FR-025), le moteur BPMN exécutable, la simulation de processus et la conformité UML/BPMN intégrale restent différés.

**Lecture des sections historiques.** Les sections MVP1 conservées ci-dessous parlent encore de « domaine responsable ». Elles se lisent désormais comme **équipe accountable** pour la propriété et **business unit** pour le regroupement. Les FR-055 à FR-086 et les décisions D-023, D-024, D-028, D-029, D-042, D-043 et l’avenant Option B prévalent.

> **Mise à jour D-028 / D-029 / D-042 (6 décembre 2026) et avenant Option B.** `/` est le
> **portail Vue d'ensemble** ; l’**Explorer** est sur `#/explore`, sa vue **Produits** sur
> `#/products` (alias) ; la carte sur `#/map`.
> Le contexte **Périmètre** (business unit, géographie) et **Date de référence** est partagé
> et persisté ; il s'applique au portail, à l’Explorer, aux listes de la Bibliothèque, à la
> Carte, à l'inventaire du Contrôle et aux fiches business unit. La date filtre les interfaces
> et les initiatives datées. La géographie est modélisée par `Site` (D-029) ; l'état
> As-Is/Transitions/To-Be reste porté par les vues authored, pas par un attribut global des
> produits.
>
> **Mise à jour D-042.** La **business unit** reste l’unité d’organisation et conserve
> son nom. Le domaine métier (`BusinessDomain`) est supprimé ; ses données sont fusionnées
> dans les business units au chargement du snapshot. Le `Domain` historique devient un **espace de
> vues** interne.
>
> **Mise à jour D-043 (5 décembre 2026) et avenant Option B (6 décembre 2026).** La
> navigation principale se limite à trois destinations de lecture : **Vue d'ensemble**
> (`#/`), **Explorer** (`#/explore`) et **Carte** (`#/map`). L'**Explorer** est un annuaire
> multi-objets ; sa vue **Produits** reprend le catalogue sur `#/products` (alias). L'**Atelier**
> est une surface secondaire ; l'**Organisation** (business units, géographies) est gérée
> depuis `#/business-units` et `#/sites`. Le **Périmètre** (business unit, géographie) et la
> **Date de référence** sont deux contrôles distincts. Le drill-down reste la lecture de
> référence : portail → carte → produit → application → infrastructure.

## Cible v0.4 — Le produit, la carte et le zoom

> **Décision structurante (D-023).** Le point d’entrée du produit n’est plus l’Atelier de vues ni un formulaire de domaine. C’est la **Carte de l’entreprise**, une projection navigable du référentiel qui se zoome de l’entreprise jusqu’à l’infrastructure en passant par les produits, les applications et les interfaces. Le **produit** devient l’unité de lecture et de responsabilité ; le **domaine** devient un **espace de vues interne**, et non une classification métier. *Pour le point d’entrée, D-028/D-043 retiennent le portail **Vue d'ensemble** ; la carte reste la surface de drill-down.*
>
> **Précisions D-024/025/027/028/043/045 et Option B.** Le **portail Vue d'ensemble** est
> l’accueil (`#/`) et s’ouvre sur la projection **Value streams** ; l’**Explorer**
> (`#/explore`) est un annuaire multi-objets, dont la **vue Produits** reprend le catalogue
> filtrable (`#/products`, alias) ; la carte est servie par `#/map`
> (`MapQuery::map_default()` : scope et niveau Entreprise, lentille primaire `VALUE` à L0/L1).
> Le value stream est l’**entrée métier** ; le produit reste le **pivot** de la carte, pas la
> clé primaire du référentiel : capacités, applications, interfaces et données gardent une
> lecture autonome et sont des vues de l’Explorer. La **business unit** est l’axe
> d’organisation facultatif du portefeuille ; elle ne remplace ni l’équipe accountable ni le
> value stream. La société/groupe reste une dimension distincte à modéliser (D-024 §5), pas un
> attribut du produit.

Cette section définit la cible. Les sections « Périmètre fonctionnel du MVP1 » et « L’Atelier de vues » restent la base historique de l’Atelier ; elles sont désormais **subordonnées** au portail, à la carte et à l’ontologie produit. En cas de conflit, la présente section et les décisions D-023, D-024, D-028, D-029, D-042 et D-043 prévalent.

### 1. Le problème que la cible résout

Le MVP3 a corrigé un défaut réel : le lot 1 s’ouvrait sur un inventaire de domaines et se lisait comme une CMDB. Mais l’accueil est devenu **ultra guidé** : il demande de choisir une intention de vue avant d’avoir vu l’entreprise, puis de nommer un domaine. Ce parcours mélange trois questions distinctes :

| Question de l’utilisateur | Réponse attendue | Ce que le MVP3 proposait |
|---|---|---|
| « À quoi ressemble mon entreprise ? » | une carte, des produits, des flux | sept intentions de vue |
| « Qui est responsable de quoi ? » | des équipes, des produits, des interfaces | un domaine, notion ambiguë |
| « Que se passe-t-il si je change ceci ? » | une traversée produit → application → interface → infrastructure | un canevas à dessiner |

Le résultat est un **guide de création** là où l’utilisateur cherchait une **carte mentale**. La cible inverse le parcours : on voit d’abord l’entreprise, on zoome ensuite, on modifie au niveau où l’on se trouve.

**Ce que la cible supprime.**

- On ne demande plus de créer un domaine avant d’avoir vu l’entreprise.
- On ne propose plus une intention de vue comme préalable : elle devient une lentille ou une action de détail.
- On ne dessine plus la carte à la main : elle est générée depuis le référentiel, avec des ancres stables.
- On ne confond plus produit et application : le produit utilise, l’application est utilisée.
- On ne réduit plus une interface à une flèche : elle a un fournisseur, des consommateurs, des versions et un contrat.

### 2. Ce que la recherche confirme

La cible ne part pas d’une intuition isolée. Elle assemble des pratiques établies, en corrigeant leurs limites.

| Source | Ce qu’elle apporte | Ce qu’elle ne suffit pas à faire |
|---|---|---|
| **ArchiMate 3.2** (The Open Group) | `Product`, `ValueStream`, `Capability`, couches Business/Application/Technology, relations contraintes | `Product` ArchiMate est un composite métier (services + structure passive + contrat), pas une unité de propriété ; il ne compose pas des applications |
| **C4 model** (Simon Brown) | zoom hiérarchique système → conteneur → composant → code, public adapté | s’arrête au logiciel ; ne couvre ni l’entreprise, ni les value streams, ni l’infrastructure physique |
| **Team Topologies** (Skelton & Pais) | équipes stream-aligned, plateforme, enabling, sous-système compliqué ; modes d’interaction | ne dit pas comment rattacher une équipe à un produit ni comment visualiser le SI |
| **TOGAF / Business Architecture Guild** | capability map stable, value stream en étapes, croisement capacité × étape | ne fournit pas de modèle de portefeuille produit ni de navigation |
| **Product operating model / taxonomies produit** | portefeuille → ligne/famille → produit → plateforme ; le produit n’est pas l’application | les taxonomies commerciales ne couvrent pas les applications et les interfaces |
| **Pratiques de catalogue d’API** | interface = fournisseur, consommateurs, versions, cycle de vie, contrat | ne couvre pas les interfaces métier ni les interfaces d’infrastructure |
| **Pratiques de « city map » / paysage applicatif** | géographie stable, pan/zoom, calques et styles, mémoire spatiale | une carte dessinée à la main pourrit ; elle doit être générée depuis le référentiel |

La synthèse est donc : **ArchiMate pour la structure, un modèle natif pour le produit et l’équipe, une carte pour la navigation, des lentilles pour les dimensions, BPMN et UML pour le détail.** Aucune de ces pièces ne remplace les autres.

### 3. Vocabulaire : les distinctions qui manquaient

Le mot « domaine » est utilisé pour désigner au moins quatre choses. La cible sépare la **business unit** (organisation) de l’ancien **domaine métier** (classification), désormais supprimé.

| Notion | Question à laquelle elle répond | Définition | Exemple | N’est pas |
|---|---|---|---|---|
| **Produit** (`Product`) | Quelle valeur, pour qui, sous quelle responsabilité ? | Unité durable de valeur offerte à des utilisateurs internes ou externes, possédée par une équipe, avec cycle de vie, capacités, applications, interfaces et données. | « Paiement en ligne » | Une application, un projet, une business unit. |
| **Équipe** (`Team`) | Qui possède et qui opère ? | Unité durable de responsabilité, avec une mission et un type de topologie. | « Équipe Paiements » | Un département, une business unit, un service. |
| **Value stream** (`ValueStream`) | Quel parcours de bout en bout ? | Séquence d’étapes qui produit un résultat pour un client ou un ayant droit. | « Souscrire un contrat » | Un processus BPMN, un produit. |
| **Étape de value stream** (`ValueStreamStage`) | Quelle valeur à quelle étape ? | Étape ordonnée du flux, avec la valeur produite. | « Encaisser » | Une tâche BPMN. |
| **Capacité** (`Capability`) | Que sait faire l’entreprise ? | Aptitude stable et hiérarchique, indépendante de l’organisation. | « Gestion des paiements » | Une fonction, un processus, une application. |
| **Portefeuille** (`Portfolio`) | Comment investir et grouper ? | Regroupement de produits pour l’investissement ou la navigation. | « Portefeuille Clients » | Un value stream. |
| **Application** (`Application`) | Quel système logiciel déployé ? | Système composé de composants, exposant et consommant des interfaces, opéré par une équipe. | « Payment Service » | Un produit. |
| **Composant applicatif** (`ApplicationComponent`) | Quelle partie de l’application ? | Module, service, batch, adaptateur, base ou UI à l’intérieur d’une application. | « Ledger » | Une application. |
| **Interface** (`Interface`) | Quel contrat à quelle frontière ? | Point d’accès versionné, avec fournisseur, consommateurs, contrat et cycle de vie. | « Payment API v2 » | Une flèche, une intégration. |
| **Nœud technique** (`TechnologyNode`) | Sur quoi ça tourne ? | Plateforme, serveur, cluster, réseau, base, environnement. | « Cluster paiement » | Une application. |
| **Business unit** (`BusinessUnit`) | Quelle unité d’organisation porte le portefeuille ? | Regroupement organisationnel facultatif et hiérarchique des produits. | « R&D » | Un propriétaire. |
| **Site** (`Site`) | Où se situe l’organisation ou le déploiement ? | Géographie native : région, pays, ville, site, datacenter ou cloud. | « Datacenter Lyon » | Une business unit. |
| **Initiative** (`Initiative`) | Quel changement daté ? | Lot de changement (migration, programme, vague). | « Migration v2 » | Un produit. |

Trois distinctions sont **opposables** :

1. **Produit ≠ application.** Un produit peut utiliser plusieurs applications ; une application peut servir plusieurs produits. Une application partagée est un fait architectural, pas une anomalie à masquer.
2. **Équipe ≠ business unit.** L’équipe possède et opère le produit ; la business unit le regroupe dans l’organisation. Une business unit ne peut pas remplacer une équipe accountable.
3. **Value stream ≠ processus.** Le value stream est un flux de valeur agrégé, sans gateway ni exception ; le processus BPMN est sa réalisation détaillée, avec chemins et événements.

**Produit informatique.** Un produit est dit informatique lorsque sa valeur est rendue principalement par du logiciel : application, API, plateforme, données. La cible couvre les produits informatiques **internes** (outils métier, plateformes, services partagés) et **externes** (offres clients, partenaires). C’est le point de départ de la carte : les produits informatiques de l’entreprise, leurs applications, leurs interfaces et leur infrastructure.

Un produit métier qui n’est pas rendu par du logiciel n’est pas un nœud de la carte. Il peut apparaître comme acteur, contexte ou produit ArchiMate dans une vue authored, mais il ne dilue pas la carte des produits informatiques.

**Hiérarchie de portefeuille.** Un portefeuille regroupe des produits pour l’investissement ou la navigation. Une ligne ou famille de produits est un regroupement transversal, utilisé quand le portefeuille est trop large. La cible s’arrête à **trois niveaux de `Product`, produit inclus** : produit → sous-produit → sous-sous-produit. Le portefeuille n’est pas un niveau de cette hiérarchie ; une ligne ou famille est un `Portfolio` de type `PRODUCT_LINE`. Les taxonomies commerciales fines (bundle, variante, SKU) ne sont pas modélisées : elles appartiennent au système de gestion produit, pas à l’architecture d’entreprise.

**Business unit.** Une business unit est un regroupement **organisationnel** facultatif : elle dit qui porte le portefeuille dans l’organisation. Un produit appartient à au plus une business unit. Elle ne remplace ni l’équipe accountable, ni le value stream, et elle n’est pas une société juridique. La business unit peut avoir une business unit parente.

### 4. Ontologie et règles

```text
Entreprise
 ├─ Business units (optionnel) ──regroupent──> Produits
 ├─ Équipes ──possède──> Produits
 │            └──opère──> Applications
 ├─ Value streams ──étapes──> [Produits, Capacités]
 ├─ Portefeuilles ──regroupent──> Produits
 ├─ Capacités ──réalisées par──> Produits
 │             └──supportées par──> Applications
 ├─ Produits ──utilisent──> Applications ──composées de──> Composants
 │     ├──exposent/consomment──> Interfaces ──versions──> Contrats
 │     └──contribuent à──> Étapes de value stream
 ├─ Applications ──déployées sur──> Nœuds techniques
```

Les relations et cardinalités exactes sont fixées par le contrat `docs/contracts/C-10-produit-carte-navigation.md`. Les conséquences produit suivantes sont, elles, directement vérifiables en revue.

Les règles de domaine exactes — cardinalités, propriété, publication, anomalies — sont
fixées par **C-10 §4 et §11**. La spec fonctionnelle ne les recopie plus ; elle en retient
les conséquences produit vérifiables en revue :

- un produit **publié** a une équipe accountable ; un brouillon peut ne pas en avoir
  (`PRD-001`) ;
- une application **publiée** a une équipe opératrice ; un brouillon peut ne pas en avoir
  (`PRD-009`) ;
- une interface **publiée** a au moins une version publiée (`PRD-025`) ;
- une consommation référence toujours une version précise (`PRD-026`) ;
- une application partagée est un signal de couplage, pas une faute (`PRD-006`) ;
- une business unit organise le portefeuille ; elle ne possède ni produit ni équipe
  (`BU-001`, `PRD-031`) ;
- un produit sans application reste autorisé en découverte, signalé (`PRD-032`).

Le détail des règles, des anomalies et des tests est dans **C-10 §4, §11 et §12** ;
le registre des codes est dans **C-08**.

**Heuristique d’alignement équipe / produit.** Un produit `CUSTOMER` ou `INTERNAL` est généralement possédé par une équipe **stream-aligned** ; un produit `PLATFORM` par une équipe **plateforme** ; un produit `DATA` par une équipe plateforme ou stream-aligned ; une équipe **enabling** ne possède pas de produit en propre, elle aide les autres à élever leur capacité. Ce n’est pas une contrainte de validation, mais un signal de cohérence que la carte peut afficher.

### 5. La carte de l’entreprise

#### 5.1 Définition

La carte est une **projection générée, à géographie stable, du référentiel**. Elle n’est :

- ni un diagramme authored : on ne la dessine pas à la main ;
- ni un inventaire : elle ne présente pas de table comme contenu principal ;
- ni un tableau de bord : les compteurs sont des symptômes, pas le contenu.

Elle est une **carte** au sens où elle donne des repères stables, se parcourt au zoom et accepte des calques. La métaphore urbaine est une grammaire de lecture, pas une décoration :

| Élément de carte | Objet du référentiel | Rôle |
|---|---|---|
| **Quartier** | Value stream, portefeuille ; unité d’organisation en cible | Périmètre navigable |
| **Bâtiment** | Produit | Unité de valeur et de responsabilité |
| **Bloc / pièce** | Application | Système logiciel à l’intérieur du produit |
| **Étage / local** | Composant applicatif | Partie de l’application |
| **Utilitaire** | Produit plateforme, nœud partagé | Capacité transverse |
| **Route** | Interface ou flux agrégé | Dépendance entre fournisseur et consommateur |
| **Port** | Interface exposée | Point d’entrée sur une frontière |
| **Panneau** | Label, état, criticité, propriétaire | Information lisible sans ouvrir de fiche |

La carte ne crée pas de concept métier : un quartier n’est pas un objet, c’est le rendu d’un value stream ou d’un portefeuille (l’unité d’organisation reste une cible, non projetée à ce jour). Un bâtiment est un produit ; un bloc est une application. Un bloc est dessiné dans la frontière d’un produit parce qu’il est **utilisé dans ce contexte**, pas parce qu’il appartient au produit : une application partagée apparaît dans plusieurs produits, et c’est précisément ce que la carte doit rendre visible. Cette discipline évite la « carte jolie mais fausse ».

#### 5.2 Les cinq niveaux

Cinq niveaux structurent la lecture : **Entreprise**, **Portefeuille**, **Produit**,
**Application**, **Infrastructure**. Leur contenu obligatoire, leurs clics et leurs
agrégations sont fixés par **C-10 §6.4 et §8** ; le rendu visuel est décrit par
`docs/ui-spec.md` §4. La spec fonctionnelle retient le comportement attendu :

- le zoom est **sémantique** : franchir un seuil change la requête et l’agrégation, pas
  seulement l’échelle du dessin ;
- il est aussi **géographique** : le cadrage reste continu, l’objet cliqué reste au même
  endroit, le fil d’Ariane situe le niveau courant ;
- à L1, la **liste des produits du périmètre** reste accessible en panneau ou en mode
  liste ; la carte reste le contenu principal ;
- un quartier value stream affiche ses étapes comme une **bande de lecture** ; un produit
  n’est jamais dupliqué dans plusieurs bandes.

> **Première tranche.** Les quartiers projetés à L0 sont les value streams, les plateformes
> partagées et « Non rattaché » ; le quartier portefeuille reste une cible (D-024 §5). La
> business unit est un filtre de périmètre, pas un quartier.

#### 5.3 Géographie stable

La géographie est **stable** : chaque objet reçoit une ancre persistée par niveau, un objet
sans ancre reçoit une position déterministe, et changer de lentille, de filtre ou de date ne
déplace rien. Un produit n’apparaît qu’une fois à L0, dans son value stream principal ou son
portefeuille de repli, sauf un produit `PLATFORM` qui vit dans « Plateformes partagées »
(D-035). Déplacer un objet est une édition explicite (`pinned=true`) ; un conflit d’ancre
est résolu visuellement, jamais par une écriture implicite.

Les champs, règles d’ancre et codes sont fixés par **C-10 §10**.

#### 5.4 Arêtes et agrégation

Une route représente un ensemble de consommations d’interfaces ; elle n’est pas une flèche
anonyme. À chaque niveau, elle agrège les interfaces du périmètre et reste **dépliable** :
le clic liste les interfaces, versions, fournisseurs, consommateurs et états. Une route non
dépliable est un défaut (`MAP-ERR-005`) ; une arête stratégique saisie manuellement est
marquée comme telle et ne remplace jamais une arête dérivée.

Les arêtes de contribution, support de capacité, déploiement et flux de données sont des cibles. En v0.4, la projection effective produit les arêtes d'interface et de déploiement ; les arêtes de valeur, capacité et données ne sont pas encore dépliables. Le détail des règles par niveau est dans **C-10 §8**.

#### 5.5 Contexte, focus, profondeur

- Le périmètre courant est pleinement rendu ; les objets externes restent visibles en **contexte atténué** pour montrer les dépendances sortantes.
- Un objet sélectionné met en évidence ses chemins entrants et sortants, sans quitter la carte.
- Le fil d’Ariane est toujours visible : `Entreprise › Commande client › Paiement › Payment Service › Cluster paiement`.
- Une mini-carte situe le viewport ; la recherche et la palette de commandes permettent de sauter à un objet et de zoomer au bon niveau.
- Une vue « liste » est disponible pour l’accessibilité et le contrôle, mais elle n’est jamais le contenu principal.

#### 5.6 Lire et éditer sur la carte

La carte a deux postures, comme l’Atelier :

- **Lecture** : chrome réduit, pas de poignées, navigation par zoom, panneaux contextuels, liens profonds.
- **Édition** : création et modification **sur place** d’un produit, d’une équipe, d’une application, d’une interface, d’un rattachement de capability ou d’une étape de value stream. Aucun formulaire modal, aucun changement de route obligatoire.

Créer depuis la carte reste un geste explicite : une forme vide n’est pas un objet ; un clic sur « Nouveau produit » ouvre un panneau latéral non bloquant, avec nom, type et cycle de vie. L’équipe accountable peut être créée ou rattachée dans le même panneau ; un produit peut rester en brouillon sans équipe et la publication attend PRD-001. La formalisation peut être différée, la publication non.

#### 5.7 L’Explorer multi-objets (`#/explore`)

L’Explorer n’est ni la carte ni un inventaire de contrôle : c’est un **annuaire de
navigation** du même référentiel. Il remplace la destination **Portefeuille** et expose les
types d’objets navigables — produits, value streams, capacités, applications, interfaces,
équipes, business units, infrastructure — avec recherche, facettes et vues personnelles.

- L’onglet de type est le premier contrôle ; `Tous` regroupe les résultats par type avec un
  aperçu, sans déverser une table unique. À l’ouverture, l’Explorer reprend le dernier type
  consulté, sinon `Tous` : le produit reste un pivot, pas la destination.
- La **vue Produits** (`#/explore?type=product`, alias `#/products`) reprend le catalogue :
  cartes produit, recherche, équipe, business unit, géographie, type, cycle de vie,
  criticité, value stream, capacité, application, niveau d’interface, exposition,
  complétude et tri.
- La vue Produits **groupe les produits par business unit** lorsqu’il en existe ; les
  produits sans business unit forment « Sans business unit ». Sans business unit dans le
  référentiel, il reste une grille plate avec une invitation à en créer une.
- Chaque carte produit montre nom, type, cycle de vie, criticité, équipe accountable,
  **business unit**, value stream, nombre de capacités/applications/interfaces, signaux et
  manques.
- Un filtre value stream couvre le value stream principal et les étapes auxquelles le produit
  contribue ; un filtre géographie porte sur les sites de la business unit et des nœuds de
  déploiement des applications du produit.
- Les filtres sont sérialisés dans l’URL (`#/explore?type=product&team=…&bu=…&site=…&lifecycle=…&capability=…`)
  et partageables ; `#/products?…` reste un alias qui conserve les filtres existants.
- L’état vide propose de créer un produit, de charger l’exemple ou d’ouvrir la carte.
- Les facettes portefeuille, étape, données, risque et initiative attendent leurs commandes
  d’édition ; elles ne sont pas affichées comme renseignées.
- L’Explorer **n’est pas un inventaire de contrôle** : pas de table d’audit, pas d’export,
  pas d’édition en masse. La Bibliothèque et le Contrôle restent les espaces assumés pour
  ces usages.

##### 5.7.1 Espace personnel

L’Explorer porte une couche personnelle, locale à l’utilisateur courant et accessible depuis
l’avatar de la coquille :

- **Favoris** : objets épinglés explicitement, tous types confondus, avec étoile sur les
  cartes et les fiches d'objet.
- **Mes responsabilités** : vue **dérivée**, jamais saisie. Elle liste les produits dont
  l’utilisateur est membre de l’équipe accountable ou d’une équipe contributrice, les value
  streams dont son équipe est propriétaire, les applications que son équipe opère,
  l’infrastructure dont son équipe est fournisseuse et les équipes dont il est membre. Elle
  exige l’appartenance utilisateur↔équipe (`Team.memberUserIds`) ; sans appartenance, l’état
  vide propose de rattacher l’utilisateur à une équipe.
- **Récents** : consultation automatique, plafonnée et ordonnée par date.
- **Vues sauvegardées** : requête nommée (type, recherche, facettes, tri), créée, renommée
  et supprimée par l’utilisateur.

Les favoris, récents et vues sauvegardées sont des **préférences**, pas des faits
d’architecture : ils vivent dans le stockage local par utilisateur, ne sont pas sérialisés
dans `Dataset` et ne partent pas dans `.archifier.json`. Changer d’utilisateur change ces
listes. Un lien partagé transporte la requête, jamais l’identité ni les préférences.

La carte est servie par `/map` avec les niveaux, lentilles, routes et liens profonds décrits ci-dessus.

#### 5.8 Le portail Vue d'ensemble (`#/`)

Le portail est l’accueil. Il lit le même référentiel et **ne crée ni objet ni relation**. Il expose trois projections :

- **Capacités** : tuiles réelles, regroupées par familles de présentation ;
- **Value streams** : value streams et produits rattachés ;
- **Organisation** : business units et équipes.

Chaque tuile ouvre la fiche de l’objet. Le bandeau expose trois destinations de lecture — **Vue d'ensemble**, **Explorer**, **Carte** — et deux contrôles distincts : **Périmètre** (business unit, géographie) et **Date de référence**. L’**Organisation** (`#/business-units`, `#/sites`) est une surface secondaire de gestion ; l’**Atelier** est la surface d’édition des vues authored. Aucun de ces espaces n’est un passage obligé.

### 6. Les lentilles : plusieurs dimensions, une géographie

Une **lentille** est une projection du même graphe. Elle répond à une question et encode une dimension. Les lentilles se **superposent** : couleur par équipe, arêtes par interface, filtre par cycle de vie.

Le catalogue des lentilles (`VALEUR`, `CAPACITÉ`, `PRODUIT`, `ORGANISATION`, `APPLICATIF`,
`INTERFACE`, `TECHNOLOGIE`, `DONNÉES`, `TEMPS`, `RISQUE`) et leur encodage par niveau sont
fixés par **C-10 §7**. La spec fonctionnelle retient les règles de lecture :

Règles :

- Au moins une lentille est active ; la lentille par défaut est `VALEUR` à L0/L1, `INTERFACE` à L2/L3 et `TECHNOLOGIE` à L4 (D-045).
- Une lentille ne modifie jamais la position, la taille ou la hiérarchie.
- Une lentille indisponible au niveau courant est grisée avec sa raison, pas silencieusement retirée.
- La légende est toujours accessible et nomme la lentille, l’encodage et les états.
- Les sept intentions de l’Atelier deviennent des **lentilles ou des actions de détail** : « Applicatif » → lentille applicative ; « Processus » → ouverture BPMN d’une étape ; « Revue d’interface » → lentille interface. Elles ne sont plus un préalable à la création d’un espace de vues.

> **Disponibilité v0.4.** `VALEUR`, `CAPACITÉ`, `PRODUIT`, `ORGANISATION`, `APPLICATIF`, `INTERFACE` et `TECHNOLOGIE` sont disponibles. `TEMPS` n’est applicable qu’aux objets datés (versions d’interface, initiatives, vues authored). `DONNÉES` et `RISQUE` restent des cibles V0.4.1/V0.5 : elles s’affichent grisées tant que `DataObject` et `Risk` ne sont pas livrés. Les liens de contribution, support, déploiement et flux de données sont dérivés de leurs relations propres, pas des consommations d’interface.

### 7. Les pages : du produit à l’infrastructure

Chaque page est une **carte à son niveau**, pas un formulaire. Un panneau latéral porte les propriétés ; le contenu principal reste spatial.

#### 7.1 Page produit

- **Bandeau** : nom, type, cycle de vie, criticité, équipe accountable, **business unit**, value streams, qualité signalée.
- **Carte L2** : frontière du produit, ports d’interfaces exposées, applications à l’intérieur, produits/applications externes en contexte, socle technique en bas.
- **Sections** : Vue d’ensemble · Valeur & clients · Capacités · Applications · Interfaces · Données (cible V0.5) · Équipe & organisation · Cycle de vie & roadmap · Risques & conformité (cible V0.4.1) · Vues, Stories, décisions.
- **Actions** : ajouter une application, exposer une interface, rattacher une capacité, changer le cycle de vie, ouvrir une vue authored, lancer une analyse d’impact.
- **Qualité** : un résumé local (signaux, complétude) et un lien vers `/control?object=<id>` ; la liste d’anomalies n’est pas rendue dans la fiche.
- **État vide** : « Ce produit n’a pas encore d’application. Ajoutez la première, ou rattachez-en une existante. »

#### 7.2 Page équipe

- **Bandeau** : nom, type de topologie, mission, unité d'organisation (cible, non implémentée).
- **Carte** : produits possédés, applications opérées, interfaces fournies et consommées, dépendances vers d’autres équipes.
- **Sections** : Produits · Applications · Interfaces · Dépendances · Modes d’interaction (source → cible, cible pairwise) · Charge & criticité.
- **Signal** : une équipe qui possède trop de produits critiques ou trop d’applications partagées est un signal de charge cognitive, pas une faute.

#### 7.3 Page value stream

- **Bandeau** : nom, client, proposition de valeur, équipe propriétaire.
- **Carte L1** : étapes de gauche à droite, produits contributeurs, capacités habilitantes, interfaces critiques, applications de support.
- **Sections** : Étapes · Produits · Capacités · Couverture capacitaire (résumé) · Interfaces critiques · Processus BPMN · Indicateurs · Initiatives.
- **Couverture** : la fiche affiche un résumé (`capacités · couvertes · écarts · partagées`) et un lien vers `/analysis?vs=<id>`. La heatmap complète n’est pas rendue dans la fiche.
- **Action** : ouvrir le processus BPMN d’une étape, ou créer le lien `REALIZES`.

#### 7.4 Page capacité

- **Bandeau** : nom, niveau, maturité, criticité.
- **Carte** : hiérarchie de capacités, produits réalisateurs, applications de support, étapes de value stream habilitées.
- **Deux lectures** : la carte des produits qui réalisent la capacité reste dans la fiche ; la **capability map** hiérarchique complète (décomposition, couverture, maturité, écarts) est une lecture d’analyse dans `/analysis?capability=<id>`. Les deux lectures partagent le même modèle ; aucune ne duplique les objets.
- **Sections** : Décomposition · Couverture (résumé) · Produits · Applications · Value streams · Roadmap. Les écarts détaillés et duplications se lisent dans `/analysis`.
- **Usage** : identifier les capacités sans produit, les duplications d’applications et les investissements à arbitrer, sans transformer la fiche en tableau de bord.

#### 7.5 Page application

- **Bandeau** : nom, type, cycle de vie, criticité, équipe opératrice, produits servis, partagée ou non.
- **Carte L3** : composants, services, interfaces, données, déploiement, consommateurs.
- **Sections** : Vue d’ensemble · Composants · Interfaces · Données (cible V0.5) · Déploiement · Produits servis · Consommateurs · Risques & dette (cible V0.4.1) · Historique.
- **Qualité** : un résumé local et un lien vers `/control?object=<id>` ; la fiche n’affiche pas la liste des anomalies.
- **Notations** : modèle natif + binding ArchiMate ; UML Component, Class pour le détail. UML Sequence est une cible V0.5, pas une notation livrée en v0.4.

#### 7.6 Page infrastructure

- **Bandeau** : nom, type, environnement, géographie, équipe, cycle de vie, criticité.
- **Carte L4** : nœuds, réseaux, environnements, applications déployées, interfaces techniques.
- **Sections** : Nœuds · Applications déployées · Interfaces techniques · Résilience · Obsolescence · Coûts · Incidents.
- **Usage** : répondre à « qu’est-ce qui tourne où ? », « qui dépend de ce nœud ? », « qu’est-ce qui est obsolète ? ».

#### 7.7 Page interface

La page interface existante est conservée et enrichie :

- fournisseur et consommateurs **objets** (produit, application, composant, nœud), et non seulement des domaines ;
- niveau, catégorie (alias dérivé du niveau), type, exposition, criticité, classification de données ;
- versions, calendrier, contrat, consommateurs par version, impact, historique ;
- lien vers le produit qui expose l’interface et vers les applications qui la consomment.

#### 7.8 Séparation des contrôles qualité et de l’analyse

Le contrôle qualité et l’analyse de couverture ne sont **pas des couches permanentes** sur
les pages d’architecture. Ils se lisent à quatre moments distincts :

| Mode | Surface | Contenu | Interdit |
|---|---|---|---|
| **Créer / modifier** | Atelier, formulaires | Validation inline, erreurs bloquantes, pré-vol avant publication | Listes d’anomalies, KPI, heatmap |
| **Lire / explorer** | Carte, fiches, Explorer | Un signal local discret et un lien | Panneaux de contrôle, tableaux d’anomalies |
| **Contrôler** | `/control` | Anomalies, liens invalides, inventaire, conformité du métamodèle, exports | Couverture capacitaire, analyse de portefeuille |
| **Analyser** | `/analysis` | Couverture capacitaire, maturité, écarts, capacités partagées | Anomalies, validations, liens cassés |

Règles produit :

1. Une page de lecture ne porte **jamais** une liste d’anomalies ou une heatmap de contrôle
   comme contenu principal. Elle peut porter un signal local actionnable.
2. Les **validations bloquantes** restent au point d’action ; un pré-vol de publication
   résume les blocages sans déplacer la correction.
3. `/control` est l’**unique registre** des contrôles de conformité. Les Réglages ne gardent
   que l’administration système (stockage, sauvegarde, réinitialisation).
4. `/analysis` est l’**unique rendu complet** de la couverture capacitaire ; les fiches value
   stream et capacité gardent un résumé et un lien.
5. Chaque signal a une **destination** contextuelle ; aucun compteur orphelin.
6. Les revues conservent leurs constats propres et ne dupliquent pas le contrôle global.
7. Le contrôle est un **mode**, jamais un passage obligé.
8. Une anomalie peut être **acquittée** ou **dérogée**, jamais supprimée. La décision est
   persistée dans le snapshot avec propriétaire, note et date ; elle suit l’export/import.

### 8. Les interfaces, à tous les niveaux

Une interface est un **objet de gouvernance**, pas une arête. Elle existe à trois niveaux :

| Niveau | Frontière | Exemple | Binding possible |
|---|---|---|---|
| **BUSINESS** | Produit (interne ou partenaire) | « Demander un remboursement » | Business Service / Business Interface / Product |
| **APPLICATION** | Application / composant | « Payment API » | Application Service / Application Interface + OpenAPI |
| **INFRASTRUCTURE** | Nœud / réseau / plateforme | « Flux événements orders.v1 » | Technology Service / Technology Interface |

`INFRASTRUCTURE` est le niveau canonique ; la catégorie de compatibilité `TECHNICAL` en est un alias dérivé.

Propriétés obligatoires : fournisseur, niveau, type, exposition, criticité. Une interface **publiée** a au moins une version publiée avec `availableFrom`, `availableUntil` et `publishedAt`. Les consommateurs sont optionnels mais suivis : une interface sans consommateur connu est un signal, pas une erreur.

Règles de lecture :

- **Interface produit** : une interface `exposure=PRODUCT` est visible sur la frontière du produit et sur la carte L2. Elle n’est pas dupliquée depuis l’interface applicative : c’est la même interface, exposée.
- **Interface applicative** : elle existe entre applications ou composants. Elle peut être interne, exposée au produit, ou consommée par un autre produit.
- **Interface d’infrastructure** : elle relie des nœuds entre eux, ou expose une application déployée sur un nœud ; le fournisseur de l’interface reste le `TechnologyNode`, l’application pouvant en être consommatrice. Elle n’est jamais exposée à un partenaire.
- **Consommation** : elle référence une version. Une consommation d’une version expirée est une anomalie visible (`DEPENDENCY_ON_EXPIRED_INTERFACE`, règle `MIG-002`).
- **Agrégation** : une route de carte agrège des consommations ; elle est toujours dépliable vers les interfaces et versions réelles.
- **Contrat** : OpenAPI pour HTTP, AsyncAPI ou autre pour les événements ; aucun faux contrat OpenAPI pour une interface non HTTP.

### 9. ArchiMate, BPMN, UML : la bonne notation au bon niveau

| Niveau | Notation par défaut | Notations de détail | Ce que l’on gagne |
|---|---|---|---|
| **L0 Entreprise** | Natif + ArchiMate (Business ; Strategy si le profil est complété) | — | Value streams, produits, capacités, flux |
| **L1 Portefeuille** | Natif + ArchiMate | — | Produits, plateformes, interfaces produit |
| **L2 Produit** | Natif + ArchiMate (Business + Application) | BPMN pour un processus de produit | Applications, services, ports, interfaces |
| **L3 Application** | Natif + ArchiMate (Application) | UML Component / Class | Composants, services, données, contrats |
| **L4 Infrastructure** | Natif + ArchiMate (Technology) | UML Deployment | Nœuds, réseaux, artefacts, déploiement |

Règles :

- **La carte est une projection native.** ArchiMate est le binding des objets et la notation des vues authored ; la carte ne prétend pas être un diagramme ArchiMate. Elle ne mélange pas les notations au même niveau : elle utilise le modèle natif comme structure, puis ouvre BPMN ou UML dans un panneau ou une vue de détail.
- **BPMN ne se superpose pas à la carte L0/L1.** Il s’ouvre dans un panneau de détail depuis une étape de value stream ou un processus de produit, avec un lien `REALIZES` ou `DESCRIBES`.
- **UML ne se superpose pas à la carte L0/L1.** Il s’ouvre depuis une application, un composant ou une interface, avec un lien `IMPLEMENTS` ou `REALIZES`. UML Sequence est une cible V0.5, pas une notation v0.4.
- **Un objet, plusieurs représentations.** Un composant applicatif et un composant UML restent deux objets distincts reliés par une relation native ; ils ne fusionnent jamais silencieusement.
- **Le métamodèle valide.** Une relation interdite est refusée avant création, même si elle est visuellement pratique.

> **Produit natif et produit ArchiMate.** Le `Product` natif ne remplace pas l'élément ArchiMate `Product`. L'élément ArchiMate porte la composition de services, le contrat et la sémantique de l'offre ; le produit natif porte la propriété (équipe), le cycle de vie, les applications, les interfaces et les capacités. Les deux sont reliés par `REALIZES` ou `REFINES`, jamais fusionnés. Une carte ne montre qu'un produit natif ; une vue authored peut montrer l'élément ArchiMate correspondant.

> **Application native et composant ArchiMate.** Une `Application` native est portée par un ou plusieurs `ApplicationComponent` ArchiMate ; un composant natif correspond à un `ApplicationComponent` (ou à un service exposé). L'application native porte l'équipe opératrice, le cycle de vie, les produits servis et les interfaces ; l'élément ArchiMate porte la structure et les relations. Aucun objet n'est dupliqué : la carte agrège, la vue authored détaille. Le binding explicite est porté par la relation `NATIVE_BINDS_ARCHIMATE` (C-10 §5).

> **Note de profil (écart E-04).** Le profil `archimate:3.2` livré au MVP3 ne contient pas la couche Strategy : `Capability` et `ValueStream` n’y sont pas encore disponibles, alors qu’ils font partie d’ArchiMate 3.2. La cible doit **compléter le profil** avec ces classes officielles avant de présenter les lentilles Valeur/Capacité comme des bindings ArchiMate. En attendant, `Capability` et `ValueStream` existent comme objets **natifs** et sont rendus par le modèle natif : aucune classe n’est inventée, aucune donnée n’est perdue. Voir `technical-specifications-lot3.md` §E-04.

### 10. Le parcours de zoom : de la carte au contrat

Le parcours de référence, démontrable en recette :

1. **J’ouvre `#/map` depuis le portail `/`.** Je vois la carte de l’entreprise : des quartiers (value streams), des bâtiments (produits), des utilités (plateformes), des routes (flux).
2. **Je clique sur le quartier « Commande client ».** La carte zoome en L1 : les produits du value stream, leurs interfaces, les plateformes partagées.
3. **Je clique sur le produit « Paiement ».** La carte zoome en L2 : la frontière du produit, ses ports, ses applications, ses dépendances externes.
4. **Je clique sur le port « Payment API v2 ».** Le panneau interface s’ouvre : fournisseur, consommateurs, versions, contrat, calendrier.
5. **Je clique sur un consommateur « Checkout ».** Si le consommateur est une application, la carte zoome en L3 : les composants de l’application, ses interfaces, ses données, son déploiement. Si c’est un produit, elle zoome en L2 de ce produit, conformément au zoom sémantique.
6. **Je clique sur un nœud « Cluster paiement ».** La carte zoome en L4 : les applications déployées, les interfaces techniques, l’environnement.
7. **Je change de lentille.** « Organisation » colore par équipe et montre les dépendances inter-équipes ; « Temps » montre la migration v1 → v2 ; « Capacité » montre la couverture. La géographie ne bouge pas.
8. **Je demande un impact.** « Que casse la fin de Payment API v1 ? » La carte surligne les consommateurs, les produits impactés, les équipes et les échéances, avec un chemin vers chaque objet.

Aucun écran d’inventaire n’a été ouvert. Le référentiel s’est pourtant enrichi de produits, d’équipes, d’applications, d’interfaces et de liens.

### 11. Migration depuis le modèle MVP3

| Objet MVP3 | Devient | Règle |
|---|---|---|
| `Domain` | Espace de vues | Conteneur interne d’intégrité ; il n’est plus présenté comme un domaine métier. |
| `BusinessDomain` | `BusinessUnit` | Fusionné par identifiant ou par nom ; la business unit reste l’unité d’organisation. |
| `businessDomainIds` | `businessUnitId` | Un produit reçoit sa première ancienne classification s’il n’avait pas déjà de business unit. |
| Page `/library/domains/:id` | `/business-units/:id` | Ancienne route conservée en alias. |
| `ViewIntent` | `ViewIntent` (Atelier) + `MapLens` (Carte) | Aucune fusion ; les deux catalogues sont distincts. |
| Interface `providerDomainId` | `providerObjectId` (+ `businessUnitId?` de classification) | Le fournisseur peut être un produit, une application, un composant ou un nœud ; la business unit ne le remplace pas. |
| Diagramme authored | Vue authored | Inchangé ; il reste éditable dans l’Atelier. |
| Carte | Nouvel objet de projection | Pas de migration de layout ; la carte a ses propres ancres. |

La migration est **guidée et additive** : le produit propose de rattacher un ancien domaine à une équipe et à un produit, mais ne supprime jamais l’objet ni son historique. Un domaine utilisé comme propriétaire reste visible avec l’anomalie `DOMAIN_USED_AS_OWNER` (règle `MIG-001`) ; l’équipe accountable reste requise à la publication.

### 12. Exigences de la cible

Ces exigences complètent FR-001 à FR-054. Elles prévalent en cas de conflit avec l’entrée « Atelier ».

| ID | Exigence |
|---|---|
| FR-055 | Ouvrir `/` sur le **portail Vue d'ensemble**, projection **Value streams** par défaut, et non sur un inventaire, un tableau de bord ou une galerie d’intentions. L’Explorer est sur `#/explore` (vue Produits : `#/products`) et la carte sur `#/map`. |
| FR-056 | Naviguer de l’entreprise au value stream/portefeuille, puis au produit, à l’application et à l’infrastructure par zoom sémantique, avec fil d’Ariane et lien profond. |
| FR-057 | Gérer les **produits** comme objets de premier rang : type, cycle de vie, criticité, équipe accountable, business unit, value streams, capacités. |
| FR-058 | Gérer les **équipes** comme objets de premier rang : topologie, mission, produits possédés, applications opérées, interfaces fournies/consommées. |
| FR-059 | Gérer les **value streams** et leurs étapes, avec produits contributeurs, capacités habilitantes et processus BPMN liés. |
| FR-060 | Gérer les **capacités** comme une hiérarchie stable, avec réalisation par les produits, support par les applications, couverture et écarts ; la couverture se lit dans un périmètre business unit et/ou value stream, sans filtrer la hiérarchie. |
| FR-061 | Gérer les **applications** comme systèmes utilisés par des produits, composés de composants, déployés sur des nœuds ou hébergés par un fournisseur (`SAAS`/`EXTERNAL`). |
| FR-062 | Afficher les **interfaces** à tous les niveaux, avec fournisseur, consommateurs, niveau, type, version, exposition, criticité et état temporel. |
| FR-063 | Proposer des **lentilles** (valeur, capacité, produit, organisation, applicatif, interface, technologie, données, temps, risque) qui changent l’encodage et les filtres sans changer la géographie. |
| FR-064 | Appliquer un **curseur temporel** aux interfaces, aux initiatives datées et aux vues authored. Les produits et applications ont un cycle de vie sans dates ; ils ne sont pas filtrés temporellement en v0.4. |
| FR-065 | Créer et modifier un produit, une équipe, une application, une interface, une étape ou un rattachement de capacité **depuis la carte**, sans modal ni changement de route obligatoire. |
| FR-066 | Fournir une **page produit** centrée sur une carte L2 et un panneau de valeur, capacités, applications, interfaces, données (cible V0.5), risques (cible V0.4.1), équipe et roadmap. |
| FR-067 | Fournir une **page équipe** avec produits, applications, interfaces, dépendances et charge. |
| FR-068 | Fournir une **page value stream** avec étapes, produits, capacités, interfaces critiques, processus BPMN et un **résumé de couverture capacitaire** renvoyant à `/analysis?vs=<id>` ; la heatmap complète n’est pas rendue dans la fiche. |
| FR-069 | Fournir une **page capacité** avec maturité, produits, applications, value streams et roadmap, et un **résumé de couverture** renvoyant à `/analysis?capability=<id>` ; la capability map complète, filtrable par **value stream** sans retirer les capacités non réalisées, vit dans l’espace Analyse. |
| FR-070 | Fournir une **page application** avec composants, interfaces, données (cible V0.5), déploiement, produits servis et consommateurs. |
| FR-071 | Fournir une **page infrastructure** avec nœuds, environnements, réseaux, applications déployées et interfaces techniques. |
| FR-072 | Fournir une **analyse d’impact** traversant produit, application, interface, équipe et infrastructure, avec chemins et effets temporels. |
| FR-073 | Utiliser **ArchiMate** comme binding de métamodèle des objets natifs et comme notation des vues authored, **BPMN** pour le détail des processus et **UML** pour le détail des applications et interfaces ; ne jamais imposer une notation à un niveau où elle n’apporte pas de précision. |
| FR-074 | Garantir la **traçabilité inter-notations** par des relations natives, sans duplication d’objets. |
| FR-075 | Importer produits, applications et interfaces depuis CSV/JSON/OpenAPI et réconcilier sans doublon. La réconciliation utilise un identifiant externe stable (`externalId`) ou les extensions `x-architecture-*` ; un même identifiant met à jour l’objet, il n’en crée pas un second. |
| FR-076 | Exporter une carte (SVG/Markdown) avec niveau, lentille, date, légende et sources. |
| FR-077 | Accompagner le premier lancement par un parcours qui propose d'abord un **premier produit en brouillon**, puis son **équipe responsable**, puis un value stream facultatif — pas un domaine ni une intention. La publication attend PRD-001. |
| FR-078 | Permettre à la recherche et à la palette de commandes de sauter à tout objet et de zoomer au bon niveau. |
| FR-079 | Signaler les anomalies de modèle : produit sans équipe, application sans opérateur, interface sans fournisseur ou version publiée, consommation d’une version expirée, application partagée non exposée comme couplage, capacité sans réalisation, produit sans value stream principal (hors `PLATFORM`), domaine utilisé comme propriétaire (`DOMAIN_USED_AS_OWNER`). |
| FR-080 | Garantir l’accessibilité de la carte : navigation clavier entre niveaux, liste alternative, lecteur d’écran, réduction de mouvement. |
| FR-081 | Capturer une carte (périmètre, niveau, lentilles, date, focus) dans une Story ou une Revue, avec sa révision, sans dupliquer les objets. |
| FR-082 | Présenter un **Explorer multi-objets** sur `#/explore` et le **portail Vue d'ensemble** à l’accueil (`#/`) : l’Explorer expose les types navigables (produits, value streams, capacités, applications, interfaces, équipes, business units, infrastructure), une recherche, des facettes propres au type et des vues personnelles. La **vue Produits** (`#/explore?type=product`, alias `#/products`) reproduit le catalogue filtrable par attributs et relations (équipe, business unit, géographie, type, cycle de vie, criticité, value stream, capacité, application, niveau/exposition d’interface, complétude), avec filtres sérialisés dans l’URL. Elle **groupe les produits par business unit** lorsqu’il en existe ; chaque groupe permet de créer un produit dans son unité ou d’ouvrir la gestion de l’unité, et l’en-tête garde une création permanente. |
| FR-083 | Gérer les **business units** comme objet natif facultatif : nom, description, parent, rattachement des produits. Un produit appartient à **au plus une** business unit. La page `#/business-units` expose création, renommage, déplacement, fusion et suppression ; une suppression détache les produits et replace les sous-unités. Une business unit organise le portefeuille ; elle ne crée ni équipe ni value stream. |
| FR-084 | Limiter la navigation principale à trois destinations de lecture : **Vue d'ensemble** (`#/`), **Explorer** (`#/explore`), **Carte** (`#/map`). L'**Atelier** est une surface secondaire ; l'**Organisation** (business units, géographies) est gérée depuis `#/business-units` et `#/sites`. Le **Périmètre** (business unit, géographie) et la **Date de référence** sont deux contrôles distincts. Aucune notion ne cumule **destination principale**, filtre global et page de gestion : un type d’objet est une vue de l’Explorer, pas une destination ; l'Organisation est secondaire, et la business unit est un filtre de périmètre et une fiche. |
| FR-085 | Offrir un **espace personnel** dans l’Explorer : **favoris** (objets épinglés, tous types), **récents** (consultation automatique), **vues sauvegardées** (requête nommée) et **mes responsabilités** (vue dérivée). Ces listes sont locales à l’utilisateur courant, ne sont pas exportées dans le snapshot et changent avec l’utilisateur. Un lien partagé transporte la requête, jamais les préférences ni l’identité. |
| FR-086 | Permettre de rattacher un **utilisateur à une ou plusieurs équipes** (`Team.memberUserIds`), depuis la fiche équipe ou les réglages, et en dériver « Mes responsabilités » : produits dont l’utilisateur est membre de l’équipe accountable ou d’une équipe contributrice, value streams dont son équipe est propriétaire, applications opérées par son équipe, infrastructure fournie par son équipe, équipes dont il est membre. La responsabilité d’architecture reste portée par l’équipe ; l’appartenance ne crée aucune propriété individuelle. |
| FR-087 | Séparer les **contrôles de conformité** (`/control`) de la **lecture d’analyse** (`/analysis`) et des surfaces de conception/lecture. Une page de lecture n’affiche qu’un signal local et un lien (`/control?object=<id>`) ; le Contrôle accepte aussi `?bu=<id>` et `?vs=<id>` pour conserver le périmètre ; les validations bloquantes restent au point d’action ; les Réglages se limitent à l’administration système ; chaque signal possède une destination contextuelle. |
| FR-088 | Permettre de qualifier chaque anomalie de contrôle par une **décision persistée** : `Ouverte`, `Acquittée` ou `Dérogée`, avec propriétaire, note, date et historique des changements. Une dérogation porte une **échéance de revue**, proposée selon un intervalle configurable (90 jours par défaut) et modifiable (planification rapide +30/+90/+180), et est signalée « Dérogation à revoir » lorsqu’elle est passée ; une relance individuelle ou groupée permet de la reporter selon cet intervalle. La décision ne supprime jamais l’anomalie, suit l’export/import du snapshot, s’affiche dans le Contrôle, peut être masquée par filtre, isole les dérogations échues, dispose d’un journal dédié dans l’onglet Décisions (filtrable par code, statut, propriétaire, business unit, équipe, échéance, plages de dates de revue et de création, et ancienneté de mise à jour, triable par code, échéance, statut ou objet, avec compteurs, charge par propriétaire et répartition par business unit/équipe recalculés selon les filtres, et historique des relances, et accessible en vue « dérogations à revoir » via `?overdue=1`), s’exporte en CSV, TSV ou Markdown daté et alimente un badge discret dans le menu secondaire, un bandeau global dismissible et une carte Qualité sur le portail. |
| FR-089 | Exporter la liste courante des **anomalies de contrôle** en CSV, TSV ou Markdown daté, avec code, message, caractère bloquant, complétude, objet, décision, propriétaire, note, échéance et historique. |
| FR-090 | Produire un **rapport qualité consolidé** en Markdown, CSV ou TSV daté : périmètre, synthèse des décisions, répartition par business unit/équipe, journal des décisions (avec historique détaillé en Markdown) et liste des anomalies. |
| FR-091 | Conserver un **historique des exports qualité** (type, fichier, horodatage), l’afficher dans l’onglet Exports, l’exporter en CSV et permettre sa purge. |
| FR-092 | Filtrer les **anomalies de contrôle** par équipe propriétaire de l'objet, en conservant le contexte dans l'URL (`?team=<id>`). |
| FR-093 | Appliquer une **gouvernance des décisions qualité** au niveau du dépôt : rôles `Lecteur`, `Contributeur`, `Approbateur` et `Administrateur` ; le lecteur consulte, le contributeur acquitte ou rouvre, l'approbateur déroge et reporte, l'administrateur gère la politique et les rôles. Une dérogation exige une **échéance de revue valide** et un **propriétaire distinct du valideur** (auto-validation interdite). Chaque changement est daté, signé par son acteur et inscrit dans le **journal d'audit du dépôt**. |
| FR-094 | Rappeler les **revues à venir** selon une fenêtre configurable (7 jours par défaut), en complément des dérogations échues : compteur dans le bandeau global, carte Qualité du portail et liste « revues à venir » dans le journal des décisions. |
| FR-095 | Permettre des **actions groupées** sur une sélection de décisions : acquittement, dérogation et réouverture, avec bilan des lignes appliquées et des refus motivés. |
| FR-096 | Permettre une **politique qualité locale** par équipe ou business unit : surcharge de l'intervalle de revue et de la fenêtre de rappel, résolue par priorité équipe → business unit → politique globale. Les surcharges sont persistées dans le snapshot, administrées depuis les Réglages et auditées. |
| FR-097 | Partager l'**historique des exports qualité** dans le snapshot : type, fichier, horodatage et auteur, visible par tous les utilisateurs, exportable en CSV et purgeable par un administrateur. |
| FR-098 | Offrir un **centre de notifications qualité** persistant : dérogations échues et revues à venir, compteur non lu, panneau consultable, acquittement individuel ou global. La lecture est mémorisée par utilisateur ; une notification n'efface jamais l'anomalie. |
| FR-099 | Proposer des **filtres avancés repliés** dans le journal des décisions : plages de dates de revue, de création et de mise à jour, business unit et équipe, avec compteur de filtres actifs. |
| FR-100 | Exploiter le **journal d'audit qualité** du dépôt : filtres par opération, acteur et plage de dates, compteur d'événements, export CSV daté intégré à l'historique des exports. |
| FR-101 | Filtrer le **centre de notifications** par état de lecture et par type (dérogations échues, revues à venir), le fermer par clic extérieur ou touche Échap, et exposer les messages dans une zone `aria-live`. |
| FR-102 | Clôturer une **revue de dérogation** depuis la file des revues ou l’éditeur de décision : la prochaine échéance est recalculée selon la politique effective de l’objet, l’événement est historisé et audité (`QUALITY_REVIEW`). |
| FR-103 | Exporter le **plan de revue qualité** en CSV daté : code, objet, propriétaire, échéance, statut, valideur, retard et historique, avec enregistrement dans l’historique partagé des exports. |
| FR-104 | Offrir un **pilotage qualité** dans le Contrôle : indicateurs de décisions (sans propriétaire, sans note, dérogations sans échéance, taux de revues échues, âge des ouvertes), tendance sur 8 semaines (créations, acquittements, dérogations, réouvertures, revues) et liens vers le journal filtré. |

> **Statut IA.** Les FR-022 à FR-025 décrivent la cible IA (lecture en langage naturel, analyse d'impact, propositions, ChangeSet). Elles ne sont **pas livrées en v0.4** (D-013) : le mode local reste la référence, et aucun panneau IA génératif n'est requis pour l'acceptation.

#### 12.1 Révision des exigences existantes

| Exigence | Lecture MVP3 | Lecture cible v0.4 |
|---|---|---|
| FR-001 | Créer, modifier, archiver et consulter des domaines. | Créer des produits, équipes, value streams et applications ; le domaine devient un **espace de vues** interne. |
| FR-002 | Affecter un `responsibleDomainId`. | Affecter un `accountableTeamId` et, facultativement, un `businessUnitId`. |
| FR-040 | L’Atelier est le point d’entrée. | Le **portail Vue d'ensemble** est l’accueil (`#/`) ; l’**Explorer** est sur `#/explore` (vue Produits : `#/products`) ; la Carte est la surface de drill-down (`#/map`) ; l’Atelier est la surface d’édition secondaire des vues authored (D-028, D-043, Option B). |
| FR-046 | Démarrer une vue depuis une intention. | La carte se lit par niveau et lentille ; une vue authored garde une intention. |
| FR-048 | Chaque vue a une intention, un **sujet facultatif**, une notation, un cadrage. | La carte a un niveau, un périmètre, des lentilles, une date et des ancres ; la vue authored garde son identité et peut rester une **vue libre**. |
| FR-052 | L’inventaire est secondaire. | Inchangé : la carte n’est pas un inventaire ; le Contrôle reste secondaire. |
| FR-054 | Onboarding Atelier en moins de trois minutes. | Onboarding portail/carte : premier produit et première équipe en moins de trois minutes. |

### 13. Scénarios d’acceptation

```gherkin
Scenario: Ouvrir le portail Vue d'ensemble
  Given un référentiel contenant des value streams, des produits et des équipes
  When l'utilisateur ouvre "/"
  Then le portail Vue d'ensemble s'affiche
  And aucun tableau d'inventaire n'est le contenu principal
  And aucun formulaire de domaine n'est demandé
  And le bandeau expose Vue d'ensemble, Explorer et Carte
  And la projection Value streams est active
```

```gherkin
Scenario: Lire la couverture capacitaire d'un value stream
  Given le value stream "Commande client" a des étapes et des produits contributeurs
  When l'utilisateur ouvre sa fiche
  Then un résumé "Couverture capacitaire" affiche les capacités du périmètre
  And un lien "Analyser la couverture" ouvre "#/analysis?vs=<id>"
  And la heatmap complète n'est pas rendue dans la fiche
```

```gherkin
Scenario: Analyser la capability map par value stream
  Given l'espace Analyse est ouvert
  When l'utilisateur choisit le value stream "Commande client"
  Then la heatmap ne compte que les produits et étapes de ce value stream
  And la hiérarchie des capacités reste complète
  And les capacités non réalisées restent visibles comme écarts
```

```gherkin
Scenario: Séparer contrôle et lecture
  Given une fiche produit, application ou domaine est ouverte
  Then elle n'affiche pas de liste d'anomalies ni de heatmap de contrôle
  And un signal local renvoie vers "/control" avec le contexte
  And les validations bloquantes restent dans le formulaire ou le pré-vol de publication
```

```gherkin
Scenario: Qualifier une anomalie de contrôle
  Given une anomalie ouverte dans le Contrôle
  When l'utilisateur choisit le statut "Acquittée"
  Then l'anomalie reste listée avec le statut "Acquittée", son propriétaire et sa date
  And le compteur des anomalies acquittées augmente
  And le snapshot exporté puis réimporté conserve la décision
```

```gherkin
Scenario: Ouvrir la carte de l'entreprise
  Given un référentiel contenant des value streams, des produits et des équipes
  When l'utilisateur ouvre "#/map"
  Then la Carte de l'entreprise s'affiche
  And la lentille primaire est VALEUR à L0/L1
  And aucun tableau d'inventaire n'est le contenu principal
  And aucun formulaire de domaine n'est demandé
```

```gherkin
Scenario: Zoomer de l'entreprise à l'infrastructure
  Given la carte est ouverte au niveau ENTERPRISE
  When l'utilisateur clique sur "Commande client", puis "Paiement", puis "Payment Service", puis "Cluster paiement"
  Then le fil d'Ariane affiche les cinq niveaux
  And chaque niveau montre uniquement les objets de son niveau
  And le retour au niveau précédent conserve le cadrage
```

```gherkin
Scenario: Lire les interfaces d'un produit
  Given le produit "Paiement" expose "Payment API v2"
  And l'application "Checkout" consomme "Payment API v2"
  When l'utilisateur ouvre la carte L2 du produit
  Then "Payment API v2" apparaît comme port sur la frontière
  And la route vers "Checkout" est visible
  And le clic sur la route liste l'interface, sa version et son consommateur
```

```gherkin
Scenario: Changer de lentille sans perdre la géographie
  Given la carte L1 du value stream "Commande client"
  When l'utilisateur passe de la lentille PRODUIT à la lentille ORGANISATION
  Then les produits sont colorés par équipe
  And aucun produit n'a changé de position
```

```gherkin
Scenario: Créer un produit depuis la carte
  Given la carte L1 d'un value stream
  When l'utilisateur choisit "Nouveau produit"
  And nomme le produit, choisit son type et crée ou rattache son équipe
  Then le produit apparaît sur la carte
  And aucun formulaire modal n'a été ouvert
  And la route n'a pas changé
  And si l'équipe est absente, le produit reste en brouillon et sa publication est bloquée par PRD-001
```

```gherkin
Scenario: Ouvrir un processus BPMN depuis une étape de value stream
  Given l'étape "Encaisser" est réalisée par un processus BPMN
  When l'utilisateur ouvre l'étape
  Then le processus BPMN s'ouvre dans une vue de détail
  And le lien REALIZES est conservé
  And aucun objet BPMN n'est dupliqué
```

```gherkin
Scenario: Ouvrir un composant UML depuis une application
  Given l'application "Payment Service" a un composant applicatif "Ledger"
  And ce composant est implémenté par un composant UML
  When l'utilisateur ouvre le composant
  Then le composant UML s'ouvre dans une vue de détail
  And le lien IMPLEMENTS est conservé
```

```gherkin
Scenario: Analyser l'impact d'une fin de version
  Given "Payment API v1" est consommée par "Checkout"
  And "Payment API v1" expire le 30 juin 2027
  When l'utilisateur demande l'impact au 1er juillet 2027
  Then "Checkout" est signalée comme impactée
  And le produit "Paiement" et l'équipe qui opère "Checkout" sont cités
  And chaque impact possède un lien vers l'objet source
```

```gherkin
Scenario: Migrer un domaine legacy
  Given un domaine "Paiements" possède des éléments dans le référentiel MVP3
  When la migration est lancée
  Then le domaine legacy devient un espace de vues
  And les anciens domaines métier sont fusionnés dans les business units
  And l'utilisateur peut rattacher un produit à une business unit
  And un domaine utilisé comme propriétaire porte l'anomalie DOMAIN_USED_AS_OWNER
  And aucun objet ni historique n'est supprimé
  And l'ancienne route reste résolvable
```

### 14. Trajectoire

| Vague | Contenu | Critère de sortie |
|---|---|---|
| **V0.4.0 — Socle produit et carte** | Ontologie Product/Team/ValueStream/Capability/Application/Interface/BusinessUnit/Site ; carte L0–L2 ; pages produit, équipe, value stream, interface ; lentille interface ; création inline ; import CSV/JSON/OpenAPI ; onboarding premier produit. | Un utilisateur ouvre `/`, voit le portail, ouvre `#/map`, zoome jusqu'à une interface et crée un produit brouillon sans formulaire. |
| **V0.4.1 — Profondeur et dimensions** | L3–L4 ; page application et infrastructure ; lentilles capacité, organisation, temps ; analyse d'impact ; export de carte ; lentille risque (après livraison de l'objet `Risk`). | Le parcours entreprise → infrastructure est complet et l'impact d'une version est démontrable. |
| **V0.5 — Détail et récit** | BPMN depuis les étapes ; UML depuis les applications (Sequence inclus) ; Stories et Revues ancrées sur la carte ; lentilles données et coût (après livraison de `DataObject`) ; collaboration. | Une Story traverse carte, BPMN et UML sans dupliquer les objets. |
| **Différé** | Découverte automatique, synchronisation CMDB, BPMN exécutable, UML complet, RBAC/ABAC, portail externe. | Décision ultérieure. |

### 15. Risques et arbitrages

| Risque | Mitigation |
|---|---|
| **La carte devient un bel inventaire.** | Projection générée, clic profond, édition inline, aucune table comme contenu principal. |
| **Produit et application se confondent.** | `PRD-005` et `PRD-020` : le produit utilise, ne possède pas ; l'application partagée est un signal. |
| **Le modèle devient trop lourd.** | Trois niveaux de produit, cinq niveaux de carte, profondeur de capacité arrêtée à la décision. |
| **La géographie se dégrade.** | Ancres persistées, placement déterministe, lentilles sans re-layout, revue de carte. |
| **La migration casse les liens.** | Migration additive, alias de routes, aucun objet supprimé. |
| **La carte est lente.** | Agrégation, seuils de nœuds, virtualisation (D-020), projection mise en cache. |
| **Les lentilles divergent.** | Un seul graphe, une seule projection, des encodages ; aucune copie de données. |
| **La gouvernance des données produit/équipe n'est pas claire.** | Les propriétaires produit/équipe mettent à jour ; l'architecte arbitre et signale les anomalies. |

**Arbitrages ouverts avant implémentation.**

| Sujet | Options | Recommandation |
|---|---|---|
| Quartier par défaut à L0 | value stream / portefeuille / unité d'organisation (cible) | **Value stream** si l'entreprise pilote par la valeur ; sinon portefeuille ; configurable par instance. L'unité d'organisation n'est pas encore projetée (D-024 §5). |
| Profondeur de la hiérarchie produit | 2 / 3 / 4 niveaux de `Product` | **3 niveaux de `Product`, produit inclus** ; le portefeuille est un regroupement transversal, pas un niveau. |
| Agrégation d'une route | criticité max / volume / nombre d'interfaces | **Criticité max + badge count** ; le volume est une option de la lentille Interface. |
| Propriétaire d'une capacité | équipe / rôle / aucun | **Aucun en v0.4** ; une équipe propriétaire optionnelle est une cible, la capacité reste stable même si l'organisation change. |
| Placement sur la carte | automatique / manuel / hybride | **Hybride** : heuristique déterministe + ancres `pinned` pour les objets importants. |
| Migration des domaines | big bang / guidée | **Guidée et additive** ; aucun objet ni historique supprimé. |

### 16. Références

- The Open Group, *ArchiMate 3.2 Specification* — `Product`, `ValueStream`, `Capability`, couches et relations : <https://publications.opengroup.org/c226>
- Simon Brown, *C4 model* — abstractions et diagrammes hiérarchiques : <https://c4model.com/>
- Matthew Skelton & Manuel Pais, *Team Topologies* — types d'équipes et modes d'interaction : <https://teamtopologies.com/key-concepts>
- The Open Group, *TOGAF Business Capabilities Guide* — capability map et croisement avec les value streams.
- Business Architecture Guild, *Business Architecture Metamodel Guide* — value stream, étapes, capabilities.
- Thoughtworks, *How to create a product operating model* — produit, topologie produit, alignement équipe/produit : <https://www.thoughtworks.com/insights/articles/how-to-create-a-product-operating-model-to-support-product-organization-transformation>
- Product Focus, *Product Taxonomy* — portefeuille, ligne, produit, plateforme.
- Pratiques de catalogue d'API — fournisseur, consommateur, version, cycle de vie : <https://api7.ai/blog/api-catalog-vs-developer-portal>
- Pratiques de « city map » et paysage applicatif — géographie stable, pan/zoom, calques : <https://aplas.com/use-cases/architecture>

## Périmètre fonctionnel du MVP1

Le MVP1 était organisé autour de sept objets métier principaux : **Domain**, **ModelElement**, **Relationship**, **Interface**, **Diagram**, **Story** et **Review**. La notion d’interface est volontairement un objet du référentiel et non une simple forme graphique. La cible v0.4 (D-023, amendée par D-042) ajoute **Product**, **Team**, **ValueStream**, **Capability**, **Application**, **TechnologyNode**, **BusinessUnit**, **Site** et **InterfaceConsumption** ; la business unit reste l’axe d’organisation.

Les exigences ci-dessous sont la **base MVP1**. Les FR-040 à FR-054 formalisent la décision structurante de l’**Atelier de vues** ; elles sont révisées par la section « Cible v0.4 » et par les FR-055 à FR-086. Les **FR-001 à FR-030** couvrent le référentiel, les interfaces, la temporalité, la documentation et l’IA cible ; les **FR-031 à FR-039** couvrent la collaboration temps réel du MVP2. En cas de conflit, la cible v0.4 prévaut.

| ID | Exigence MVP1 |
|---|---|
| FR-001 | Créer, modifier, archiver et consulter des domaines. |
| FR-002 | Affecter à chaque élément, relation, diagramme et interface un `responsibleDomainId`. |
| FR-003 | Créer des éléments ArchiMate, BPMN et UML à partir des métamodèles supportés. |
| FR-004 | Attribuer à chaque objet un identifiant stable global indépendant de son nom et de ses représentations graphiques. |
| FR-005 | Créer plusieurs représentations graphiques du même objet sans dupliquer l’objet. |
| FR-006 | Référencer dans un diagramme de l’espace de vues B un élément ou une interface relevant de l’espace A. |
| FR-007 | Distinguer trois niveaux d’interface : `BUSINESS`, `APPLICATION`, `INFRASTRUCTURE`. La catégorie `TECHNICAL` reste un alias de compatibilité dérivé de `INFRASTRUCTURE`. |
| FR-008 | Publier une version d’interface avec contrat, version, fournisseur, date de disponibilité et date de fin. |
| FR-009 | Déclarer qu’un produit, une application, un composant ou un nœud consomme une interface publiée. |
| FR-010 | Rechercher et filtrer les interfaces par fournisseur, business unit, catégorie, état, consommateur, version et fenêtre temporelle. |
| FR-011 | Afficher les dépendances entrantes et sortantes d’un élément ou d’une interface. |
| FR-012 | Comparer deux versions d’une interface et faire ressortir les changements de contrat. |
| FR-013 | Effectuer une revue des interfaces d’un produit, d’une équipe, d’un value stream ou d’une business unit, avec vues synthétique et détaillée. |
| FR-014 | Ajouter commentaires et observations à une revue sans workflow d’approbation. |
| FR-015 | Passer à tout moment entre les postures conception et lecture d’une même vue, en conservant la vue, le cadrage et la sélection. |
| FR-016 | Documenter tout objet, relation, interface, diagramme et histoire avec Markdown. |
| FR-017 | Créer des liens internes typés vers tout objet du référentiel. |
| FR-018 | Composer une Story à partir de texte, diagrammes, vues, éléments et transitions. |
| FR-019 | Exporter un objet, une business unit, une revue ou une Story sous forme Markdown navigable. |
| FR-020 | Importer un document OpenAPI et créer ou rapprocher les objets correspondants dans le référentiel. |
| FR-021 | Exporter une interface applicative compatible en OpenAPI. |
| FR-022 | Interroger le référentiel en langage naturel et recevoir des réponses contenant les IDs des objets sources. |
| FR-023 | Demander à l’IA une analyse d’impact incluant dépendances et temporalité. |
| FR-024 | Demander à l’IA une proposition de modèle, relation, diagramme, documentation ou Story. |
| FR-025 | Toute proposition IA modifiant le référentiel doit être présentée en aperçu, validée par le moteur déterministe, puis confirmée explicitement par l’utilisateur. |
| FR-026 | Consulter l’historique de chaque objet et comparer deux révisions. |
| FR-027 | Identifier les liens internes cassés à la suite d’un archivage ou d’une évolution. |
| FR-028 | Naviguer d’un élément vers les diagrammes, Stories, interfaces et business units qui l’utilisent. |
| FR-029 | Produire une vue « architecture à la date T » tenant compte des périodes d’effet des interfaces. |
| FR-030 | Effectuer une recherche plein texte sur les noms, descriptions, documentation et contrats. |
| FR-040 | Faire de l’**Atelier de vues** le point d’entrée par défaut du produit (MVP1 historique, révisé par D-028/D-043) : ouvrir l’application place l’utilisateur devant une surface de conception, jamais devant un inventaire. |
| FR-041 | Créer tout objet du référentiel — élément typé, relation, interface, version, espace de vues, groupe, annotation, documentation — directement depuis une vue, sans formulaire préalable obligatoire. |
| FR-042 | Éditer sur place, dans le canevas, le libellé, le type, le propriétaire (équipe accountable ou espace de vues) et les propriétés essentielles d’une forme, sans changer d’écran. |
| FR-043 | Dessiner une relation en tirant d’un nœud vers un autre, avec un choix de types filtré par le métamodèle chargé. |
| FR-044 | Concevoir une interface comme une frontière porteuse de ports, et rendre ses versions et son état temporel lisibles dans la vue. |
| FR-045 | Créer et manipuler des espaces de vues, zones, couloirs, groupes, cadres et annotations comme des objets de la vue, et non comme des réglages cachés. |
| FR-046 | Démarrer une vue depuis une **intention de vue** (contexte, applicatif, processus, déploiement, capacité, migration, revue d’interface) qui prépare notation, zones, palette et règles de disposition. |
| FR-047 | Formaliser progressivement : une forme peut exister à l’état de **croquis** puis recevoir un type de métamodèle, un propriétaire et ses propriétés, la publication restant bloquée tant que la formalisation est incomplète. |
| FR-048 | Donner à chaque vue une identité d’objet : titre, intention, **sujet facultatif** (produit, équipe, capacité, value stream), notation, cadrage et visibilité ; la retrouver dans une bibliothèque de vues. Une vue sans sujet est une **vue libre**. |
| FR-049 | Traiter le temps comme une dimension visuelle de la vue : curseur de date T, états `SCHEDULED` / `ACTIVE` / `EXPIRED` et chevauchements encodés sur les formes et les liens. |
| FR-050 | Garantir l’édition fluide : enregistrement automatique, annulation/rétablissement, palette de commandes et raccourcis clavier, sans bouton « Enregistrer » comme action principale. |
| FR-051 | Publier, partager et exporter une vue (lien stable, cadrage, SVG, Markdown), et l’utiliser comme bloc de Story ou comme pièce de Revue. |
| FR-052 | Reléguer l’inventaire et les indicateurs dans un espace **Contrôle** secondaire : aucun écran de type CMDB ne doit être requis pour créer, modifier ou comprendre une architecture. |
| FR-053 | Offrir la parité clavier de tous les gestes de conception et des états vides qui invitent à une action productive. |
| FR-054 | Accompagner le premier lancement par une vue guidée et des modèles de départ, afin que la première valeur soit produite en moins de trois minutes. |

### L’Atelier de vues : surface d’édition

> **Amendement D-023 (18/11/2026), précisé par D-024 (21/11/2026), D-028 (4/12/2026), D-043 (5/12/2026) puis l’avenant Option B (6/12/2026).** Le point d’entrée du produit est désormais le **portail Vue d'ensemble** (`#/`) ; l’**Explorer** est sur `#/explore` (vue Produits : `#/products`) et la **Carte de l’entreprise** sur `#/map` (voir « Cible v0.4 — Le produit, la carte et le zoom »). L’Atelier reste la **surface d’édition des vues authored** : il n’est plus l’écran d’accueil ni une destination de lecture, mais il conserve les principes de création depuis la vue, de formalisation progressive et de commandes validées. Les paragraphes ci-dessous décrivent cette surface, pas le parcours d’entrée.

**Décision structurante.** L’Atelier n’est ni un tableau de bord, ni un inventaire, ni une liste de domaines : c’est une **surface de conception** (designer de vues). Archifier est un outil d’architecture avant tout, pas une CMDB. L’architecte pense, arbitre et communique en construisant des vues ; le référentiel se remplit comme **conséquence** du geste de conception, jamais comme préalable administratif.

Cette décision ne contredit pas le principe « le référentiel est la source de vérité ». Elle en sépare les plans :

| Plan | Rôle | Conséquence UX |
|---|---|---|
| **Vérité** | Objets, relations, interfaces, versions, historique | Aucune forme graphique ne crée un objet implicite non validé ; aucune suppression de forme ne supprime un objet. |
| **Surface** | L’Atelier, les vues, le cadrage, le récit | C’est l’interface première : on y crée, on y édite, on y comprend, on y publie. |
| **Contrôle** | Inventaires, anomalies, liens invalides, conformité du métamodèle, exports | Espace secondaire, consultatif, jamais passage obligé ; unique registre des contrôles de conformité. |
| **Analyse** | Couverture capacitaire, maturité, écarts, capacités partagées | Espace secondaire de lecture et de décision, distinct du contrôle ; jamais un tableau de bord dans une fiche. |

**Renversement du parcours (révisé par D-023).** Le parcours de référence est :

1. j’ouvre l’**Explorer**, vue **Produits**, et je filtre par équipe, value stream, capacité, application ou complétude ;
2. j’ouvre un produit, ou je passe à la **Carte de l’entreprise** (`/map`) pour zoomer sur un value stream, une application ou une infrastructure ;
3. depuis le niveau courant, je crée ou modifie l’objet, ou j’ouvre une vue authored dans l’Atelier ;
4. le produit **formalise** ces formes en objets du référentiel (type, propriétaire, propriétés) au moment opportun ;
5. je publie, je raconte, je compare, je révise.

Dans l’Atelier, le parcours de création reste : je choisis une intention de vue ou je repars d’une vue existante, je place des formes, je les relie, je les nomme. L’Atelier n’est plus le premier écran ; il est la surface où l’on compose un récit ou un diagramme authored.

**Aucun périmètre préalable (D-026).** Créer une vue ne demande ni domaine, ni périmètre, ni formulaire. Une vue peut porter un **sujet facultatif** — produit, capacité ou value stream qu’elle documente — ou rester une **vue libre**. Le sujet est réel : les fiches objet listent leurs vues authored et l’en-tête de la vue permet de le changer. Une équipe est un propriétaire, pas un sujet. Le propriétaire des objets se décide à la formalisation (`DSG-001`), pas à l’ouverture de l’Atelier. « Périmètre » reste réservé au `scope` de la Carte.

Le parcours explicitement interdit est : « créer un objet dans un formulaire, puis chercher une vue où le poser ». Aucune création ne doit **exiger** de quitter le canevas.

**Ce que l’on conçoit depuis une vue.** Tous les objets sont designables depuis l’Atelier :

| Geste dans la vue | Objet produit ou modifié |
|---|---|
| Déposer une classe depuis la palette | `ModelElement` typé, avec propriétaire (équipe ou espace de vues) |
| Tirer un lien entre deux formes | `Relationship`, type filtré par le métamodèle |
| Dessiner une frontière et poser des ports | `Interface` + rattachement de versions |
| Tracer une bande ou une zone étiquetée | `Domain`, groupe ou couloir, selon l’intention |
| Double-cliquer sur un libellé | `name`, propriété ou documentation Markdown |
| Encadrer une zone et choisir « Cadrer » | cadrage de vue réutilisable par une Story |
| Capturer la vue à une date T | vue temporelle, pièce de Revue ou d’analyse d’impact |
| Publier la vue | vue publiée, lien stable, export SVG/Markdown |

**Formalisation progressive, sans laxisme sémantique.** La fluidité du dessin ne doit pas produire un référentiel faux. Une forme suit un cycle explicite :

```text
Croquis (local, non persisté comme objet)
   │  nommer + choisir un type + un propriétaire
   ▼
Brouillon formalisé (persisté, révisable, non publiable)
   │  compléter les propriétés requises par le profil
   ▼
Objet valide (publiable, référençable, exportable)
```

Les codes `DSG-001..005` et `REV-409` sont définis par **C-08 §2–9** ; la spec
fonctionnelle n’en recopie plus les déclencheurs, messages et tests. Elle retient la règle
produit : une forme non formalisée reste un croquis local, et supprimer une forme ne
supprime jamais l’objet.

**Grammaire visuelle : l’outil doit ressembler à de l’architecture.** L’austérité n’est pas une neutralité : une grille de cartes et de formulaires ne dit rien de l’architecture. La vue doit porter une grammaire spatiale stable, commune à toutes les notations :

- **Bandage par couche** : les couches ArchiMate (Business, Application, Technology, Physique, Motivation, Migration) sont des bandes horizontales, nommées et atténuables.
- **Zones de propriétaire / d’espace de vues** : un espace est un territoire visible et attribuable, pas une colonne de table. Les interfaces se posent sur ses frontières.
- **Ports et frontières** : une interface exposée est un point d’attache sur la frontière d’un espace ; une consommation est un lien qui traverse la frontière.
- **Encodage temporel non chromatique seul** : `ACTIVE` plein, `SCHEDULED` pointillé, `EXPIRED` fantôme barré ; le libellé d’état est toujours présent.
- **Hiérarchie typographique** : nom d’objet, type, propriétaire, état temporel, chacun avec un niveau distinct ; aucune information critique dans une infobulle seule.
- **Densité maîtrisée** : la vue doit rester lisible à 40 formes comme à 500 ; le détail se révèle au zoom sémantique, pas par empilement de panneaux.
- **Mouvement utile** : transitions brèves pour la sélection, le cadrage et l’apparition d’un lien ; `prefers-reduced-motion` respecté ; aucun effet décoratif gratuit.

**L’Atelier n’est pas un outil de dessin libre.** Trois garde-fous empêchent la dérive vers le « PowerPoint d’architecture » :

1. Toute forme est soit un croquis explicitement marqué, soit le rendu d’un objet identifié par un ID stable.
2. Les types de relations proposés sont filtrés par le métamodèle ; une relation interdite est refusée avant création.
3. Réutiliser un objet existant se fait par recherche contextuelle depuis le canevas ; le produit ne crée jamais silencieusement un doublon.

**Postures CONCEPTION et LECTURE (anciennement MODÉLISER / VISUALISER).** Ce ne sont plus deux applications ni deux jeux de routes, mais deux **postures d’une même surface** :

- **Posture conception** : palette ouverte, poignées, ports, inspecteur contextuel, outils de zone et de cadrage.
- **Posture lecture** : chrome réduit, zoom sémantique, navigation par dépendances, curseur temporel, liens vers fiches, Stories et Revues.

La bascule conserve la vue, le cadrage et la sélection. Elle ne change aucun droit : « lecteur » désigne une posture d'affichage, pas un rôle. Un utilisateur qui reçoit un lien de vue arrive directement dans la posture lecture, sans passer par un menu.

**Accueil, bibliothèque et contrôle (révisé par D-023/024/025/028/029/043/045 et l’avenant Option B).** L’accueil est le **portail Vue d'ensemble** (`#/`), ouvert sur les **value streams** ; l’**Explorer** est sur `#/explore` et sa **vue Produits** (`#/products`, alias) propose le catalogue filtrable par attributs et relations. La **Carte de l’entreprise** est servie par `#/map` (`MapQuery::map_default()` : scope et niveau Entreprise, lentille primaire Valeur, produits seuls nœuds à L0). Le **Périmètre** (business unit, géographie) et la **Date de référence** sont deux contrôles distincts, partagés et persistés. Un lien profond explicite restaure son contexte ; l’accueil ne rouvre ni une vue authored ni un cadrage de session. La **Bibliothèque** (produits, équipes, value streams, capacités, applications, vues, interfaces) et le **Contrôle** (inventaires, anomalies, couverture des métamodèles, exports) sont accessibles depuis le menu secondaire, mais aucun des deux n’est un passage obligé. Une fiche d’objet reste disponible et complète : elle est la conséquence d’un clic dans l’Explorer, la carte ou une vue, pas la porte d’entrée du produit.

La page d’une **business unit** est une vue de synthèse utile — produits, interfaces exposées et consommées, dépendances, vues publiées, Stories — mais elle est atteinte depuis le portail, la vue Produits de l’Explorer ou la Bibliothèque, jamais imposée au lancement. La business unit est une unité d’organisation ; elle ne possède pas le produit, dont la responsabilité reste portée par l’équipe accountable.

### Revue d’interfaces

> **Amendement D-023 / D-042 / D-043.** Une revue peut porter sur un **produit**, une **équipe**, un **value stream** ou une **business unit**. `scopeObjectId` désigne le périmètre principal ; le domaine n'est plus un filtre de propriété. Les interfaces affichées sont celles du périmètre, avec fournisseur et consommateurs objets.

Une Review est un objet pérenne :

```text
Review
  id
  title
  scopeObjectId?          // Product | Team | ValueStream | BusinessUnit
  temporalWindow
  filterSnapshot
  createdAt
  createdBy
  status = OPEN | CLOSED
  markdownSummary
```

Une revue d’un périmètre doit pouvoir afficher :

| Vue | Informations |
|---|---|
| Synthèse | nombre d’interfaces actives, futures, expirées, versions en transition, ruptures identifiées |
| Exposées | interfaces dont le périmètre est fournisseur |
| Consommées | interfaces externes référencées par le périmètre |
| Entrantes | dépendances venant d’autres périmètres |
| Sortantes | dépendances vers d’autres périmètres |
| Calendrier | mises en disponibilité, échéances et chevauchements |
| Contrats | versions, changements compatibles ou ruptures |
| Consommateurs | objets et périmètres utilisant chaque version |
| Détail | documentation, contrat OpenAPI éventuel, diagrammes et historique |

Une Review ne vaut pas approbation. Elle enregistre une photographie de filtres, une date et des commentaires ; elle peut être rouverte ou comparée ultérieurement.

## Métamodèle commun, interfaces et temporalité

Le référentiel commun ne doit pas « fusionner » ArchiMate, BPMN et UML. Il contient un noyau agnostique et des **concepts typés par notation**.

```text
RepositoryObject
 ├── ModelElement
 ├── Relationship
 ├── Interface
 ├── Diagram
 ├── Story
 ├── Review
 ├── Domain                 // espace de vues interne
 └── NativeObject
      ├── Product
      ├── Team
      ├── ValueStream
      ├── Capability
      ├── Application
      ├── TechnologyNode
      ├── BusinessUnit
      ├── Site
      ├── Portfolio          // cible
      └── Initiative

ModelElement
 ├── notation = ARCHIMATE | BPMN | UML | NATIVE
 ├── metamodelVersion
 ├── metaclass
 └── semanticProperties
```

Un élément UML `Component`, un élément ArchiMate `ApplicationComponent` et un participant BPMN restent trois objets distincts. Une relation transversale peut les relier, mais ne doit jamais prétendre qu’ils sont équivalents sans une sémantique explicitement déclarée.

Le MVP introduit donc des relations natives de référencement telles que `REFINES`, `IMPLEMENTS`, `REALIZES`, `DESCRIBES`, `EXPOSES`, `CONSUMES` et `TRACE_TO`. Lorsque la relation appartient à une notation normalisée, son type canonique de cette notation est conservé ; lorsqu’elle traverse les notations, elle appartient au métamodèle natif du produit. La relation `NATIVE_BINDS_ARCHIMATE` porte le binding explicite d’un objet natif vers son élément ArchiMate, sans fusion.

Les champs `dataObjectIds`, `riskIds`, `outcomeIds` et `userIds` référencent des `ModelElement` (ArchiMate `BusinessObject`, `DataObject`, `Goal`, `BusinessActor`) ou, à terme, des objets natifs dédiés. `DataObject`, `Risk`, `Outcome` et `User` ne sont pas livrés en v0.4 : les lentilles Données/Risque et les sections correspondantes restent des cibles explicites.

### Sous-ensemble BPMN MVP1

BPMN 2.0.2 contient un ensemble beaucoup plus large que ce qui est nécessaire pour la v0.1 ; prétendre à une conformité BPMN exhaustive serait trompeur. La spécification OMG officielle expose d’ailleurs un métamodèle complet et des artefacts machine-readable normatifs.

Le support MVP1 est volontairement « **BPMN 2.0.2 Core Modeling Subset** » :

| Famille | Support MVP1 |
|---|---|
| Conteneurs | Process, Participant/Pool, Lane, SubProcess, CallActivity |
| Activités | Task, UserTask, ServiceTask, ManualTask, BusinessRuleTask |
| Événements | Start, End, Intermediate Catch/Throw ; message et timer |
| Gateways | Exclusive, Parallel, Inclusive |
| Flux | SequenceFlow, MessageFlow, Association |
| Données | DataObject, DataStore |
| Annotation | TextAnnotation |

Les chorégraphies, conversations, transactions complexes, compensation avancée et sémantique d’exécution sont différées.

### Sous-ensemble UML MVP1

UML 2.5.1 reste une spécification très large, avec métamodèle XMI normatif.

Le support MVP1 vise l’architecture statique :

| Diagramme | Métaclasses principales |
|---|---|
| Component | Component, Interface, Port, Package |
| Class/Data | Class, DataType, Enumeration, Property |
| Deployment | Node, Device, ExecutionEnvironment, Artifact |
| Use Case | Actor, UseCase, System boundary |

Relations supportées : `Association`, `Dependency`, `Usage`, `Realization`, `InterfaceRealization`, `Generalization`, `Composition`, `Aggregation`, `Deployment`.

Les State Machines, Activity Diagrams et Sequence Diagrams complets sont différés. En v0.4, les notations UML livrées sont Component, Class/Data, Deployment et Use Case ; UML Sequence est une cible V0.5.

Pour BPMN comme UML, le moteur doit refuser à la validation toute combinaison de types déclarée non supportée dans le profil MVP1. Le critère n’est donc pas « tout UML fonctionne », mais « tout ce que nous annonçons comme supporté possède un comportement déterministe et testé ».

### Interface comme objet de premier rang

Une interface publiée n’est pas simplement une interface graphique ArchiMate/UML. C’est un objet de gouvernance :

```text
Interface
  id
  logicalInterfaceId
  name
  level            // BUSINESS | APPLICATION | INFRASTRUCTURE
  category         // alias dérivé : BUSINESS | APPLICATION | TECHNICAL
  kind             // API | EVENT | FILE | BATCH | UI | DATABASE | NETWORK | OTHER
  providerObjectId // Product | Application | Component | TechnologyNode — fournisseur unique
  providerProductId? // projection produit si le fournisseur est une application/composant exposé
  exposure         // INTERNAL | PRODUCT | PARTNER | PUBLIC
  criticality
  dataClassification
  contractType
  documentation
  versionIds[]
  notationBindings[]
```

Exemples :

| Niveau | Exemple | Binding possible |
|---|---|---|
| BUSINESS | « Demander remboursement » | Business Service / Business Interface |
| APPLICATION | « Customer API » | Application Service / Application Interface + OpenAPI |
| INFRASTRUCTURE | « Flux événements orders.v1 » | Technology Service / Technology Interface |

`INFRASTRUCTURE` est le niveau canonique ; `TECHNICAL` reste l'alias de compatibilité.

L’association exacte aux concepts ArchiMate doit être contrôlée par le métamodèle officiel effectivement chargé ; la v0.1 ne doit pas supposer que les futurs concepts ArchiMate 4 seront identiques à ceux de 3.2.

### Temps, versions et publication

Il faut distinguer **temps d’enregistrement** et **temps d’effet**.

```text
InterfaceVersion
  id
  interfaceId
  semanticVersion
  revision
  publicationStatus
  createdAt
  createdBy
  publishedAt
  availableFrom
  availableUntil
  breakingChange
  supersedesVersionId?
  contractType?
  contractFormat?
  contractSnapshot?
  contractRaw?
```

`publishedAt` signifie « date à laquelle cette information a été rendue publique dans le référentiel ».

`availableFrom` signifie « date à partir de laquelle le contrat peut être consommé ».

`availableUntil` signifie « instant à partir duquel le contrat n’est plus disponible ».

Les fenêtres sont définies comme des intervalles **semi-ouverts `[availableFrom, availableUntil)`**. Ainsi, une interface qui se termine le 1er janvier à 00:00 n’est plus considérée active à cet instant.

Les règles métier temporelles sont :

| ID | Règle |
|---|---|
| BR-001 | Toute version publiée possède `availableFrom` et `availableUntil`. |
| BR-002 | `availableUntil > availableFrom`. |
| BR-003 | Une date future est autorisée : l’interface est alors `SCHEDULED`. |
| BR-004 | `now < availableFrom` ⇒ `SCHEDULED`. |
| BR-005 | `availableFrom ≤ now < availableUntil` ⇒ `ACTIVE`. |
| BR-006 | `now ≥ availableUntil` ⇒ `EXPIRED`. |
| BR-007 | `DRAFT`, `PUBLISHED` et `WITHDRAWN` sont des statuts éditoriaux distincts du statut temporel. |
| BR-008 | Un changement de contrat publié crée une nouvelle `InterfaceVersion` ; l’historique n’est jamais écrasé. |
| BR-009 | Plusieurs versions peuvent coexister pendant une migration. |
| BR-010 | Une rupture doit être marquée `breakingChange=true` manuellement ou par l’analyse de contrat, puis confirmée par l’utilisateur. |
| BR-011 | L’expiration d’une interface ne supprime pas les relations de consommation : elles deviennent des dépendances vers une version expirée et sont signalées. |
| BR-012 | Une référence d’objet (produit, application, composant, nœud) pointe vers l’ID canonique de l’interface ou de sa version ; elle ne crée jamais une copie. |
| BR-013 | Toute version `PUBLISHED` possède un `publishedAt` ; une version `DRAFT` peut ne pas en avoir. |

Exemple de calendrier :

```text
Customer API v1
publishedAt       2026-09-15
availableFrom     2026-10-01T00:00Z
availableUntil    2027-06-01T00:00Z

Customer API v2
publishedAt       2027-02-15
availableFrom     2027-03-01T00:00Z
availableUntil    2028-03-01T00:00Z
breakingChange    true
supersedes        v1
```

Entre mars et mai 2027, v1 et v2 sont toutes deux actives ; la vue de revue doit rendre cette période de transition immédiatement visible.

## Documentation, navigation et storytelling

Tout objet documentaire utilise Markdown natif.

```text
DocumentationBlock
  id
  ownerObjectId
  markdown
  revision
  createdAt
  createdBy
```

Les liens internes ne doivent pas dépendre du nom ni d’un chemin d’URL instable. La forme canonique est basée sur l’ID :

```text
arch://element/01JABC...
arch://relationship/01JABD...
arch://interface/01JDEF...
arch://version/01JDEG...
arch://diagram/01JGHI...
arch://story/01JKLM...
arch://product/01JNOP...
arch://team/01JNOQ...
arch://value-stream/01JNOR...
arch://stage/01JNOS...
arch://capability/01JNOT...
arch://application/01JNOU...
arch://node/01JNOV...
arch://site/01JNOX...
arch://business-unit/01JNOW...
```

Une carte n'est pas un objet : un lien de carte est une route `#/map?…` (C-06 §4.1), pas un `arch://`. Une Story ou une Revue peut capturer une `MapQuery` et une révision, sans créer d'objet carte.

L’affichage transforme ces URIs en URLs navigables. Si un objet est archivé, le lien reste résolvable vers sa dernière révision. Si la cible a réellement disparu, le lien devient `BROKEN` et est exposé dans le diagnostic documentaire.

L’export Markdown transforme les URIs en liens relatifs :

```text
[Customer API](../interfaces/01JDEF.md)
```

L’export d’un référentiel produit au minimum :

> **Amendement W1b (18/11/2026).** L'arborescence exacte est gelée dans
> `docs/w1b-contract.md` §1.2/§5.2 : `<root>/index.md`, `<id>.md` sans slug,
> `relationships/`, SVG + Mermaid, pas de ZIP. Les pages revue/Story restent des
> extensions W1c.

```text
/index.md
/<id>.md
/relationships/<id>.md
/assets/*
```

Les SVG et vues Mermaid sont générés comme assets ; aucun ZIP n'est produit.

Un fichier Markdown d’interface inclut identité, fournisseur, versions, calendrier, contrat, consommateurs, dépendances et liens vers diagrammes.

Le produit peut proposer **Mermaid en complément** pour les vues simples générées automatiquement, mais Mermaid n’est pas le format source des modèles. Le modèle canonique reste le référentiel ; un diagramme Mermaid n’est qu’un export.

### Storytelling

Une Story est une visite guidée versionnée :

```text
Story
  id
  title
  ownerTeamId?           // équipe propriétaire, facultative
  scopeObjectId?         // produit, capacité, value stream ou business unit
  documentation
  chapters[]
  revision
```

Chaque chapitre contient une séquence de blocs :

```text
StoryBlock =
    MarkdownBlock
  | DiagramBlock
  | MapBlock
  | ViewBlock
  | ElementBlock
  | InterfaceBlock
  | TransitionBlock
```

`MapBlock` capture une `MapQuery` (périmètre, niveau, lentilles, date, focus) et une révision ; il ne duplique ni la géométrie ni les objets. `DiagramBlock` peut définir un cadrage graphique : zoom, éléments mis en avant, éléments atténués et texte contextuel. Cela permet d’utiliser le même diagramme ou la même carte plusieurs fois dans une histoire avec des focales différentes.

Scénario type : **« Comment une commande devient une facture »**.

Le premier chapitre montre un processus BPMN « Traiter commande ». Le lecteur sélectionne la tâche « Calculer tarif », qui pointe vers un élément ArchiMate `ApplicationService`. La transition suivante ouvre la vue applicative montrant le composant `Pricing`, puis met en avant l’interface `Pricing API v2`. Le lecteur suit enfin le lien vers un diagramme UML Component présentant l’interface technique et les composants consommateurs. La dernière étape affiche la fenêtre de disponibilité de v1 et v2 et indique que deux consommateurs utilisent encore v1.

Cette Story fonctionne aussi bien en posture conception qu’en posture lecture. En conception, l’auteur modifie les blocs ; en lecture, l’utilisateur déroule le parcours.

L’export Markdown donne un document navigable avec ancres et liens relatifs entre les fichiers. Une Story ne contient pas de copie des objets : elle référence leurs IDs et, si nécessaire, une révision précise pour préserver le récit historique.

## IA, recherche sémantique et choix MCP / MCP Apps / AG-UI / A2UI

### MCP n’est pas un moteur de recherche

Le point le plus important est de ne pas opposer « MCP » et « vectorisation » comme s’ils accomplissaient la même fonction.

MCP est un **protocole pour exposer à une application IA des ressources, outils et capacités**. La spécification MCP actuelle définit notamment les interactions entre hosts, clients et servers au moyen de JSON-RPC ; la version officielle actuelle au moment de cette recherche est `2026-07-28`.

MCP ne définit ni moteur de graphes, ni index plein texte, ni base vectorielle. Il peut exposer un outil `search_repository`, mais la façon dont cet outil recherche réellement appartient à l’application.

La recommandation MVP1 est donc :

```text
LLM
 │
 ├── Repository tools
 │      ├── structuredQuery(...)
 │      ├── searchText(...)
 │      ├── traverseGraph(...)
 │      ├── getElement(...)
 │      ├── getInterfaceAtDate(...)
 │      └── proposeChanges(...)
 │
 └── Retrieval
        ├── PostgreSQL / données structurées     SOURCE DE VÉRITÉ
        ├── index full-text                      recherche lexicale
        └── embeddings/pgvector                  recherche sémantique secondaire
```

**Décision : utiliser les deux concepts, mais pas au même niveau.** MCP peut être le protocole standardisé d’exposition des capacités IA ; l’index sémantique complète la recherche mais ne remplace jamais les requêtes déterministes.

Pour MVP1, il n’est pas nécessaire de déployer une base vectorielle séparée. Si PostgreSQL est retenu, un index vectoriel embarqué peut suffire. Les embeddings portent en priorité sur noms, descriptions Markdown, documentation d’interfaces, Stories et descriptions de diagrammes.

Une question telle que :

> « Quelles applications dépendront d’une interface de Paiements expirant avant juin 2027 ? »

ne doit **pas** être résolue par similarité vectorielle. Le LLM doit produire un appel structuré portant sur `providerObjectId`, `availableUntil` et les relations de consommation.

En revanche :

> « Où parle-t-on du contrôle de solvabilité client ? »

peut utilement faire l’objet d’une recherche hybride lexical + embeddings, puis d’une résolution des résultats vers les IDs canoniques.

Chaque réponse IA doit afficher ses objets sources :

```text
Pricing API v1      [interface:01J...]
Order Service       [element:01K...]
Billing product     [product:01L...]
```

L’absence de source résolue doit être explicite.

### Flux de modification par IA

```text
Demande utilisateur
       ↓
LLM
       ↓
Tools de lecture du référentiel
       ↓
Proposition ChangeSet JSON
       ↓
VALIDATEUR DÉTERMINISTE
       ↓
Preview / diff
       ↓
Confirmation utilisateur
       ↓
Transaction
       ↓
Nouvelle révision + audit
```

Le LLM ne reçoit pas le droit de faire des modifications silencieuses.

Un `ChangeSet` ressemble à :

```json
{
  "operations": [
    {
      "op": "createRelationship",
      "sourceId": "01ABC",
      "targetId": "01DEF",
      "type": "REALIZATION"
    }
  ],
  "reason": "Proposition issue de la demande utilisateur"
}
```

Le backend contrôle métamodèle, cardinalités, dates, existence des IDs et concurrence de version avant toute écriture.

### MCP Apps, AG-UI et A2UI

Il n’y a pas besoin de cumuler ces trois technologies.

**MCP Apps** est depuis le 26 janvier 2026 une extension officielle stable de MCP destinée à permettre à un serveur MCP de fournir une UI HTML interactive à afficher dans un host MCP. L’extension utilise notamment des ressources `ui://`, un affichage sandboxé et une communication host/UI.

Ce mécanisme devient intéressant si l’on veut demain faire apparaître une mini-vue d’architecture, un formulaire ou une revue directement **dans un client MCP externe**. Ce n’est pas le besoin fondamental de l’application web elle-même.

**AG-UI 1.0**, publié comme version stable en septembre 2026, standardise plutôt le flux bidirectionnel entre un backend agentique et une application utilisateur : messages streamés, appels d’outils, état partagé et événements associés.

**A2UI 1.0** est un protocole de description d’interfaces générées par agent au moyen de structures JSON et de renderers natifs. La version 1.0 a été annoncée le 11 novembre 2026, six jours avant la date de cette étude.

La décision v0.1 recommandée est donc :

| Technologie | v0.4 | Justification |
|---|---|---|
| MCP core | **Cible, non livré** | interface stable entre LLM et capacités du référentiel |
| MCP Apps | Non | utile surtout pour embarquer l’UI dans un host MCP |
| AG-UI | Optionnel | pertinent si l’on veut standardiser immédiatement le streaming agent ↔ UI |
| A2UI | Non | l’éditeur d’architecture doit rester une UI déterministe, pas une UI générée dynamiquement |
| Embeddings | **Cible, absents** | amélioration de recherche sémantique, pas source de vérité |
| UI web native | **Oui** | canvas, revue, navigation et édition nécessitent un contrôle précis |

Il faut aussi noter la maturité relative : MCP Apps possède déjà une spécification stable depuis janvier 2026 et AG-UI une 1.0 stable depuis septembre ; A2UI 1.0 vient tout juste d’être publié. Dire que ce dernier est « stable » au sens de sa spécification est exact ; en déduire qu’il dispose déjà du même recul opérationnel serait prématuré. Cette dernière appréciation est une **inférence d’architecture**, pas une affirmation de la norme.

## Architecture technique, stockage, API et OpenAPI

L’architecture recommandée reste volontairement compacte :

```text
┌──────────────────────────────────────────────────────────────────────┐
│                           Web Application                            │
│  Carte | Produit | Équipe | Value stream | Application | Interface   │
│  Atelier de vues | Bibliothèque | Contrôle | Story | AI              │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ HTTPS
┌───────────────────────────────▼──────────────────────────────────────┐
│                           Application API                            │
│ Map projection │ Repository │ Modeling │ Docs │ Review               │
│ Temporal │ Search │ OpenAPI │ AI Gateway                              │
└───────────────┬───────────────────────────────┬──────────────────────┘
                │                               │
        ┌───────▼───────┐               ┌───────▼─────────┐
        │  PostgreSQL   │               │ AI Orchestrator │
        │  + FTS        │               │ + MCP façade    │
        │  + vector     │               └─────────────────┘
        └───────────────┘
```

> **Portée de cette architecture.** Le schéma ci-dessus est la **cible serveur** (API HTTP, PostgreSQL, orchestrateur IA). L'implémentation v0.4 est un **front statique WASM + IndexedDB**, sans API ni PostgreSQL (D-011, D-016, addendum lot 1) ; l'IA générative n'est pas livrée (D-013). Les sections API/PostgreSQL décrivent donc la cible de déploiement, pas le mode local d'exécution.

Un moteur de graphes dédié n’est pas nécessaire. Les relations sont représentables en SQL avec tables d’arêtes et index adaptés. Un CTE récursif suffit pour les parcours d’impact bornés ; la projection de carte est une agrégation calculée, mise en cache par révision. Une base graphe spécialisée pourra être envisagée si les volumes ou requêtes multi-hop deviennent dominants.

### Modèle physique minimal

Le schéma MVP1 ci-dessous est conservé. La cible v0.4 ajoute les tables de l’ontologie produit et de la projection de carte ; aucune table existante n’est supprimée.

| Table | Clés essentielles |
|---|---|
| `business_units` | `id`, `name`, `description`, `parent_id`, `revision` |
| `sites` | `id`, `name`, `kind`, `parent_site_id`, `revision` |
| `business_unit_sites` | `business_unit_id`, `site_id` |
| `domains` | `id`, `name`, `description`, `revision` — **legacy lecture seule**, espace de vues interne |
| `objects` | `id`, `object_type`, `responsible_domain_id` (legacy), `business_unit_id`, `accountable_team_id`, `current_revision_id` |
| `object_revisions` | `id`, `object_id`, `revision_no`, `payload`, `created_at`, `created_by` |
| `model_elements` | `object_id`, `notation`, `metamodel_version`, `metaclass` |
| `relationships` | `object_id`, `source_id`, `target_id`, `relation_type`, `notation` |
| `interfaces` | `object_id`, `logical_interface_key`, `level`, `category`, `kind`, `provider_object_id`, `provider_product_id`, `exposure`, `data_classification` |
| `interface_versions` | `id`, `interface_id`, `semver`, `available_from`, `available_until`, `published_at`, `contract`, `contract_format`, `contract_raw` |
| `interface_consumers` | `interface_version_id`, `consumer_object_id`, `criticality` |
| `diagrams` | `object_id`, `notation`, `layout` |
| `diagram_nodes` | `diagram_id`, `element_id`, `geometry`, `style_override` |
| `diagram_edges` | `diagram_id`, `relationship_id`, `geometry` |
| `stories` | `object_id`, `story_structure` |
| `reviews` | `object_id`, `filter_snapshot`, `temporal_window` |
| `comments` | `id`, `target_id`, `author_id`, `markdown`, `created_at` |
| `links` | `source_id`, `target_uri`, `link_type`, `status` |
| `embeddings` | `object_id`, `revision_id`, `chunk_id`, `vector`, `text_hash` |
| `audit_events` | `id`, `actor_id`, `operation`, `object_id`, `before_revision`, `after_revision` |

Extension cible v0.4 (détail dans C-10) :

| Table | Clés essentielles |
|---|---|
| `products` | `id`, `name`, `kind`, `lifecycle`, `criticality`, `parent_product_id`, `business_unit_id`, `accountable_team_id` |
| `teams` | `id`, `name`, `topology`, `mission`, `org_unit_id` |
| `value_streams` | `id`, `name`, `customer_object_id`, `owner_team_id` |
| `value_stream_stages` | `id`, `value_stream_id`, `order`, `name`, `value_item` |
| `capabilities` | `id`, `name`, `parent_id`, `level`, `maturity`, `criticality` |
| `applications` | `id`, `name`, `kind`, `lifecycle`, `criticality`, `operating_team_id` |
| `application_components` | `id`, `application_id`, `name`, `kind` |
| `technology_nodes` | `id`, `name`, `kind`, `environment`, `site_id`, `parent_node_id`, `provider_team_id` |
| `product_applications` | `product_id`, `application_id` |
| `product_capabilities` | `product_id`, `capability_id` |
| `product_stages` | `product_id`, `stage_id`, `value_item` |
| `capability_stages` | `capability_id`, `stage_id` |
| `portfolios` | `id`, `name`, `kind`, `parent_portfolio_id` |
| `team_interactions` | `id`, `source_team_id`, `target_team_id`, `mode` |
| `initiatives` | `id`, `name`, `kind`, `start`, `end` |
| `map_anchors` | `object_id`, `level`, `district_id`, `x`, `y`, `pinned`, `revision` |

> Les tables legacy `business_domains` et `object_business_domains` restent lisibles pour la migration (D-031) mais ne sont plus alimentées : la cible écrit `business_units` et `products.business_unit_id`.

> `teams.org_unit_id` référence une unité d’organisation (`BusinessActor` ArchiMate). Ce
> n’est ni un objet natif `OrganizationUnit` ni un quartier de carte dans la première
> tranche : la dimension société/groupe reste une cible (D-024 §5).

Les IDs doivent être des identifiants opaques stables, par exemple UUIDv7 ou ULID. Le choix exact est une décision d’implémentation ; la propriété requise est l’indépendance vis-à-vis du nom, de la notation, du produit et du propriétaire.

La concurrence MVP1 utilise un **optimistic lock** :

```http
PUT /api/elements/{id}
If-Match: "rev-17"
```

Une révision concurrente produit `409 Conflict`, avec possibilité de comparer les versions.

### API fonctionnelle

Exemples d’endpoints :

```text
GET    /api/business-units
GET    /api/business-units/{id}/interfaces
GET    /api/business-units/{id}/dependencies
GET    /api/sites

GET    /api/elements/{id}
POST   /api/elements
PUT    /api/elements/{id}

GET    /api/interfaces
POST   /api/interfaces
POST   /api/interfaces/{id}/versions
POST   /api/interfaces/{id}/versions/{version}/publish

GET    /api/interfaces/{id}/impact
GET    /api/interfaces/{id}/timeline
GET    /api/interfaces/{id}/consumers

POST   /api/reviews
GET    /api/reviews/{id}

POST   /api/stories
GET    /api/stories/{id}

GET    /api/search
POST   /api/query/natural-language
POST   /api/ai/proposals
POST   /api/changesets/{id}/validate
POST   /api/changesets/{id}/apply

POST   /api/import/openapi
GET    /api/export/openapi/{interfaceVersionId}
GET    /api/export/markdown/{objectId}
```

Cible v0.4 (les endpoints existants restent ; `/api/domains` et `/api/business-domains` sont des alias legacy de `/api/business-units`) :

```text
GET    /api/map?scope=…&level=…&lens=…&date=…&focus=…
GET    /api/products
POST   /api/products
GET    /api/products/{id}
PUT    /api/products/{id}
GET    /api/products/{id}/applications
GET    /api/products/{id}/interfaces
GET    /api/products/{id}/capabilities

GET    /api/teams
GET    /api/teams/{id}
GET    /api/teams/{id}/interfaces
GET    /api/teams/{id}/dependencies

GET    /api/value-streams
GET    /api/value-streams/{id}
GET    /api/value-streams/{id}/stages
GET    /api/capabilities
GET    /api/capabilities/{id}

GET    /api/applications
GET    /api/applications/{id}
GET    /api/applications/{id}/components
GET    /api/applications/{id}/deployment
GET    /api/infrastructure/{id}

GET    /api/interfaces/{id}/consumers
POST   /api/interfaces/{id}/consumptions
GET    /api/impact?object=…&date=…
GET    /api/business-units
GET    /api/business-units/{id}
GET    /api/sites
GET    /api/sites/{id}
POST   /api/import/inventory
GET    /api/export/map?scope=…&level=…&lens=…&format=svg|md
```

> Les endpoints `/api/query/natural-language`, `/api/ai/proposals` et `/api/changesets/*`
> appartiennent à la cible IA (D-013) et ne sont pas exposés par l'application locale v0.4.

### Import/export OpenAPI

OpenAPI définit une description standard et indépendante des langages pour les API HTTP. La branche officielle actuelle contient les familles 3.0, 3.1 et 3.2 ; la version 3.2.1 est datée du 10 septembre 2026.

Le MVP1 doit lire :

```text
OpenAPI 3.0.x
OpenAPI 3.1.x
OpenAPI 3.2.x
```

L’import réalise le mapping suivant :

| OpenAPI | Référentiel |
|---|---|
| `info.title` | nom de l’interface |
| `info.version` | `InterfaceVersion.semanticVersion` |
| `servers` | endpoints du contrat |
| `paths` | ressources/opérations |
| `operationId` | identifiant fonctionnel d’opération |
| `parameters` | paramètres de contrat |
| `requestBody` | contrat d’entrée |
| `responses` | contrats de sortie |
| `components.schemas` | objets de données associés |
| `security` | métadonnées contractuelles de sécurité |

Le moteur doit **conserver le document OpenAPI original** en plus du modèle normalisé. Ainsi, les constructions qui ne sont pas comprises par le mapping ne sont pas perdues.

L’idempotence repose sur deux mécanismes : un `sourceFingerprint` calculé sur une représentation canonique du document et des extensions exportables telles que :

```yaml
x-architecture-interface-id: 01JDEF...
x-architecture-version-id: 01JXYZ...
```

Un nouvel import du même document ne crée donc pas une seconde interface.

Si une spécification de même identité change, l’import crée une **proposition de nouvelle version ou de mise à jour** et affiche le diff avant application.

L’export OpenAPI est prévu pour les interfaces de type HTTP seulement. Il ne faut pas fabriquer un faux document OpenAPI pour une interface business ou une interface technique de type messaging.

### Import inventaire CSV/JSON et AsyncAPI

- **CSV/JSON** : un enregistrement par objet, avec `externalId` (ou `id`), `type`, `name`, et les champs de l’objet. La réconciliation se fait sur `externalId` ; un enregistrement existant est mis à jour, jamais dupliqué. Un fichier sans `externalId` est importé en création et reçoit un ID interne stable.
- **AsyncAPI** : les versions 2.x et 3.x sont lues pour les interfaces `EVENT` ; le document brut est conservé comme pour OpenAPI. Aucun document OpenAPI n’est fabriqué pour un canal AsyncAPI.
- **OpenAPI** : la réconciliation se fait par `sourceFingerprint` et par les extensions `x-architecture-interface-id` / `x-architecture-version-id`.

## Collaboration temps réel (MVP2)

La version locale (v0.4) est mono-utilisateur de fait : la persistance locale ne partage rien. Le MVP2
introduit l’édition simultanée **sans rendre un serveur obligatoire**. La synchronisation
commence entre onglets et fenêtres d’un même navigateur ; un relais réseau est branché
plus tard sur le même contrat, sans changer les documents ni les écrans.

### Deux plans, deux sémantiques

| Plan | Objets | Sémantique | En cas de conflit |
|---|---|---|---|
| **Gouvernance** | produits, équipes, applications, interfaces, versions, contrats, statuts de revue, ChangeSets | écriture unique, verrou optimiste par révision | `409`, dialogue recharger / comparer / forcer. Jamais de fusion automatique |
| **Collaboration** | documentation Markdown, layout de diagramme, blocs de Story, commentaires, présence | CRDT, convergence automatique | fusion déterministe, sans dialogue |

Cette séparation est structurante : un contrat d’interface ne se fusionne pas comme un
paragraphe. Une version publiée reste protégée par une confirmation humaine ; un texte ou
une position de nœud se réconcilie tout seul.

### Exigences

| ID | Exigence MVP2 |
|---|---|
| FR-031 | Afficher la présence : qui est connecté et quel objet est en cours d’édition. |
| FR-032 | Co-éditer la documentation Markdown de tout objet sans perte de frappe ni écrasement. |
| FR-033 | Co-éditer le layout d’un diagramme : déplacements simultanés convergents, sans saut visuel. |
| FR-034 | Co-éditer les blocs de Story et les commentaires, y compris en ajout concurrent. |
| FR-035 | Continuer à travailler hors ligne et fusionner à la reconnexion, sans perte ni duplication. |
| FR-036 | Fonctionner sans serveur : la synchronisation entre onglets d’un même navigateur est le mode nominal du MVP2. |
| FR-037 | Signaler toute fusion qui produit un état non conforme au métamodèle ou aux règles métier, sans rien supprimer automatiquement. |
| FR-038 | Conserver un historique lisible : les rafales d’édition collaborative sont regroupées en révisions, pas une par frappe. |
| FR-039 | Préparer le relais réseau derrière un contrat de transport unique, activable sans modification des écrans. |

### Règles

| ID | Règle |
|---|---|
| CR-001 | Le plan de gouvernance ne transite jamais par le CRDT. |
| CR-002 | Une édition collaborative ne peut pas publier une version d’interface ni clore une revue. |
| CR-003 | Une fusion ne supprime jamais un objet : au pire elle le signale comme non conforme. |
| CR-004 | La présence est éphémère et n’est jamais persistée dans le référentiel. |
| CR-005 | Deux éditions du même champ convergent vers une valeur unique et reproductible. |
| CR-006 | L’état fusionné est identique quel que soit l’ordre d’arrivée des opérations. |
| CR-007 | Un client hors ligne peut produire un état divergent localement, mais il ne peut pas le présenter comme publié. |

### Scénarios d’acceptation

```gherkin
Scenario: Deux fenêtres éditent la même documentation
  Given la documentation de "Payment API" est ouverte dans deux fenêtres
  When chaque fenêtre ajoute un paragraphe distinct
  Then les deux paragraphes sont présents dans les deux fenêtres
  And aucune frappe n'a été perdue

Scenario: Déplacement concurrent d'un nœud
  Given deux fenêtres déplacent le même nœud du diagramme "Paiements — applicatif"
  When les deux déplacements sont synchronisés
  Then les deux fenêtres affichent la même position finale
  And le nœud n'a pas été dupliqué

Scenario: Travail hors ligne puis fusion
  Given une fenêtre est hors ligne depuis plusieurs minutes
  And elle a modifié trois blocs de la Story
  When elle se reconnecte
  Then ses modifications sont fusionnées sans perte
  And l'historique ne contient qu'une révision regroupée

Scenario: Fusion non conforme signalée
  Given deux fenêtres créent simultanément des relations incompatibles entre les mêmes objets
  When la fusion est appliquée
  Then une anomalie "MERGE_VIOLATION" est affichée
  And aucune relation n'est supprimée automatiquement

Scenario: Présence
  Given deux fenêtres sont ouvertes sur le même produit
  When l'une ouvre la documentation d'un élément
  Then l'autre affiche qui édite cet élément
  And la présence disparaît à la fermeture de la fenêtre
```

> **Amendement MVP2 (décision G1 O-04, option A).** Les relations appartiennent au plan
> gouvernance : la seconde écriture concurrente est refusée par le verrou optimiste ou la
> validation de métamodèle, et aucune relation n'est supprimée. `MERGE_VIOLATION` est
> réservé aux vues collaboratives fusionnées (layout, Story). Aucune relation ne transite
> par la CRDT (`CR-001`). Le scénario est accepté sous cette lecture.

### Exigences non fonctionnelles complémentaires

| ID | Exigence |
|---|---|
| NFR-015 | Convergence garantie : deux replicas ayant reçu les mêmes opérations produisent le même état. |
| NFR-016 | Fonctionnement hors ligne de bout en bout, sans dégradation de l’édition. |
| NFR-017 | Taille d’une mise à jour collaborative bornée : une frappe ne produit pas un envoi du document complet. |
| NFR-018 | Présence non persistée, non historisée, non exportée. |
| NFR-019 | Latence perceptible nulle en local : la frappe s’affiche avant toute synchronisation. |
| NFR-020 | Le coût de la collaboration ne s'applique qu'aux objets effectivement édités (chargement paresseux). |

## Exigences non fonctionnelles, validation et trajectoire après v0.1

Les exigences non fonctionnelles proposées sont des **décisions de conception du produit**, et non des obligations des normes citées.

| ID | Exigence |
|---|---|
| NFR-001 | Toute modification produit une révision traçable par utilisateur et date. |
| NFR-002 | Aucun historique publié ne peut être altéré silencieusement. |
| NFR-003 | Les validations de métamodèle sont déterministes côté serveur. |
| NFR-004 | Une erreur du LLM ne peut contourner les règles métier ou métamodèle. |
| NFR-005 | Temps p95 d’ouverture d’une fiche objet < 1 s pour le volume cible MVP1. |
| NFR-006 | Recherche p95 < 2 s hors génération LLM. |
| NFR-007 | Navigation interactive d’un diagramme ≤ 500 représentations sans blocage perceptible. |
| NFR-008 | Toutes les dates sont stockées comme instants UTC et rendues selon le fuseau utilisateur. |
| NFR-009 | Les exports Markdown sont reproductibles à révision identique. |
| NFR-010 | Une sauvegarde/restauration doit préserver IDs et historique. |
| NFR-011 | Le backend IA ne reçoit que les données nécessaires à la requête. |
| NFR-012 | Les fournisseurs de modèles IA ne doivent pas être considérés comme source de vérité du référentiel. |
| NFR-013 | Les journaux ne doivent pas contenir de contrats complets ou prompts sensibles par défaut. |
| NFR-014 | Le modèle de données doit permettre l’ajout d’un nouveau métamodèle ArchiMate sans changement d’ID des objets existants. |

Les exigences suivantes mesurent la qualité de l’**Atelier de vues** (FR-040 à FR-054). Elles sont bloquantes : une vue lente, modaliste ou illisible invalide la promesse « outil d’architecture ».

| ID | Exigence |
|---|---|
| NFR-021 | Première forme posée en moins de 5 s après l’ouverture d’une nouvelle vue, sans formation préalable. |
| NFR-022 | Créer un élément typé depuis une vue demande au plus trois gestes (déposer, nommer, choisir le type) et zéro changement d’écran. |
| NFR-023 | Aucune création d’objet ne peut exiger un formulaire modal préalable ; l’inspecteur est contextuel et non bloquant. |
| NFR-024 | Enregistrement automatique au repos ≤ 1 s après la dernière modification ; annulation/rétablissement d’au moins 100 actions. |
| NFR-025 | Pan, zoom et déplacement d’une vue de 500 représentations restent fluides (objectif 60 fps, plancher 30 fps), sans re-render global. |
| NFR-026 | Parité clavier complète des gestes de conception : créer, relier, renommer, déplacer, cadrer, publier. |
| NFR-027 | Chaque écran vide propose une action productive immédiate (modèle, import, exemple) et n’affiche jamais un simple « aucune donnée ». |
| NFR-028 | L’état temporel d’une interface est lisible sans recours à la couleur seule et sans ouverture d’une fiche. |
| NFR-029 | La distinction croquis / brouillon formalisé / objet valide est visible en permanence, sans ambiguïté sur ce qui est publié. |
| NFR-030 | Le temps d’ouverture d’une vue existante est < 1 s pour 200 formes en mode local, et son cadrage est restauré à l’identique. |
| NFR-031 | La carte de l’entreprise affiche un premier rendu utile en < 2,5 s en local, pour 500 nœuds visibles. |
| NFR-032 | Une projection de carte (périmètre, niveau, lentilles, date) est calculée en p95 < 300 ms pour 1 000 produits et 5 000 applications agrégées. |
| NFR-033 | Pan, zoom et changement de lentille restent fluides (objectif 60 fps, plancher 30 fps) sans recalcul de la géographie. |
| NFR-034 | La géographie est stable : un objet conserve son ancre d’une session à l’autre et d’une lentille à l’autre ; changer de lentille ne déplace aucun nœud. |
| NFR-035 | Un lien profond de carte restaure à l’identique le périmètre, le niveau, les lentilles, la date et le focus. |
| NFR-036 | La carte offre une navigation clavier complète entre niveaux et une liste alternative des objets du niveau courant. |

### Critères d’acceptation Gherkin

```gherkin
Scenario: Réutiliser une interface d'un autre produit
  Given le produit "Paiements" a publié l'interface "Payment API"
  And cette interface possède l'id "I-123"
  When un utilisateur du produit "Commande" ajoute cette interface à son diagramme
  Then aucune nouvelle Interface ne doit être créée
  And le noeud du diagramme référence "I-123"
  And le fournisseur affiché reste "Paiements"
```

```gherkin
Scenario: Refuser une période invalide
  Given une interface en brouillon
  When l'utilisateur définit availableFrom à "2027-05-01T00:00Z"
  And availableUntil à "2027-04-01T00:00Z"
  Then la publication est refusée
  And l'erreur référence BR-002
```

```gherkin
Scenario: Afficher une interface future
  Given une interface publiée
  And availableFrom est postérieur à maintenant
  When l'utilisateur consulte la revue du fournisseur
  Then l'interface apparaît avec le statut "SCHEDULED"
  And sa date de début est visible
```

```gherkin
Scenario: Détecter un consommateur d'une version expirée
  Given "Commande" consomme "Customer API v1"
  And "Customer API v1" est expirée
  When la revue du produit "Commande" est ouverte
  Then une anomalie "DEPENDENCY_ON_EXPIRED_INTERFACE" est affichée
  And un lien conduit vers "Customer API v1"
```

```gherkin
Scenario: Rendre une réponse IA vérifiable
  Given la question "Quels systèmes consomment Payment API v1 ?"
  When l'IA répond
  Then chaque système cité possède un identifiant du référentiel
  And la réponse contient l'identifiant de Payment API v1
  And les consommateurs proviennent d'une requête structurée
```

```gherkin
Scenario: Interdire une modification IA silencieuse
  Given une demande "Ajoute la dépendance entre A et B"
  When le LLM produit un ChangeSet valide
  Then le référentiel n'est pas modifié
  Until l'utilisateur confirme explicitement le ChangeSet
```

```gherkin
Scenario: Parcourir une Story
  Given une Story contient un diagramme ArchiMate puis un élément puis un diagramme UML
  When le lecteur suit la transition de l'élément
  Then le second diagramme s'ouvre
  And l'élément lié est mis en évidence
```

```gherkin
Scenario: Réimporter le même OpenAPI
  Given un document OpenAPI a déjà été importé
  When le même document est réimporté
  Then aucune seconde Interface n'est créée
  And le système indique que la source est inchangée
```

```gherkin
Scenario: Créer un élément sans quitter la vue
  Given l'utilisateur ouvre l'Atelier sur une nouvelle vue "Applicatif Paiements"
  When il dépose une forme "Service de paiement" depuis la palette
  And il choisit le type "Application Service" et l'équipe "Paiements"
  Then la forme devient un Brouillon formalisé
  And la vue n'a jamais affiché de formulaire modal
  And aucune route n'a changé
```

```gherkin
Scenario: Refuser une relation interdite au moment du geste
  Given une forme "Acteur" et une forme "Nœud technique" dans la même vue
  When l'utilisateur tire un lien entre les deux
  Then seuls les types de relations autorisés par le métamodèle sont proposés
  And une tentative de forcer un type interdit affiche DSG-002
  And aucun objet Relation n'est créé
```

```gherkin
Scenario: Formaliser un croquis avant publication
  Given une forme non typée dans une vue
  When l'utilisateur tente de publier la vue
  Then la publication est refusée avec DSG-001
  And la forme reste visible et éditable
  And le produit indique précisément le type ou le propriétaire manquant
```

```gherkin
Scenario: Lire la migration de versions dans la vue
  Given une interface "Payment API" avec v1 active et v2 planifiée
  When l'utilisateur place le curseur temporel au 1er août 2027
  Then v2 est rendue active et v1 expirée
  And la période de chevauchement reste signalée
  And chaque état est lisible sans dépendre uniquement de la couleur
```

```gherkin
Scenario: Ouvrir une vue partagée
  Given un lien de vue publiée avec un cadrage
  When un lecteur ouvre ce lien
  Then l'Atelier s'ouvre en posture lecture
  And le cadrage de la vue est appliqué
  And la palette de conception n'est pas affichée
```

### Scénarios de bout en bout à démontrer pour accepter MVP1

La démonstration de recette doit couvrir cinq chaînes complètes. La première est celle qui prouve la nature du produit : elle part d’une vue vide, pas d’un formulaire.

**Chaîne de conception.** Un architecte ouvre l’Atelier, choisit l’intention « Paysage applicatif » et obtient une vue avec bandes et zone. Il dépose trois composants, les relie en 20 secondes, dessine une frontière avec deux ports, nomme les interfaces, formalise les croquis, place le curseur temporel sur la période de migration, publie la vue et partage son lien. Aucun écran d’inventaire n’a été ouvert ; les objets sont pourtant présents dans le référentiel avec leur propriétaire, leur type et leur historique.

**Chaîne business unit et interface.** La business unit Paiements regroupe le produit Paiements, qui crée une vue ArchiMate, publie une `Payment API v1` active du 1er janvier au 30 septembre, et publie v2 à compter du 1er juillet. Le produit Commande réutilise ces objets par ID et déclare sa consommation. La revue du produit Paiements montre simultanément v1, v2, consommateurs et période de migration.

**Chaîne multi-notation.** Un Business Process ArchiMate est raffiné par un Process BPMN. Une activité BPMN est liée à un Application Service ArchiMate. Ce service est réalisé par un Component UML et une interface HTTP. La navigation fonctionne dans les deux directions sans fusion des objets.

**Chaîne documentaire.** Une Story décrit un flux métier, traverse trois diagrammes, cite deux interfaces et exporte un ensemble Markdown navigable dont tous les liens sont relatifs et valides.

**Chaîne IA (cible, non livrée en v0.4).** L’utilisateur demande : « Qu’est-ce qui casse si Payment API v1 disparaît le 1er juillet ? ». Le système résout l’interface par ID, applique la fenêtre temporelle, traverse les relations de consommation et fournit la liste des objets concernés avec liens source. Une demande suivante « propose-moi une vue de cet impact » génère un ChangeSet de diagramme qui reste non appliqué tant que l’utilisateur ne confirme pas.

### Priorité MVP1 et différé

| Capacité | MVP1 v0.1 | Cible v0.4 (D-023) |
|---|---|---|
| **Portail Enterprise Architecture (`#/`)** | Non — l’accueil était le portefeuille | **Oui — accueil commun**, contexte BU/géographie/date, trois projections (D-028/D-043) |
| **Explorer (`#/explore`), vue Produits (`#/products`)** | Non — l’accueil était l’Atelier | **Oui — annuaire multi-objets** et catalogue produit filtrable, vues personnelles (Option B) |
| **Carte de l’entreprise (city map)** | Non — l’accueil était l’Atelier | **Oui — surface de navigation `/map`**, zoom L0→L4, lentilles |
| **Produit, équipe, value stream, capacité** | Non — le domaine servait de pivot | **Oui — objets de premier rang**, propriété et organisation séparées |
| **Atelier de vues (designer)** | **Oui — point d’entrée du produit** | Surface d’édition des vues authored, atteinte depuis le portail, l’Explorer ou la carte |
| Inventaire de type CMDB | Non prioritaire — espace Contrôle | reporting et tableaux de bord |
| Référentiel multi-domaines | Oui | enrichissement ; le domaine devient un **espace de vues** interne |
| Interfaces multi-niveaux | Oui, centrées domaine | **Oui — produit, application, infrastructure**, routes agrégées dépliables |
| Applications et composants | Oui, ArchiMate | **Oui — page application, déploiement, produits servis** |
| Infrastructure | Oui, ArchiMate Technology | **Oui — page infrastructure, nœuds, environnements** |
| ArchiMate | 3.2 réel, cible 4 | migration 4.x officielle |
| BPMN | sous-ensemble | couverture étendue |
| UML | architecture statique | autres diagrammes |
| Interfaces temporelles | Oui | politiques avancées |
| Revue | Oui | workflow formel |
| Documentation Markdown | Oui | templates avancés |
| Storytelling | Oui | présentations enrichies |
| OpenAPI / AsyncAPI | Oui | autres contrats/protocoles |
| Recherche structurée | Oui | enrichissement |
| Full-text | Oui | enrichissement |
| Embeddings | Non en v0.4 ; cible MVP2+ | optimisation RAG |
| MCP | Non en v0.4 ; cible | exposition plus large |
| MCP Apps | Non | option |
| AG-UI | option technique | possible standardisation |
| A2UI | Non | réévaluation |
| RBAC/ABAC | Non | éventuel futur |
| SSO et connecteurs externes | Non | futur |
| Édition collaborative CRDT | Non (MVP1) | **Oui, MVP2** — voir « Collaboration temps réel » |

### Risques et points à arbitrer

Le risque principal n’est pas la confusion entre **référentiel** et **dessin** : c’est de construire un **référentiel sans surface de conception**, c’est-à-dire une CMDB élégante que personne n’a envie d’ouvrir. Un outil d’architecture se juge à la vitesse à laquelle un architecte peut passer d’une intuition à une vue lisible et partageable. Si le canvas est traité comme un accessoire de rendu placé au-dessus d’un catalogue, les besoins de réutilisation, d’impact, d’IA et de temporalité resteront théoriques, car personne n’aura produit de vues.

La bonne formulation est donc : **le portail est le point d’entrée, la carte est la surface de drill-down, le dessin est la surface d’édition, le référentiel est la vérité**. Le portail Vue d'ensemble oriente ; la Carte de l’entreprise donne la big picture et le parcours de zoom ; l’Atelier reste le lieu de création des vues authored ; chaque forme y est reliée à un objet identifié ou explicitement marquée comme croquis ; le métamodèle valide au moment du geste. Ce couplage fort — navigation fluide, création fluide, validation déterministe — est ce qui distingue Archifier d’un outil de dessin et d’une CMDB à la fois.

Le risque secondaire est l’**austérité prise pour de la sobriété**. Une interface dense, sans grammaire spatiale ni hiérarchie visuelle, ne transmet aucune architecture : elle transmet un formulaire. La carte doit avoir une grammaire (quartiers, bâtiments, routes, ports, encodage temporel) dès la cible, sinon le produit sera perçu comme un back-office. Un troisième risque est la **carte décorative** : une belle image qui ne se déplie pas vers les objets réels. Chaque route doit être dépliable, chaque bâtiment doit ouvrir un produit, chaque port doit ouvrir une interface versionnée.

Un autre risque est le coût d’une « conformité totale » simultanée à trois langages. La v0.1 doit au contraire être stricte sur un sous-ensemble annoncé. BPMN 2.0.2 et UML 2.5.1 disposent tous deux de métamodèles normatifs complets ; cela rend techniquement possible une extension ultérieure sans justifier de tout implémenter immédiatement.

Le risque ArchiMate 4 est que l’outil figerait son schéma SQL autour des noms de classes 3.2. La cible 4 est légitime comme exigence produit, mais la seule base normative disponible aujourd’hui reste 3.2 d’après The Open Group.

Le risque IA est qu’un RAG vectoriel seul donnerait de mauvaises garanties sur les questions d’impact, d’état ou de temporalité. À l’inverse, un moteur purement structuré sera médiocre pour retrouver un concept exprimé différemment dans des centaines de pages Markdown. D’où l’architecture hybride : **graphe logique + SQL pour la vérité, full-text pour les termes, embeddings pour la similarité, LLM pour l’orchestration et l’explication**.

Enfin, MCP Apps, AG-UI et A2UI répondent à des problèmes voisins mais distincts. MCP Apps transporte des interfaces interactives via l’écosystème MCP ; AG-UI standardise la conversation et les événements entre agent et application ; A2UI décrit des UI générées par l’agent. Pour le cœur d’un outil de modélisation où sélection, déplacement, relations, historique et validation doivent rester prédictibles, une UI web native est la meilleure base du MVP1.

Les arbitrages qu’il reste réellement à prendre pour transformer cette v0.1 en backlog sont principalement : niveau exact de granularité des concepts ArchiMate 3.2 exposés dans la première palette ; sémantique précise des relations transverses entre notations ; politique de versionnage des objets non-interface ; distinction éventuelle entre « publié » et « visible » pour les diagrammes et Stories ; conventions de nommage des business units et interfaces ; seuil de profondeur par défaut pour l’analyse d’impact ; et choix final du format canonique interne des contrats OpenAPI/AsyncAPI.

Le point de départ recommandé pour la conception détaillée n’est donc ni un catalogue, ni un guide de création : c’est un **portail Vue d'ensemble** et une **Carte de l’entreprise** adossés à un **référentiel sémantique versionné, temporel et multi-notation**, avec un **Atelier de vues** comme surface d’édition. Autour de la carte se branchent la Bibliothèque (retrouver un produit, une équipe, une application, une interface, une vue), le Contrôle (anomalies, couverture, inventaires) et le Storytelling (raconter et diffuser les vues). L’IA intervient au-dessus de ce référentiel comme lecteur et générateur de propositions, jamais comme propriétaire de la vérité — cible non livrée en v0.4.