# C-10 — Produit, carte et navigation par zoom

| | |
|---|---|
| **Réf.** | C-10 |
| **Version** | 1.11 — 6/12/2026 (Option B livrée : Explorer multi-objets, vue Produits, espace personnel ; `Team.memberUserIds`) |
| **Statut** | **ACCEPTÉ / IMPLÉMENTÉ (première tranche + Option B)** — adossé à D-023/024, complété par D-025/027/028/029/042/043/045 ; Option B ajoute l'Explorer ; ne modifie aucun contrat gelé |
| **Propriétaires** | Produit (ontologie), UX (Explorer et carte), Dev Core (projection) ; routes : C-06 |
| **Sources** | D-023, D-024, D-025, D-027, D-028, D-029, D-042, D-043, D-045 ; Option B ; `functional-specifications.md` § « Cible v0.4 », FR-055..086 ; `docs/ui-spec.md` v3.1 |
| **Dépend de** | C-01 (`ViewCommand`), C-02 (layout), C-03 (`ViewIntent`, conservé), C-06 (routes), C-08 (codes), C-09 (dépôt) |
| **Compatible** | Oui : ajouts only. Aucun champ de C-01..C-09 n'est retiré ni renommé. |

## 1. Objet

Ce contrat fixe :

1. les objets natifs qui portent le produit, l'équipe, le value stream, la capacité, l'application, l'interface et l'infrastructure ;
2. les cardinalités et les règles de propriété, y compris l'appartenance utilisateur↔équipe ;
3. l'Explorer et la vue Produits (`ExplorerQuery`, `ProductQuery`) ;
4. la projection de carte (`MapQuery` → `MapProjection`) ;
5. les niveaux, lentilles et agrégations (les routes sont fixées par C-06) ;
6. les codes d'erreur et les tests nommés.

Il ne fixe pas l'algorithme de placement, le rendu SVG, ni le stockage physique. Il fixe ce qui doit être vrai quel que soit le rendu.

## 2. Vocabulaire opposable

| Terme | Type natif | Définition | N'est pas |
|---|---|---|---|
| **Produit** | `Product` | Unité durable de valeur, possédée par une équipe, avec cycle de vie, capacités, applications, interfaces et données. | Une application, un projet, une business unit. |
| **Équipe** | `Team` | Unité durable de responsabilité, avec un type de topologie et une mission. | Un service, un département, une business unit. |
| **Value stream** | `ValueStream` | Flux de bout en bout qui produit un résultat pour un client ou un ayant droit. | Un processus BPMN, un produit. |
| **Étape de value stream** | `ValueStreamStage` | Étape ordonnée du flux, avec la valeur produite. | Une tâche BPMN. |
| **Capacité** | `Capability` | Aptitude stable et hiérarchique de l'entreprise. | Une fonction, un processus, une application. |
| **Portefeuille** | `Portfolio` | Regroupement de produits pour l'investissement ou la navigation. | Un value stream. |
| **Business unit** | `BusinessUnit` | Unité d'organisation facultative et hiérarchique du portefeuille. | Une société juridique, une équipe, une classification de connaissance. |
| **Application** | `Application` | Système logiciel déployé, composé de composants et exposant/consommant des interfaces. | Un produit. |
| **Composant applicatif** | `ApplicationComponent` | Partie d'une application (module, service, batch, adaptateur). | Une application. |
| **Interface** | `Interface` | Point d'accès versionné et contractualisé entre un fournisseur et des consommateurs. | Une intégration, une flèche. |
| **Version d'interface** | `InterfaceVersion` | Contrat daté, publiable et consommable. | L'interface elle-même. |
| **Consommation** | `InterfaceConsumption` | Usage d'une version précise par un consommateur identifié. | Un simple lien graphique. |
| **Nœud technique** | `TechnologyNode` | Infrastructure, plateforme, environnement ou réseau. | Une application. |
| **Site** | `Site` | Géographie native : région, pays, ville, site, datacenter ou cloud. | Une business unit, une équipe. |
| **Initiative** | `Initiative` | Lot de changement daté (migration, programme, vague). | Un produit. |

## 3. Énumérations

```text
ProductKind        = CUSTOMER | INTERNAL | PLATFORM | DATA | PARTNER
LifecycleState     = IDEA | DISCOVERY | BUILD | RUN | SUNSET | RETIRED
Criticality        = CRITICAL | HIGH | MEDIUM | LOW
TeamTopology       = STREAM_ALIGNED | PLATFORM | ENABLING
                   | COMPLICATED_SUBSYSTEM | OTHER
ApplicationKind    = INTERNAL | COTS | SAAS | PLATFORM | LEGACY | EXTERNAL
InterfaceLevel     = BUSINESS | APPLICATION | INFRASTRUCTURE
InterfaceCategory  = BUSINESS | APPLICATION | TECHNICAL   // conservé de l'existant
InterfaceKind      = API | EVENT | FILE | BATCH | UI | DATABASE | NETWORK | OTHER
InterfaceExposure  = INTERNAL | PRODUCT | PARTNER | PUBLIC
MapLevel           = ENTERPRISE | PORTFOLIO | PRODUCT | APPLICATION | INFRASTRUCTURE
MapLens            = VALUE | CAPABILITY | PRODUCT | ORGANIZATION | APPLICATION
                   | INTERFACE | TECHNOLOGY | DATA | TIME | RISK
MapScopeKind       = ENTERPRISE | VALUE_STREAM | PORTFOLIO | PRODUCT | APPLICATION | NODE
MapEdgeKind        = PRODUCT_INTERFACE | APPLICATION_INTERFACE | COMPONENT_INTERFACE
                   | TECHNICAL_INTERFACE | DEPLOYMENT | VALUE_CONTRIBUTION
                   | CAPABILITY_SUPPORT | DATA_FLOW
MapMode            = READ | EDIT
```

Règles :

- `InterfaceLevel` est la lecture canonique de navigation. `InterfaceCategory` est un **alias de compatibilité dérivé** : `BUSINESS → BUSINESS`, `APPLICATION → APPLICATION`, `INFRASTRUCTURE → TECHNICAL`. Il n'est jamais saisi indépendamment du niveau ; une incohérence `level` / `category` est refusée par le validateur.
- `ProductKind.PLATFORM` désigne un produit dont les clients sont internes ; il n'est pas synonyme d'`ApplicationKind.PLATFORM`.
- `LifecycleState` s'applique aux produits et aux applications ; une interface a ses propres statuts éditoriaux et temporels (C-02, BR-001..012).
- `Capability` et `ValueStream` sont des objets **natifs** tant que le profil `archimate:3.2` ne contient pas la couche Strategy (écart E-04). Leur binding ArchiMate officiel est prévu, sans invention de classe.

## 4. Objets et cardinalités

### 4.1 `Product`

```text
Product
  id
  name
  kind: ProductKind
  lifecycle: LifecycleState
  criticality: Criticality
  parentProductId?: ProductId          // 3 niveaux max ; commande repo disponible, UI d'édition cible
  businessUnitId?: BusinessUnitId      // business unit d'appartenance, 0..1
  portfolioIds: PortfolioId[]          // cible ; vide en v0.4
  accountableTeamId?: TeamId           // requis à la publication, facultatif en brouillon
  contributingTeamIds: TeamId[]        // commande repo disponible, UI d'édition cible
  primaryValueStreamId?: ValueStreamId // quartier d'accueil à L0
  primaryPortfolioId?: PortfolioId     // repli si pas de value stream ; cible, non utilisé en v0.4
  valuePropositionMarkdown?
  userIds: ObjectId[]                  // personas, acteurs, segments
  outcomeIds: ObjectId[]               // objectifs, OKR, résultats
  capabilityIds: CapabilityId[]        // réalisations
  applicationIds: ApplicationId[]      // usages
  exposedInterfaceIds: InterfaceId[]   // interfaces produit
  dataObjectIds: ObjectId[]
  riskIds: ObjectId[]
  initiativeIds: InitiativeId[]
  revision
```

> **Cible non livrée.** Les champs `dataObjectIds`, `riskIds`, `outcomeIds` et `userIds`
> sont des cibles V0.4.1/V0.5 ; les DTO v0.4 ne les portent pas encore. Les lentilles
> Données/Risque et les sections correspondantes restent grisées tant que `DataObject` et
> `Risk` ne sont pas livrés.

Règles :

| ID | Règle |
|---|---|
| `PRD-001` | Un produit **publié** a exactement une équipe accountable. Un brouillon peut ne pas en avoir ; la publication est bloquée tant que `accountableTeamId` est absent (`PRODUCT_WITHOUT_TEAM`). |
| `PRD-002` | Un produit contribue à au moins une étape de value stream, ou porte l'anomalie `PRODUCT_WITHOUT_VALUE_STAGE`. |
| `PRD-003` | Un produit réalise au moins une capacité, ou porte l'anomalie `PRODUCT_WITHOUT_CAPABILITY`. |
| `PRD-004` | Un produit peut être composé de sous-produits, sur **trois niveaux de `Product` maximum, produit inclus**. Le portefeuille est un regroupement transversal, pas un niveau de cette hiérarchie. |
| `PRD-005` | Un produit **utilise** des applications ; il ne les possède pas. La relation est `PRODUCT_USES_APPLICATION`, facultative (`0..n`) et signalée par `PRODUCT_WITHOUT_APPLICATION` en découverte. |
| `PRD-006` | Une application utilisée par plus d'un produit est **exposée comme partagée** ; le partage est dérivé de `usedByProductIds` et ne fait l'objet d'aucun marquage manuel. |
| `PRD-007` | Un produit plateforme expose au moins une interface à d'autres produits, ou porte l'anomalie `PLATFORM_WITHOUT_INTERFACE`. |
| `PRD-033` | Un produit a un **value stream principal** (ou un portefeuille de repli) qui détermine son quartier d'accueil à L0. Il n'apparaît qu'une fois sur la carte ; ses contributions aux autres value streams sont des liens de contexte, jamais des duplications. Sans value stream principal, il est placé dans « Non rattaché » et signalé, **sauf un produit `PLATFORM`, qui vit dans « Plateformes partagées » (D-035)**. |
| `BU-001` | Un produit appartient à **au plus une business unit**. La business unit est un axe d'organisation, pas une taxonomie : elle ne remplace ni le value stream ni l'équipe accountable. |
| `BU-002` | Une business unit a un nom unique et peut avoir une business unit parente. Elle ne crée ni équipe ni value stream. |
| `BU-003` | La vue Produits de l'Explorer regroupe les produits par business unit lorsqu'il en existe ; les produits sans business unit forment le groupe « Sans business unit ». |
| `BU-004` | Une business unit ne peut pas être sa propre parente. |
| `BU-005` | Une fusion de business units exige une source et une cible distinctes. |
| `BU-006` | Une business unit ne peut pas descendre de l'une de ses descendantes ; une fusion refuse une cible descendante. |
| `PRD-031` | Une business unit ne peut pas remplacer l'équipe accountable ; l'équipe reste requise à la publication. |
| `PRD-032` | Un produit sans application est autorisé en découverte, mais signalé comme incomplet (`PRODUCT_WITHOUT_APPLICATION`). |

> **v0.4.** Un produit brouillon peut exister sans équipe accountable ; `PRD-001` bloque la publication. La publication différée reste à expliciter dans l'UI.

### 4.1.1 `BusinessUnit`

```text
BusinessUnit
  id
  name
  description?
  parentId?: BusinessUnitId
  siteIds: SiteId[]                    // multi-sites supporté par l'API ; UI mono-site en v0.4
  revision

Site
  id
  name
  kind: REGION | COUNTRY | CITY | SITE | DATACENTER | CLOUD
  description?
  parentSiteId?: SiteId                // supporté par le modèle/repo ; édition UI cible
  revision
```

- Axe **organisationnel** du portefeuille, distinct de la société juridique. L'interface l'appelle **business unit**.
- Un produit y est rattaché au plus une fois (`BU-001`).
- Une business unit ne remplace pas l'équipe accountable (`PRD-031`) ; l'équipe reste requise à la publication.
- La vue Produits peut grouper par business unit ; la carte L0 conserve les value streams comme quartiers et utilise la business unit comme filtre de périmètre (`MapScope`/`MapFilter`), pas comme quartier dans la première tranche.
- Le cycle de vie (renommage, déplacement, fusion, suppression) est exposé par `#/business-units`. Une suppression détache les produits et replace les sous-unités ; une fusion déplace produits et sous-unités avant de supprimer la source.
- La géographie est portée par `Site` (D-029) : une business unit peut couvrir plusieurs sites ; un produit hérite de la géographie de sa BU et des nœuds où ses applications sont déployées.

### 4.2 `Team`

```text
Team
  id
  name
  topology: TeamTopology
  missionMarkdown?
  orgUnitId?: ObjectId             // unité d'organisation (BusinessActor) ; non projetée
  ownedProductIds: ProductId[]
  operatedApplicationIds: ApplicationId[]
  providedInterfaceIds: InterfaceId[]
  consumedInterfaceIds: InterfaceId[]
  interactionIds: TeamInteractionId[]
  memberUserIds: UserId[]              // appartenance utilisateur → équipe (Option B)
  revision
```

`TeamInteractionMode = COLLABORATION | X_AS_A_SERVICE | FACILITATION`.

```text
TeamInteraction
  id
  sourceTeamId: TeamId
  targetTeamId: TeamId
  mode: TeamInteractionMode
  revision
```

> **v0.4.** Le DTO actuel porte encore `Team.interactionModes` (liste de modes
> non appariés). `TeamInteraction` pairwise et la règle `TT-001` sont une **cible** ;
> ils ne sont pas encore implémentés. `memberUserIds` est **implémenté** : il alimente la
> vue « Mes responsabilités » de l'Explorer et ne crée aucune propriété individuelle.

Règles :

| ID | Règle |
|---|---|
| `PRD-008` | Une équipe peut posséder plusieurs produits ; un produit n'a qu'une équipe accountable. |
| `PRD-009` | Une application **publiée** a exactement une équipe qui l'opère ; un brouillon peut ne pas en avoir. Une application partagée reste opérée par une seule équipe. |
| `PRD-010` | Une équipe peut contribuer à un produit sans le posséder ; la contribution est explicite. |
| `PRD-011` | Une équipe de type `ENABLING` n'opère pas d'application en propre ; si c'est le cas, l'anomalie `ENABLING_TEAM_OWNS_APPLICATION` est levée. |
| `TT-001` | Un mode d'interaction est porté par un `TeamInteraction` avec une équipe source et une équipe cible ; il n'existe pas de mode « flottant » sur une seule équipe. |

> `orgUnitId` est une référence **optionnelle** à une unité d'organisation
> (`BusinessActor` ArchiMate). Aucun objet natif `OrganizationUnit` ni quartier
> d'organisation n'est livré dans la première tranche : la société/groupe reste une cible
> distincte du produit (D-024 §5).

> **`memberUserIds` (Option B).** Un utilisateur peut appartenir à zéro ou plusieurs équipes ;
> une équipe peut avoir zéro ou plusieurs membres. L'appartenance alimente la vue
> « Mes responsabilités » de l'Explorer. Elle ne transfère aucune propriété : la
> responsabilité d'architecture reste portée par l'équipe accountable, et aucun objet ne
> reçoit de propriétaire individuel.

### 4.3 `ValueStream` et `ValueStreamStage`

```text
ValueStream
  id
  name
  customerObjectId?
  valuePropositionMarkdown?
  stageIds: ValueStreamStageId[]       // ordonnées
  ownerTeamId?: TeamId
  revision

ValueStreamStage
  id
  valueStreamId
  name
  order: int
  valueItemMarkdown?
  capabilityIds: CapabilityId[]
  productIds: ProductId[]
  processIds: ObjectId[]               // BPMN, réalisation ou description
  revision
```

Règles :

| ID | Règle |
|---|---|
| `PRD-012` | Une étape appartient à un seul value stream. |
| `PRD-013` | Une étape est réalisée par un processus BPMN ou descriptive ; le lien est `REALIZES` ou `DESCRIBES`. |
| `PRD-014` | Un value stream n'est pas un processus : il agrège des chemins et ne porte pas de gateway. |
| `PRD-015` | Un produit peut contribuer à plusieurs étapes ; sa contribution est datée si elle est planifiée. |

### 4.4 `Capability`

```text
Capability
  id
  name
  parentId?: CapabilityId
  level: int
  maturity?: 1..5
  criticality: Criticality
  productIds: ProductId[]              // réalisée par
  applicationIds: ApplicationId[]      // supportée par
  stageIds: ValueStreamStageId[]
  revision
```

Règles :

| ID | Règle |
|---|---|
| `PRD-016` | Une capacité est réalisée par des produits, supportée par des applications ; elle n'est possédée par aucune application. |
| `PRD-017` | Une capacité peut être déclinée, mais la profondeur utile s'arrête là où la décision de portefeuille ne change plus. |
| `PRD-018` | Une capacité sans produit réalisateur porte l'anomalie `CAPABILITY_WITHOUT_REALIZATION`. |
| `PRD-034` | La couverture d'une capacité est calculée dans le périmètre de lecture (`businessUnitId`, `valueStreamId`) : le périmètre filtre les produits, applications et étapes pris en compte, jamais la définition de la capacité. Un produit appartient au périmètre value stream s'il en est le value stream principal ou s'il contribue à l'une de ses étapes. |
| `PRD-035` | Une capacité non réalisée dans le périmètre demandé reste listée dans la capability map et signalée comme écart ; elle n'est jamais retirée de la hiérarchie. Les capacités habilitantes sans étape restent donc visibles. |

> **Rendu de la couverture.** `PRD-034` et `PRD-035` sont rendus en entier dans l'espace **Analyse** (`/analysis?vs=<id>&capability=<id>`). Les fiches value stream et capacité ne montrent qu'un résumé et un lien ; elles ne portent pas la heatmap complète (voir C-06 §2 et `docs/ui-spec.md` §13.12.1).

### 4.5 `Application` et `ApplicationComponent`

```text
Application
  id
  name
  kind: ApplicationKind
  lifecycle: LifecycleState
  criticality: Criticality
  operatingTeamId?: TeamId             // requis à la publication, facultatif en brouillon
  usedByProductIds: ProductId[]
  componentIds: ApplicationComponentId[]
  exposedInterfaceIds: InterfaceId[]
  consumedInterfaceIds: InterfaceId[]
  dataObjectIds: ObjectId[]
  nodeIds: TechnologyNodeId[]
  revision

ApplicationComponent
  id
  applicationId
  name
  kind: COMPONENT | SERVICE | BATCH | ADAPTER | DATABASE | UI
  serviceIds: ObjectId[]
  interfaceIds: InterfaceId[]
  dataObjectIds: ObjectId[]
  revision
```

Règles :

| ID | Règle |
|---|---|
| `PRD-019` | Le cycle de vie d'une application est distinct de celui du produit qui l'utilise ; l'un ne se déduit pas de l'autre. |
| `PRD-020` | Une application peut servir plusieurs produits ; le produit ne la possède pas. |
| `PRD-021` | Une application est composée de composants ou est une feuille assumée (`COTS`, `SAAS`, `EXTERNAL`) ; dans ce cas `componentIds` peut être vide. |
| `PRD-022` | Une application est déployée sur au moins un nœud, ou porte l'anomalie `APPLICATION_WITHOUT_DEPLOYMENT`. Une application `SAAS` ou `EXTERNAL` est réputée hébergée par son fournisseur et exemptée. |
| `PRD-023` | Un composant n'est pas déployable seul ; c'est l'application qui l'est. |

> **v0.4.** Un brouillon d'application peut exister sans équipe opératrice ; `PRD-009` bloque la publication.

### 4.6 `Interface`, `InterfaceVersion`, `InterfaceConsumption`

```text
Interface
  id
  name
  level: InterfaceLevel
  category: InterfaceCategory
  kind: InterfaceKind
  providerObjectId: ObjectId            // Product | Application | TechnologyNode | ApplicationComponent — fournisseur unique
  providerProductId?: ProductId         // projection produit si le fournisseur est une application/composant exposé ; ne remplace pas providerObjectId
  exposure: InterfaceExposure
  criticality: Criticality
  dataClassification?: PUBLIC | INTERNAL | CONFIDENTIAL | SECRET
  versionIds: InterfaceVersionId[]
  consumerIds: InterfaceConsumptionId[]
  notationBindings: NotationBinding[]
  revision

InterfaceVersion
  id
  interfaceId
  semanticVersion
  publicationStatus: DRAFT | PUBLISHED | WITHDRAWN
  availableFrom?                       // requis si PUBLISHED (BR-001)
  availableUntil?                      // requis si PUBLISHED (BR-001)
  publishedAt?                         // date de publication éditoriale
  createdAt
  createdBy
  breakingChange
  supersedesVersionId?
  contractType?: OPENAPI | ASYNCAPI | WSDL | FILE | OTHER
  contractFormat?: JSON | YAML | TEXT
  contractSnapshot?
  contractRaw?
  revision

InterfaceConsumption
  id
  interfaceVersionId
  consumerObjectId: ObjectId            // Product | Application | TechnologyNode | ApplicationComponent
  criticality: Criticality
  since?
  until?
  revision
```

> **Projection v0.4.** `MapInterfaceVersion` expose `id`, `interfaceId`, `semanticVersion`,
> `publicationStatus`, `availableFrom`, `availableUntil`, `breakingChange`, `contractType` et
> `revision`. Les champs `publishedAt`, `createdAt`, `createdBy`, `contractFormat` et
> `contractRaw` restent portés par le modèle de référentiel et ne sont pas encore projetés
> dans la carte.

Règles :

| ID | Règle |
|---|---|
| `PRD-024` | Une interface a exactement un fournisseur (`providerObjectId`). |
| `PRD-025` | Une interface a au moins une version **publiée** pour être publiée. En v0.4, le statut `PUBLISHED` est contrôlé ; les dates et `publishedAt` restent une cible. |
| `PRD-026` | Une consommation référence une **version** d'interface, jamais l'interface nue. |
| `PRD-027` | Une interface `PRODUCT` est exposée par un produit ; une interface `INTERNAL` peut rester interne à une application. |
| `PRD-028` | Une interface applicative peut être exposée au niveau produit sans être dupliquée : `exposure=PRODUCT` et `providerProductId` la rendent visible sur la page produit. `providerProductId` est une projection ; `providerObjectId` reste le fournisseur unique. |
| `PRD-029` | Une interface d'infrastructure a un fournisseur `TechnologyNode` ; une application peut en être consommatrice, jamais fournisseuse. Elle ne peut pas être exposée `PARTNER` ou `PUBLIC`. |
| `PRD-030` | Une rupture de contrat crée une nouvelle version ; une consommation existante reste attachée à l'ancienne version jusqu'à migration explicite. |

### 4.7 `TechnologyNode`, `Portfolio`, `Initiative`

```text
TechnologyNode
  id
  name
  kind: PLATFORM | SERVER | CLUSTER | NETWORK | DATABASE | ENVIRONMENT | OTHER
  environment?: DEV | TEST | STAGING | PROD | DR
  siteId?: SiteId
  providerTeamId?: TeamId
  parentNodeId?: TechnologyNodeId
  applicationIds: ApplicationId[]
  interfaceIds: InterfaceId[]
  lifecycle: LifecycleState
  revision

Portfolio
  id
  name
  kind: VALUE_STREAM | BUSINESS_UNIT | THEME | PLATFORM_GROUP | PRODUCT_LINE
  // cible non exposée en v0.4 ; VALUE_STREAM et BUSINESS_UNIT sont legacy
  parentPortfolioId?: PortfolioId
  productIds: ProductId[]
  revision

Initiative
  id
  name
  kind: MIGRATION | PROGRAM | WAVE | PROJECT
  start
  end?
  productIds: ProductId[]
  applicationIds: ApplicationId[]
  interfaceIds: InterfaceId[]
  revision
```

## 5. Relations natives

| Relation | Source → cible | Cardinalité | Sens |
|---|---|---|---|
| `TEAM_OWNS_PRODUCT` | Team → Product | 0..n | Responsabilité ; 1 exigé à la publication |
| `TEAM_CONTRIBUTES_TO_PRODUCT` | Team → Product | 0..n | Contribution |
| `TEAM_OPERATES_APPLICATION` | Team → Application | 0..n | Exploitation ; 1 exigé à la publication |
| `PRODUCT_USES_APPLICATION` | Product → Application | 0..n | Usage |
| `PRODUCT_REALIZES_CAPABILITY` | Product → Capability | 0..n | Réalisation |
| `PRODUCT_CONTRIBUTES_TO_STAGE` | Product → ValueStreamStage | 0..n | Valeur |
| `VALUE_STREAM_HAS_STAGE` | ValueStream → Stage | 0..n | Composition ; 1..n exigé pour un value stream publié (cible v0.4.1) |
| `CAPABILITY_ENABLES_STAGE` | Capability → Stage | 0..n | Enablement |
| `APPLICATION_SUPPORTS_CAPABILITY` | Application → Capability | 0..n | Support |
| `APPLICATION_COMPOSED_OF_COMPONENT` | Application → Component | 0..n | Composition |
| `COMPONENT_EXPOSES_INTERFACE` | Component → Interface | 0..n | Exposition |
| `INTERFACE_PROVIDED_BY` | Interface → Provider | 1 | Fourniture |
| `INTERFACE_CONSUMED_BY` | Consumption → Consumer | 1 | Consommation |
| `INTERFACE_HAS_VERSION` | Interface → Version | 0..n | Versionnage ; 1 publiée exigée à la publication |
| `CONSUMPTION_OF_VERSION` | Consumption → Version | 1 | Contrat |
| `APPLICATION_DEPLOYED_ON` | Application → TechnologyNode | 0..n | Déploiement |
| `BUSINESS_UNIT_GROUPS_PRODUCTS` | BusinessUnit → Product | 0..n | Appartenance organisationnelle |
| `BUSINESS_UNIT_HAS_SITE` | BusinessUnit → Site | 0..n | Géographie organisationnelle |
| `TEAM_INTERACTS_WITH_TEAM` | TeamInteraction → Team | 2 | Mode d'interaction pairwise |
| `NATIVE_BINDS_ARCHIMATE` | Product/Application/Component/Capability/ValueStream → ModelElement | 0..1 | Traçabilité native ↔ ArchiMate |
| `PRODUCT_DEPENDS_ON_PRODUCT` | Product → Product | 0..n | **Dérivée** des consommations d'interface ; non saisie par défaut |
| `PLATFORM_PROVIDES_TO_PRODUCT` | Product → Product | 0..n | **Dérivée** des interfaces exposées par un produit plateforme |
| `PROCESS_REALIZES_STAGE` | BPMN Process → Stage | 0..n | Traçabilité BPMN |
| `UML_IMPLEMENTS_COMPONENT` | UML Component → ApplicationComponent | 0..n | Traçabilité UML |
| `UML_INTERFACE_REALIZES_INTERFACE` | UML Interface → Interface | 0..n | Traçabilité UML |

Règles :

- Les cardinalités `0..n` autorisent l'absence et la signalent par une anomalie. Seules les mentions « exigé à la publication » bloquent la publication ; elles ne bloquent pas la création d'un brouillon.
- Les relations `PRODUCT_DEPENDS_ON_PRODUCT` et `PLATFORM_PROVIDES_TO_PRODUCT` sont **calculées** à partir des interfaces et des consommations. Elles ne sont pas persistées comme des arêtes manuelles, sauf décision explicite `strategic=true` (affichée différemment).
- `NATIVE_BINDS_ARCHIMATE` matérialise le binding inter-notation des objets natifs. Elle ne remplace jamais les relations ArchiMate `REALIZES`, `REFINES` ou `IMPLEMENTS` ; elle les référence sans fusionner les objets.
- Une relation native ne remplace jamais une relation ArchiMate. Elle la complète au niveau de la couche native.
- Le `Product` natif et l'élément ArchiMate `Product` sont reliés par `REALIZES` ou `REFINES` ; ils ne fusionnent jamais. Le premier porte la propriété, le cycle de vie et les applications ; le second porte la composition de services et le contrat.
- Les relations inter-notations existantes (`REFINES`, `IMPLEMENTS`, `REALIZES`, `DESCRIBES`, `EXPOSES`, `CONSUMES`, `TRACE_TO`) restent valides.

## 6. Requêtes de lecture et projection de carte

### 6.1 Requête

```text
MapQuery
  scope: MapScope
  level: MapLevel
  lenses: MapLens[]                    // au moins 1
  date?: RFC3339
  focus?: ObjectId[]
  filters: MapFilter
  mode: MapMode
  caption?: string

MapScope =
    { kind: ENTERPRISE }
  | { kind: VALUE_STREAM, id }
  | { kind: PORTFOLIO, id }
  | { kind: PRODUCT, id }
  | { kind: APPLICATION, id }
  | { kind: NODE, id }

MapFilter
  productKinds: ProductKind[]
  lifecycles: LifecycleState[]
  criticalities: Criticality[]
  teamIds: TeamId[]
  businessUnitIds: BusinessUnitId[]
  siteIds: SiteId[]
  interfaceLevels: InterfaceLevel[]
  interfaceKinds: InterfaceKind[]
  exposures: InterfaceExposure[]
  includeExternal: bool = true
  includeExpired: bool = false
```

Défaut de `MapQuery::map_default()` : `scope={kind: ENTERPRISE}`, `level=ENTERPRISE`,
`lenses=[VALUE]` (D-045). C-06 §4.1 fixe la sérialisation du paramètre `lens`.

Une carte sauvegardée (lien, bloc de Story, capture de Revue) sérialise `MapQuery` + `sourceRevision` + `caption`. Elle ne crée **pas** un `Diagram` et ne duplique pas la géométrie : les ancres restent la seule source de position.

### 6.2 Résultat

```text
MapProjection
  query: MapQuery
  breadcrumb: BreadcrumbEntry[]
  districts: MapDistrict[]
  nodes: MapNode[]
  edges: MapEdge[]
  legend: Legend
  counts: MapCounts
  anomalies: AnomalyRef[]
  sourceRevision
  // generatedAt : cible ; la projection v0.4 n'expose pas d'horloge

MapDistrict
  id
  kind: VALUE_STREAM | PORTFOLIO | BUSINESS_UNIT | PRODUCT_GROUP | PLATFORM_GROUP | ENVIRONMENT | UNASSIGNED
  objectId?
  label
  position
  size
  colorKey?
  nodeIds[]

MapNode
  id
  objectId
  objectKind: PRODUCT | APPLICATION | COMPONENT | NODE | CAPABILITY | TEAM | STAGE | INTERFACE
  label
  sublabel?
  status?: LifecycleState | TemporalStatus
  criticality?
  parentId?
  districtId?
  position
  size
  aggregateCount?
  expandable: bool
  badges: Badge[]

MapEdge
  id
  kind: MapEdgeKind
  sourceNodeId
  targetNodeId
  label?
  interfaceIds: InterfaceId[]
  interfaceVersionIds: InterfaceVersionId[]
  lensClasses: String[]                // encodages de lentilles secondaires
  count: int
  criticality?
  temporalStatus?
  aggregated: bool
  expandable: bool
  strategic: bool = false
```

### 6.3 Règles de projection

| ID | Règle |
|---|---|
| `MAP-001` | La carte est servie par `/map`. `/` est le portail Vue d'ensemble. La carte ne montre ni table de données ni galerie d'intentions comme contenu principal. |
| `MAP-002` | Cinq niveaux existent : `ENTERPRISE`, `PORTFOLIO`, `PRODUCT`, `APPLICATION`, `INFRASTRUCTURE`. |
| `MAP-003` | Un niveau ne montre jamais individuellement un objet d'un niveau inférieur : il l'agrège et indique un `aggregateCount`. |
| `MAP-004` | La géométrie est stable : changer de lentille, de filtre ou de date ne déplace aucun nœud. |
| `MAP-005` | Une arête d'interface de niveau N est l'agrégat d'arêtes d'interface de niveau N+1 et doit être `expandable=true`. Les arêtes de valeur, capacité et données sont des cibles non dépliables en v0.4. |
| `MAP-006` | Le zoom est sémantique : le franchissement d'un seuil change la requête, pas seulement l'échelle. |
| `MAP-007` | Le contexte externe reste visible, atténué, pour montrer les dépendances sortantes. |
| `MAP-008` | Le curseur temporel applique `SCHEDULED`/`ACTIVE`/`EXPIRED` sans modifier la géométrie ni les données. |
| `MAP-009` | Toute carte a un lien profond reproductible : `scope`, `level`, `lens`, `date`, `focus`, `filter`. |
| `MAP-010` | Une création depuis la carte est explicite et confirmée ; aucun objet n'est créé implicitement par un déplacement. |
| `MAP-011` | Au-delà de 500 nœuds visibles, la projection agrège ou demande un filtre (`MAP-003`). |
| `MAP-012` | Une projection est déterministe : même requête + même révision + mêmes ancres ⇒ même carte. |
| `MAP-013` | Une lentille indisponible à un niveau est grisée avec sa raison (`MAP-ERR-004`), sans changer le niveau. |
| `MAP-014` | Un périmètre inconnu retombe sur `ENTERPRISE` et signale `MAP-ERR-001`, sans perdre le lien. |

> **Routes.** L'accueil (`/`), l'Explorer (`#/explore`, alias vue Produits `#/products`),
> la carte (`#/map`) et leurs paramètres sont fixés par **C-06 §2, §4.1 et §4.2**. C-10 ne
> définit que les requêtes (`ExplorerQuery`, `ProductQuery`, `MapQuery`) et la projection ;
> il ne duplique aucune route. L'ancienne règle `MAP-026` (accueil) est retirée.

### 6.4 Contenu obligatoire par niveau

| Niveau | Doit montrer | Peut montrer | Ne doit pas montrer |
|---|---|---|---|
| **ENTERPRISE** | produits (seuls nœuds), quartiers value streams en contexte (portefeuille en cible), produits plateformes, flux agrégés | criticité, cycle de vie, propriétaire | applications individuelles, composants, nœuds |
| **PORTFOLIO** | produits du périmètre, plateformes partagées, interfaces produit à produit | capacités, équipes, criticité | composants, nœuds |
| **PRODUCT** | frontière du produit, ports, applications, interfaces applicatives | produits externes, dépendances, données | composants internes, nœuds individuels |
| **APPLICATION** | composants, services, interfaces, données, déploiement | nœuds agrégés | produits, value streams |
| **INFRASTRUCTURE** | nœuds, environnements, réseaux, applications déployées, interfaces techniques | criticité, obsolescence | composants métier |

> **Première tranche.** Les quartiers effectivement projetés à L0 sont les value streams,
> les plateformes partagées et « Non rattaché ». La **business unit** et le **site** sont des
> filtres de périmètre (`MapFilter`), pas des `MapScope` en v0.4. Le quartier **portefeuille**
> reste une cible : il n'est pas encore construit par `project_enterprise`.

### 6.5 Explorer (`#/explore`) et vue Produits

L'**Explorer** remplace le catalogue produit comme destination de lecture (Option B). C'est
un **annuaire multi-objets** du même référentiel, pas une projection de carte et pas un
inventaire de contrôle. La vue **Produits** en est une vue spécialisée ; elle conserve le
catalogue, ses cartes et ses filtres.

```text
ExplorerQuery
  objectType: ALL | PRODUCT | VALUE_STREAM | CAPABILITY | APPLICATION
            | INTERFACE | TEAM | BUSINESS_UNIT | INFRASTRUCTURE
  view: ALL | FAVORITES | MINE | RECENT
  savedViewId?: SavedViewId
  search: string
  facets: ExplorerFacet[]              // clé + valeurs, validées par type
  sort: string                         // énumération propre au type

ExplorerFacet
  key: string
  values: string[]

ExplorerResult
  objectType
  objectId
  name
  subtitle?
  lifecycle?                           // si l'objet en porte un
  criticality?                         // si l'objet en porte une
  ownerTeamId?, ownerTeamName?
  badges: string[]

SavedView
  id
  userId
  name
  query: ExplorerQuery
  createdAt
  updatedAt

UserFavorite
  userId
  objectType
  objectId
  createdAt

RecentView
  userId
  objectType
  objectId
  viewedAt
```

La **vue Produits** réutilise `ProductQuery` et `ProductCard` :

```text
ProductQuery
  search: string
  teamIds: TeamId[]
  kinds: ProductKind[]
  lifecycles: LifecycleState[]
  criticalities: Criticality[]
  businessUnitIds: BusinessUnitId[]
  siteIds: SiteId[]
  valueStreamIds: ValueStreamId[]
  capabilityIds: CapabilityId[]
  applicationIds: ApplicationId[]
  interfaceLevels: InterfaceLevel[]
  exposures: InterfaceExposure[]
  gaps: NO_TEAM | NO_VALUE_STREAM | NO_CAPABILITY | NO_APPLICATION
  sort: NAME | CRITICALITY | LIFECYCLE | TEAM

ProductCard
  id, name, kind, lifecycle, criticality, valueProposition
  teamId?, teamName?
  businessUnitId?, businessUnitName?
  valueStreamId?, valueStreamName?
  capabilityCount, applicationCount
  exposedInterfaceCount, consumedInterfaceCount
  anomalyCount, gaps
```

Règles de l'Explorer :

- `type=ALL` regroupe les résultats par type d'objet et limite chaque groupe à un aperçu ;
  « Voir tout » bascule sur le type. L'Explorer reste une **surface de navigation** : il
  n'affiche ni tables d'audit, ni exports, ni édition en masse. Le Contrôle reste l'inventaire
  assumé.
- `#/explore?type=product` est la forme canonique de la vue Produits ; `#/products?…` est son
  alias. Les filtres produit sont sérialisés dans l'URL (`#/explore?type=product&team=…&bu=…&lifecycle=…&capability=…`).
- Les facettes sont **propres au type** ; une clé inconnue ou inapplicable est ignorée avec
  un avertissement, sans vider la liste. Les filtres se combinent en **OU dans une facette**
  et **ET entre facettes**.
- La vue Produits **groupe par business unit** s'il en existe ; sinon elle reste une grille
  plate avec une invitation à créer une business unit. Les produits sans business unit
  forment le groupe « Sans business unit ».
- Un filtre business unit sélectionne l'unité et ses descendantes ; l'appartenance directe du
  produit reste 0..1 (`BU-001`).
- Un filtre géographie porte sur les sites de la business unit et des nœuds où les
  applications du produit sont déployées (D-029).
- Un filtre value stream couvre le VS principal **et** les étapes auxquelles le produit
  contribue.
- Un filtre capacité/application porte sur les relations réelles du produit.
- Un filtre interface porte sur les interfaces exposées ou consommées, dérivées des
  applications du produit.
- La vue Produits n'affiche pas les facettes portefeuille, étape, données, risque et
  initiative tant que leurs commandes d'édition ne sont pas livrées.
- **Recherche** : `q` filtre les objets du type courant sur le nom et le sous-titre. La
  recherche globale `#/search` reste l'entrée transversale qui traverse les vues authored,
  les Stories et les Revues ; l'Explorer ne la remplace pas.

Facettes minimales par type :

| Type | Facettes |
|---|---|
| `PRODUCT` | équipe, business unit, géographie, type, cycle de vie, criticité, value stream, capacité, application, niveau/exposition d'interface, complétude, tri |
| `VALUE_STREAM` | équipe propriétaire, étape, produit contributeur, capacité couverte, application |
| `CAPABILITY` | niveau, maturité, criticité, produit réalisateur, value stream |
| `APPLICATION` | type, cycle de vie, criticité, équipe opératrice, produit consommateur, déploiement |
| `INTERFACE` | niveau, catégorie, exposition, criticité, fournisseur, état de version, date |
| `TEAM` | topologie, produit possédé, application opérée, interaction |
| `BUSINESS_UNIT` | unité parente, site, produit, capacité |
| `INFRASTRUCTURE` | type, environnement, équipe fournisseuse, cycle de vie, site, application déployée |

### 6.6 Espace personnel de l'Explorer

L'Explorer porte une couche personnelle, **locale à l'utilisateur courant** et accessible
depuis l'avatar de la coquille :

- **Favoris** (`view=FAVORITES`) : objets épinglés explicitement, tous types confondus.
  L'étoile est disponible sur les cartes et les fiches d'objet.
- **Mes responsabilités** (`view=MINE`) : vue **dérivée**, jamais saisie. Elle exige
  l'appartenance utilisateur↔équipe (`Team.memberUserIds`) et applique la table ci-dessous.
- **Récents** (`view=RECENT`) : consultation automatique, plafonnée et ordonnée par date.
- **Vues sauvegardées** (`saved=<id>`) : requête nommée (type, recherche, facettes, tri),
  créée, renommée et supprimée par l'utilisateur.

| Objet | « Mes responsabilités » si… |
|---|---|
| Produit | l'utilisateur appartient à l'équipe accountable ou à une équipe contributrice |
| Value stream | l'utilisateur appartient à l'équipe propriétaire |
| Application | l'utilisateur appartient à l'équipe opératrice |
| Infrastructure | l'utilisateur appartient à l'équipe fournisseuse |
| Équipe | l'utilisateur est membre de l'équipe |

Règles :

- `UserFavorite`, `RecentView` et `SavedView` sont des **préférences**, pas des faits
  d'architecture : elles vivent dans le stockage local par utilisateur, ne sont pas
  sérialisées dans `Dataset` et ne partent pas dans `.archifier.json`.
- Changer d'utilisateur change les favoris, responsabilités, récents et vues sauvegardées.
- Les responsabilités sont **dérivées à la lecture** ; aucune commande ne crée ni ne déplace
  une responsabilité. La source de vérité reste l'équipe accountable et ses liens.
- Une vue personnelle vide est un **état productif** : elle explique le geste attendu
  (« Épingler un objet », « Rattacher cet utilisateur à une équipe »), sans masquer l'Explorer.
- Un lien partagé ne transporte jamais l'identité, les favoris, les récents ni les vues
  sauvegardées : il partage la requête (`type`, `q`, `facet`, `sort`), pas l'espace personnel.

## 7. Lentilles

| Lentille | Question | Encodage principal | Arêtes | Niveaux |
|---|---|---|---|---|
| `VALUE` | Quel parcours, quelles étapes, quels produits ? | quartiers = value streams, étapes = bandes | contribution produit → étape | L0, L1, L2 |
| `CAPABILITY` | Quelles capacités, couvertes par quoi ? | heatmap de couverture/maturité, filtrable par business unit et value stream (`PRD-034`) | réalisation, support | L0, L1, L2 |
| `PRODUCT` | Quel portefeuille, quel cycle de vie, quelle criticité ? | couleur = lifecycle/criticality | dépendances produit | L0, L1, L2 |
| `ORGANIZATION` | Qui possède quoi, où sont les dépendances ? | couleur = équipe, frontières d'équipe | interfaces inter-équipes | L0, L1, L2 |
| `APPLICATION` | Quelles applications, quels composants, quel âge ? | couleur = type/âge | interfaces applicatives | L1, L2, L3 |
| `INTERFACE` | Qui expose/consomme quoi, quelles versions ? | ports + routes, filtre catégorie/état | consommations | L0, L1, L2, L3, L4 |
| `TECHNOLOGY` | Quelles plateformes, quels nœuds, quelle obsolescence ? | couleur = type/âge/environnement | déploiement, réseau | L2, L3, L4 |
| `DATA` | Quels objets, quels flux, quelle classification ? | couleur = classification | échanges de données | L1, L2, L3, L4 |
| `TIME` | Où en est-on à T, que se passe-t-il ? | motif = scheduled/active/expired | arêtes datées | Tous |
| `RISK` | Où sont les risques, coûts, dettes ? | heatmap | propagation de risque | L0, L1, L2 |

Règles :

| ID | Règle |
|---|---|
| `MAP-015` | Au moins une lentille est active ; la lentille par défaut est `VALUE` à L0/L1, `INTERFACE` à L2/L3 et `TECHNOLOGY` à L4 (D-045). |
| `MAP-016` | Les lentilles se superposent : une couleur, un style d'arête et un filtre peuvent être actifs ensemble. |
| `MAP-017` | Une lentille ne modifie ni `position`, ni `size`, ni la hiérarchie. |
| `MAP-018` | Une lentille indisponible au niveau courant est grisée avec sa raison, pas silencieusement retirée. |
| `MAP-019` | La légende est toujours accessible et nomme la lentille, l'encodage et les états. |

> **Disponibilité.** `VALUE`, `CAPABILITY`, `PRODUCT`, `ORGANIZATION`, `APPLICATION`,
> `INTERFACE` et `TECHNOLOGY` sont disponibles en v0.4. `TIME` n'est applicable qu'aux
> objets datés (versions d'interface, initiatives, vues authored). `DATA` et `RISK` sont des
> cibles V0.4.1/V0.5 : elles restent visibles comme lentilles grisées tant que leurs objets
> (`DataObject`, `Risk`) ne sont pas livrés.

### 7.1 Correspondance avec les sept intentions de l'Atelier

| `ViewIntent` (C-03) | Devient sur la carte |
|---|---|
| `CONTEXT` | Lentille `VALUE` + panneau produit (valeur, utilisateurs, objectifs). |
| `APPLICATION_LANDSCAPE` | Lentille `APPLICATION` au niveau produit ou application. |
| `PROCESS` | Action « Ouvrir le processus BPMN » depuis une étape de value stream. |
| `DEPLOYMENT` | Lentille `TECHNOLOGY` au niveau application/infrastructure. |
| `CAPABILITY` | Lentille `CAPABILITY`. |
| `MIGRATION` | Lentille `TIME` + initiatives. |
| `INTERFACE_REVIEW` | Lentille `INTERFACE` + revue. |

`ViewIntent` reste le catalogue des vues authored ; `MapLens` est le catalogue de la carte. Aucune valeur n'est ajoutée à `ViewIntent` sans révision de C-03.

## 8. Agrégation des arêtes

### 8.1 Règle générale

Une arête de carte représente soit un ensemble de `InterfaceConsumption`, soit une relation native dérivée. Les arêtes d'interface sont construites ainsi :

1. regrouper les consommations par couple `(providerNode, consumerNode)` au niveau courant ;
2. agréger les versions par interface ;
3. calculer `count` = nombre d'interfaces distinctes ;
4. calculer `criticality` = maximum des criticités ;
5. calculer `temporalStatus` = état le plus contraignant (`EXPIRED` > `SCHEDULED` > `ACTIVE`) ;
6. conserver `interfaceIds` et `interfaceVersionIds` pour le dépliage ;
7. marquer `aggregated=true` si `count > 1` ou si les extrémités sont des agrégats.

Les arêtes `VALUE_CONTRIBUTION`, `CAPABILITY_SUPPORT` et `DATA_FLOW` ne sont **pas** des consommations d'interface. En v0.4, la projection effective produit les arêtes `*_INTERFACE` et `DEPLOYMENT` ; les arêtes de valeur, capacité et données restent des cibles V0.4.1/V0.5 et ne doivent pas être annoncées comme dépliables tant que leurs identifiants de relation ne sont pas portés par `MapEdge`.

### 8.2 Règles par niveau

| Niveau | Extrémités | Agrégation |
|---|---|---|
| L0 | Produit → Produit | Toutes les interfaces dont le fournisseur est le produit A ou une application/composant de A, consommées par le produit B ou une application/composant de B. Cela inclut les interfaces `exposure=PRODUCT` portées directement par un produit. |
| L1 | Produit → Produit / Plateforme → Produit | Idem, restreint au périmètre ; les plateformes sont des nœuds `PRODUCT` rendus comme utilitaires. |
| L2 | Application → Application | Interfaces applicatives réelles ; les ports du produit sont les interfaces `exposure=PRODUCT`. |
| L3 | Composant → Composant | Interfaces de composant ; les arêtes vers l'extérieur remontent à l'application. |
| L4 | Nœud → Nœud | Interfaces techniques et déploiements ; les applications sont des badges, pas des nœuds. |

### 8.3 Dépliage

- Cliquer une arête agrégée ouvre un panneau latéral listant les interfaces, versions, fournisseurs, consommateurs et états.
- « Déplier » descend d'un niveau ou isole le couple fournisseur/consommateur.
- Une arête non dépliable est un défaut (`MAP-ERR-005`).
- Une arête stratégique saisie manuellement est marquée `strategic=true` et visuellement distincte ; elle ne remplace jamais une arête dérivée.

## 9. Routes et liens profonds

Les routes, alias et paramètres d'URL sont fixés par **C-06 §2, §4.1 et §5** :

- routes de lecture : `/`, `/explore`, `/map`, l'alias `/products` (vue Produits),
  pages produit/équipe/value stream/capacité/application/infrastructure/interface,
  organisation et géographies ;
- paramètres de carte : `scope`, `level`, `lens`, `date`, `focus`, `filter`, `caption` ;
- URIs `arch://` : C-06 §5, y compris les URIs cibles non encore résolues.

C-10 ne fixe que les requêtes (`ExplorerQuery` §6.5, `ProductQuery` §6.5, `MapQuery` §6.1),
la projection (C-10 §6.2–6.4) et l'agrégation (C-10 §8). Une carte n'a pas d'URI `arch://` :
elle est identifiée par une `MapQuery` sérialisée dans `#/map`.

## 10. Ancres de position

```text
MapAnchor
  objectId
  level: MapLevel
  districtId?
  x
  y
  pinned: bool
  updatedAt
  revision
```

Règles :

| ID | Règle |
|---|---|
| `MAP-020` | Une ancre est persistée par objet et par niveau, pas dans le layout d'une vue authored. |
| `MAP-021` | Un objet sans ancre reçoit une position déterministe par l'heuristique de placement. |
| `MAP-022` | Déplacer un objet sur la carte crée ou met à jour une ancre `pinned=true`. |
| `MAP-023` | Changer de lentille ne modifie jamais une ancre. |
| `MAP-024` | Un conflit d'ancre (deux objets à la même position) est résolu visuellement par un décalage, sans écrire de données. |

## 11. Règles, anomalies et erreurs de projection

Les identifiants `PRD-xxx`, `BU-xxx`, `TT-xxx` désignent des **règles**. En v0.4, le code applicatif d'une anomalie est l'identifiant de règle (`PRD-001`, `PRD-002`, etc.) ; le nom symbolique (`PRODUCT_WITHOUT_TEAM`, `PRODUCT_WITHOUT_VALUE_STAGE`, etc.) est l'étiquette documentaire et d'affichage du Contrôle. Une séparation ultérieure code/étiquette pourra être introduite sans changer les règles. Le registre des familles de codes est **C-08 §0**.

| Règle | Anomalie | Sens | Comportement |
|---|---|---|---|
| `PRD-001` | `PRODUCT_WITHOUT_TEAM` | Produit sans équipe accountable | Bloque la publication du produit ; signalé au Contrôle. |
| `PRD-002` | `PRODUCT_WITHOUT_VALUE_STAGE` | Produit sans étape de value stream | Anomalie non bloquante. |
| `PRD-003` | `PRODUCT_WITHOUT_CAPABILITY` | Produit sans capacité | Anomalie non bloquante. |
| `PRD-009` | `APPLICATION_WITHOUT_OPERATING_TEAM` | Application sans équipe opératrice | Bloque la publication de l'application. |
| `PRD-018` | `CAPABILITY_WITHOUT_REALIZATION` | Capacité sans produit réalisateur | Anomalie non bloquante. |
| `PRD-022` | `APPLICATION_WITHOUT_DEPLOYMENT` | Application sans déploiement documenté | Anomalie non bloquante ; exempte `SAAS`/`EXTERNAL`. |
| `PRD-007` | `PLATFORM_WITHOUT_INTERFACE` | Produit plateforme sans interface | Anomalie non bloquante. |
| `PRD-011` | `ENABLING_TEAM_OWNS_APPLICATION` | Équipe enabling opératrice d'application | Anomalie non bloquante. |
| `PRD-006` | `APPLICATION_SHARED` | Application utilisée par plusieurs produits | Signal de couplage non bloquant, dérivé de `usedByProductIds`. |
| `PRD-024` | `INTERFACE_WITHOUT_PROVIDER` | Interface sans fournisseur | Bloque la publication. |
| `PRD-025` | `INTERFACE_WITHOUT_VERSION` | Interface publiée sans version publiée | Bloque la publication. |
| `PRD-026` | `CONSUMPTION_WITHOUT_VERSION` | Consommation sans version | Refus de la consommation. |
| `PRD-029` | `INVALID_INFRASTRUCTURE_EXPOSURE` | Interface d'infrastructure exposée `PARTNER`/`PUBLIC` | Bloque la publication. |
| `MIG-001` | `DOMAIN_USED_AS_OWNER` | Domaine utilisé comme propriétaire | Cible migration ; non encore émis par le code v0.4. |
| `PRD-032` | `PRODUCT_WITHOUT_APPLICATION` | Produit sans application | Anomalie non bloquante (produit en découverte). |
| `PRD-033` | `PRODUCT_WITHOUT_PRIMARY_VALUE_STREAM` | Produit sans value stream principal | Anomalie non bloquante ; placé dans « Non rattaché », sauf `PLATFORM`. |
| `MIG-002` | `DEPENDENCY_ON_EXPIRED_INTERFACE` | Consommation d'une version expirée | Émis par `dataset_anomalies_at` à la date du jour ; également présent dans les anomalies de revue. |

| Code d'erreur | Sens | Comportement |
|---|---|---|
| `MAP-ERR-001` | Périmètre inconnu | Retour à `ENTERPRISE`. |
| `MAP-ERR-002` | Niveau incompatible avec le périmètre | Niveau le plus proche. |
| `MAP-ERR-003` | Trop de nœuds visibles | Agrégation ou filtre demandé. |
| `MAP-ERR-004` | Lentille indisponible au niveau | Lentille grisée avec raison. |
| `MAP-ERR-005` | Arête agrégée non dépliable | Défaut de projection. |
| `MAP-ERR-006` | Date invalide | Carte sans curseur. |
| `MAP-ERR-007` | Conflit d'ancre | Décalage visuel, pas d'écriture. |

## 12. Tests nommés

| Test | Ce qu'il prouve |
|---|---|
| `map_opens_enterprise_map` | `/map` ouvre la carte entreprise, pas l'Atelier ni une galerie d'intentions (test de route : C-06). |
| `map_default_lens_is_value` | La lentille par défaut de L0/L1 est `VALUE` (D-045 ; D-024 conserve le produit comme nœud et unité de responsabilité). |
| `map_products_are_the_only_nodes_at_l0` | À L0, les nœuds de carte sont des produits ; les quartiers sont le contexte. |
| `capability_heatmap_scopes_to_value_stream` | La capability map retient les produits du value stream (principal ou contributeur à une étape) et ses seules étapes (`PRD-034`). |
| `capability_heatmap_keeps_gaps_in_value_stream_scope` | Une capacité non réalisée dans le périmètre reste listée comme écart (`PRD-035`). |
| `catalog_lists_all_products` | La vue Produits de l'Explorer liste tous les produits du référentiel. |
| `explorer_lists_all_navigable_types` | L'Explorer expose produits, value streams, capacités, applications, interfaces, équipes, business units et infrastructure. |
| `explorer_product_view_matches_catalog` | `#/explore?type=product` rend la vue Produits avec les mêmes cartes et filtres que l'ancien catalogue. |
| `products_route_is_explore_product_alias` | `#/products?…` ouvre la vue Produits et conserve les filtres produit. |
| `explorer_personal_views_are_local` | Favoris, récents et vues sauvegardées ne sont pas sérialisés dans `Dataset`. |
| `explorer_mine_derives_from_team_membership` | « Mes responsabilités » est dérivé de `Team.memberUserIds` et des liens de responsabilité, pas saisi. |
| `explorer_favorites_are_per_user` | Changer d'utilisateur change les favoris, sans les perdre. |
| `catalog_filters_by_team` / `catalog_filters_by_value_stream` | Les filtres relationnels équipe et value stream fonctionnent. |
| `catalog_filters_by_business_unit` | Le filtre business unit sélectionne l'unité et ses descendantes ; l'appartenance du produit reste directe (`BU-001`). |
| `map_filter_filters_by_site_through_business_unit` | Le filtre géographie porte sur les sites de la BU et des nœuds de déploiement, pour la carte et le catalogue (D-029). |
| `catalog_groups_by_business_unit` | Le catalogue groupe par business unit et isole « Sans business unit » (`BU-003`). |
| `product_has_at_most_one_business_unit` | Un produit a 0..1 business unit (`BU-001`). |
| `business_unit_names_are_unique` | Le nom d'une business unit est unique (`BU-002`). |
| `business_unit_can_have_a_parent` | Une unité peut avoir une parente (`BU-002`). |
| `business_unit_update_renames_moves_and_rejects_cycles` | Une modification refuse l'auto-parenté et les cycles (`BU-004`, `BU-006`). |
| `business_unit_delete_detaches_products_and_reparents_children` | Une suppression ne perd aucun produit (`BU-001`). |
| `business_unit_merge_moves_products_and_children` | Une fusion déplace puis supprime la source (`BU-005`, `BU-006`). |
| `catalog_filters_by_capability` / `catalog_filters_by_application` | Les filtres capacité et application fonctionnent. |
| `catalog_filter_or_within_facet` / `catalog_filter_and_across_facets` | Combinaison OU/ET des facettes (D-025). |
| `catalog_gap_without_value_stream` | Le filtre de complétude signale un produit sans value stream, hors `PLATFORM` (D-035). |
| `catalog_card_counts_relations` | La carte produit compte capacités, applications et interfaces. |
| `map_zooms_enterprise_to_infrastructure` | Le parcours L0→L4 est possible et conserve le contexte. |
| `map_keeps_geometry_across_lenses` | Changer de lentille ne déplace aucun nœud. |
| `map_aggregate_edge_expands_to_interfaces` | Une route agrégée se déplie vers des interfaces réelles. |
| `map_does_not_show_components_at_enterprise_level` | L0 ne montre pas les composants. |
| `map_deep_link_restores_context` | `scope`, `level`, `lens`, `date` sont restaurés. |
| `map_temporal_cursor_does_not_mutate_layout` | Le temps ne change pas la géométrie. |
| `product_requires_accountable_team` | `PRD-001` est appliqué à la publication ; un brouillon sans équipe reste possible. |
| `application_is_used_by_products_not_owned` | Un produit ne possède pas une application. |
| `application_is_used_by_products_not_owned` | Une application multi-produits est exposée comme couplage partagé, sans champ de possession. |
| `interface_consumption_requires_version` | `PRD-026` est appliqué. |
| `domain_is_organisation_not_owner` | Un domaine est un espace de vues / une unité d'organisation, pas un propriétaire. |
| `legacy_domain_routes_still_resolve` | Les alias de domaine restent valides. |
| `bpmn_process_opens_from_value_stream_stage` (cible V0.5) | La traçabilité BPMN est accessible. |
| `uml_component_opens_from_application` (cible V0.5) | La traçabilité UML est accessible. |
| `first_run_creates_product_not_domain` | L'onboarding crée un produit, pas un domaine. |
| `map_edit_does_not_open_modal` (cible) | La création depuis la carte reste non modale. |

> Les tests annotés **(cible)** ne sont pas encore présents dans le code v0.4 ; ils sont
> planifiés avec les fonctionnalités correspondantes. Les autres noms sont ceux des tests
> réellement exécutés par `cargo test --workspace`.

## 13. Ce que ce contrat ne couvre pas

- L'algorithme de placement et de routage des arêtes.
- Le rendu SVG/Canvas et la virtualisation (D-020).
- Le stockage physique (IndexedDB, serveur) et la migration de données.
- La collaboration temps réel (D-014).
- La conformité BPMN/UML complète.
- Les politiques RBAC/ABAC.
- La taxonomie produit au-delà de trois niveaux.
- Le modèle société/groupe et la projection d'unités d'organisation (D-024 §5).
