# Schéma des relations métier — value stream, capacité, produit, application

> **Source de vérité** : `docs/contracts/C-10-produit-carte-navigation.md` §4–5 et
> `crates/core/src/map.rs` (`MapDataset`, objets natifs, validations).
> **Périmètre** : modèle natif v0.4, relations persistées et relations dérivées.
> **Lecture** : les flèches vont du porteur de la relation vers sa cible ; la
> cardinalité est écrite côté cible.

## 1. Vue d'ensemble

```text
Organisation                    Valeur                         Applicatif
────────────                    ──────                         ──────────
BusinessUnit ──regroupe──▶ Product ◀──possède── Team
                              │  │
                              │  └──réalise──────▶ Capability ◀──habilitée par── ValueStreamStage
                              │                         ▲                              ▲
                              │                         └──supportée par── Application │
                              │                                            │           │
                              ├──utilise──────────────────────────────────▶│           │
                              │                                            ├──composée de──▶ ApplicationComponent
                              │                                            └──fournit/consomme──▶ Interface ──versions──▶ InterfaceVersion
                              │                                                                        ▲
                              └──contribue──▶ ValueStreamStage ◀──compose── ValueStream             │
                                                                                       InterfaceConsumption
```

Les quatre pivots sont :

| Pivot | Question | Objet natif |
|---|---|---|
| **Value stream** | Quel parcours de bout en bout crée la valeur ? | `ValueStream` + `ValueStreamStage` |
| **Capacité** | Que sait faire l'entreprise ? | `Capability` |
| **Produit** | Quelle valeur est offerte, sous quelle responsabilité ? | `Product` |
| **Application** | Quel système logiciel est déployé et utilisé ? | `Application` |

## 2. Noyau métier

```mermaid
flowchart TB
    subgraph ORG["Organisation"]
        BU["BusinessUnit<br/><i>unité d'organisation</i>"]
        TEAM["Team<br/><i>équipe</i>"]
        SITE["Site<br/><i>géographie</i>"]
    end

    subgraph VAL["Chaîne de valeur"]
        VS["ValueStream"]
        STAGE["ValueStreamStage<br/><i>étape ordonnée</i>"]
        CAP["Capability<br/><i>hiérarchique</i>"]
        PORT["Portfolio<br/><i>cible, non exposé v0.4</i>"]
    end

    subgraph PROD["Produit"]
        P["Product"]
    end

    subgraph APP["Applicatif"]
        A["Application"]
        C["ApplicationComponent"]
    end

    subgraph TECH["Technique"]
        N["TechnologyNode"]
    end

    BU -->|"regroupe 0..n<br/>1 BU max par produit"| P
    BU -->|"couvre 0..n sites"| SITE
    TEAM -->|"possède 0..n<br/>1 à la publication"| P
    TEAM -.->|"contribue 0..n"| P
    TEAM -->|"opère 0..n<br/>1 à la publication"| A

    VS -->|"compose 1..n étapes"| STAGE
    P -->|"contribue à 0..n étapes"| STAGE
    CAP -->|"habilite 0..n étapes"| STAGE
    P -->|"réalise 0..n capacités"| CAP
    A -.->|"supporte 0..n capacités<br/>(dérivé en v0.4)"| CAP
    P -->|"utilise 0..n applications"| A

    P -->|"0..1 value stream principal"| VS
    P -->|"0..1 parent<br/>3 niveaux max"| P
    CAP -->|"0..1 capacité parente"| CAP
    PORT -->|"regroupe 0..n produits"| P

    A -->|"composée de 0..n"| C
    A -->|"déployée sur 0..n nœuds"| N
    N -->|"situé sur 0..1 site"| SITE
    N -->|"0..1 nœud parent"| N
```

### Ce que le diagramme dit explicitement

- **Produit ≠ application** : `Product` **utilise** `Application` (`0..n`) ; il ne la possède pas.
- **Application partagée** : une même `Application` peut être utilisée par plusieurs `Product`. C'est un couplage assumé (`PRD-006`), pas une anomalie.
- **Value stream ≠ processus** : le value stream agrège des étapes ; la réalisation BPMN est un lien de traçabilité, pas une composition.
- **Capacité ≠ fonction** : la capacité est stable et hiérarchique ; elle est **réalisée par des produits** et **supportée par des applications**.
- **Équipe ≠ business unit** : l'équipe porte la responsabilité ; la business unit regroupe le portefeuille.
- **Un produit n'apparaît qu'une fois à L0** : son `primaryValueStreamId` détermine son quartier ; ses contributions aux autres étapes restent des liens de contexte (`PRD-033`).

## 3. Zoom interfaces, versions et consommations

L'interface est un **objet de gouvernance versionné**, pas une flèche.

```mermaid
flowchart LR
    subgraph PARTY["Parties autorisées"]
        P["Product"]
        A["Application"]
        C["ApplicationComponent"]
        N["TechnologyNode"]
    end

    I["Interface<br/><i>1 seul fournisseur</i>"]
    V["InterfaceVersion<br/><i>contrat daté</i>"]
    K["InterfaceConsumption<br/><i>usage d'une version</i>"]

    P -->|"fournit 0..n"| I
    A -->|"fournit 0..n"| I
    C -->|"fournit 0..n"| I
    N -->|"fournit 0..n (infra)"| I

    I -->|"a 1..n versions"| V
    K -->|"référence exactement 1 version"| V

    K -->|"consommée par 1"| P
    K -->|"consommée par 1"| A
    K -->|"consommée par 1"| C
    K -->|"consommée par 1"| N

    I -.->|"providerProductId 0..1<br/>projection produit"| P
```

> **Exclusivité du fournisseur.** Les quatre flèches « fournit » ne s'additionnent
> pas : `providerObjectId` désigne **exactement une** partie parmi `Product`,
> `Application`, `ApplicationComponent` ou `TechnologyNode` (`PRD-024`).
> Une interface d'infrastructure ne peut être fournie que par un `TechnologyNode`
> (`PRD-029`). Une consommation référence toujours une **version**, jamais
> l'interface nue (`PRD-026`).

## 4. Contexte technique, organisationnel et transformation

```mermaid
flowchart LR
    subgraph ORG["Organisation"]
        BU["BusinessUnit"]
        T["Team"]
        S["Site"]
    end

    subgraph RUN["Exécution"]
        P["Product"]
        A["Application"]
        I["Interface"]
        N["TechnologyNode"]
    end

    subgraph CHANGE["Transformation"]
        INIT["Initiative"]
    end

    BU -->|"regroupe 0..n"| P
    BU -->|"0..n sites"| S
    T -->|"possède 0..n"| P
    T -->|"opère 0..n"| A
    A -->|"déployée sur 0..n"| N
    N -->|"situé sur 0..1"| S
    N -->|"parent 0..1"| N
    INIT -->|"concerne 0..n"| P
    INIT -->|"concerne 0..n"| A
    INIT -->|"concerne 0..n"| I
```

## 5. Matrice des relations

Légende :

- **Persistée** : relation stockée dans le référentiel natif.
- **Dérivée** : relation calculée à la lecture, jamais saisie comme arête.
- **Cible** : prévue au contrat, pas encore livrée en v0.4.

### 5.1 Organisation et responsabilité

| # | Relation | De → Vers | Cardinalité | Nature | Statut | Règle |
|---|---|---|---|---|---|---|
| 1 | `BUSINESS_UNIT_GROUPS_PRODUCTS` | `BusinessUnit` → `Product` | `0..n` ; un produit a `0..1` BU | Persistée (`Product.businessUnitId`) | v0.4 | `BU-001` |
| 2 | `BUSINESS_UNIT_PARENT` | `BusinessUnit` → `BusinessUnit` | `0..1` | Persistée (`parentId`) | v0.4 | `BU-002`, `BU-004`, `BU-006` |
| 3 | `BUSINESS_UNIT_HAS_SITE` | `BusinessUnit` ↔ `Site` | `0..n` | Persistée (`BusinessUnitSite`) | v0.4 | `D-029` |
| 4 | `TEAM_OWNS_PRODUCT` | `Team` → `Product` | `0..n` ; `1` exigé à la publication | Persistée (`Product.accountableTeamId`) | v0.4 | `PRD-001`, `PRD-008` |
| 5 | `TEAM_CONTRIBUTES_TO_PRODUCT` | `Team` → `Product` | `0..n` | Persistée (`Product.contributingTeamIds`) | Modèle + repo ; UI cible | `PRD-010` |
| 6 | `TEAM_OPERATES_APPLICATION` | `Team` → `Application` | `0..n` ; `1` exigée à la publication | Persistée (`Application.operatingTeamId`) | v0.4 | `PRD-009` |
| 7 | `TEAM_INTERACTS_WITH_TEAM` | `TeamInteraction` → `Team` | `2` équipes par interaction | Persistée (cible) | Cible | `TT-001` |
| 8 | `TEAM_PROVIDES_CONSUMES_INTERFACE` | `Team` → `Interface` | `0..n` | Dérivée / cible | Cible | — |

### 5.2 Chaîne de valeur

| # | Relation | De → Vers | Cardinalité | Nature | Statut | Règle |
|---|---|---|---|---|---|---|
| 9 | `VALUE_STREAM_HAS_STAGE` | `ValueStream` → `ValueStreamStage` | `1..n` | Persistée (`stageIds`, `stage.valueStreamId`) | v0.4 | `PRD-012` |
| 10 | `PRODUCT_CONTRIBUTES_TO_STAGE` | `Product` ↔ `ValueStreamStage` | `0..n` | Persistée (`stage.productIds`) | v0.4 | `PRD-002`, `PRD-015` |
| 11 | `PRODUCT_PRIMARY_VALUE_STREAM` | `Product` → `ValueStream` | `0..1` | Persistée (`primaryValueStreamId`) | v0.4 | `PRD-033` |
| 12 | `CAPABILITY_ENABLES_STAGE` | `Capability` ↔ `ValueStreamStage` | `0..n` | Persistée (`stage.capabilityIds`) | v0.4 | `PRD-035` |
| 13 | `PRODUCT_REALIZES_CAPABILITY` | `Product` ↔ `Capability` | `0..n` | Persistée (`Product.capabilityIds`) | v0.4 | `PRD-003`, `PRD-016` |
| 14 | `CAPABILITY_PARENT` | `Capability` → `Capability` | `0..1` | Persistée (`parentId`) | v0.4 | `PRD-017` |
| 15 | `PRODUCT_PARENT` | `Product` → `Product` | `0..1` ; `3` niveaux max | Persistée (`parentProductId`) | Modèle ; UI cible | `PRD-004` |
| 16 | `PORTFOLIO_GROUPS_PRODUCT` | `Portfolio` ↔ `Product` | `0..n` | Persistée (`Portfolio.productIds`, `Product.portfolioIds`) | Cible non exposée | `PRD-004` |
| 17 | `CAPABILITY_COVERAGE` | `Capability` → (`Product`, `Application`, `Stage`) | Agrégée | Dérivée | v0.4 | `PRD-034`, `PRD-035` |

> **Couverture capacitaire.** Une capacité est couverte si au moins un produit du
> périmètre la réalise ; sa couverture agrège aussi ses sous-capacités. Le
> périmètre (`businessUnitId`, `valueStreamId`) filtre les produits, applications
> et étapes **pris en compte**, jamais la définition de la capacité.

### 5.3 Produit, application, composant

| # | Relation | De → Vers | Cardinalité | Nature | Statut | Règle |
|---|---|---|---|---|---|---|
| 18 | `PRODUCT_USES_APPLICATION` | `Product` ↔ `Application` | `0..n` | Persistée (`Product.applicationIds`) | v0.4 | `PRD-005`, `PRD-020`, `PRD-032` |
| 19 | `APPLICATION_SUPPORTS_CAPABILITY` | `Application` ↔ `Capability` | `0..n` | Dérivée via les produits réalisateurs en v0.4 | v0.4 (dérivée) ; lien direct cible | `PRD-016` |
| 20 | `APPLICATION_COMPOSED_OF_COMPONENT` | `Application` → `ApplicationComponent` | `0..n` | Persistée (`componentIds`, `component.applicationId`) | v0.4 | `PRD-021`, `PRD-023` |
| 21 | `APPLICATION_DEPLOYED_ON` | `Application` ↔ `TechnologyNode` | `0..n` | Persistée (`Application.nodeIds`, `Node.applicationIds`) | v0.4 | `PRD-022` |
| 22 | `COMPONENT_EXPOSES_INTERFACE` | `ApplicationComponent` → `Interface` | `0..n` | Persistée (`component.interfaceIds`) | v0.4 | `PRD-028` |
| 23 | `APPLICATION_HAS_DATA` | `Application` → `DataObject` | `0..n` | Persistée (identifiants seulement) | Cible V0.5 | — |
| 24 | `COMPONENT_HAS_DATA` | `ApplicationComponent` → `DataObject` | `0..n` | Persistée (identifiants seulement) | Cible V0.5 | — |

### 5.4 Interfaces, versions, consommations

| # | Relation | De → Vers | Cardinalité | Nature | Statut | Règle |
|---|---|---|---|---|---|---|
| 25 | `INTERFACE_PROVIDED_BY` | `Interface` → `Product \| Application \| Component \| Node` | Exactement `1` | Persistée (`providerObjectId`) | v0.4 | `PRD-024`, `PRD-027`, `PRD-028`, `PRD-029` |
| 26 | `INTERFACE_PROVIDER_PRODUCT` | `Interface` → `Product` | `0..1` | Persistée (`providerProductId`) | v0.4 | `PRD-028` |
| 27 | `INTERFACE_HAS_VERSION` | `Interface` → `InterfaceVersion` | `1..n` ; `1` publiée exigée à la publication | Persistée (`version.interfaceId`) | v0.4 | `PRD-025` |
| 28 | `CONSUMPTION_OF_VERSION` | `InterfaceConsumption` → `InterfaceVersion` | Exactement `1` | Persistée (`interfaceVersionId`) | v0.4 | `PRD-026` |
| 29 | `INTERFACE_CONSUMED_BY` | `InterfaceConsumption` → `Product \| Application \| Component \| Node` | Exactement `1` | Persistée (`consumerObjectId`) | v0.4 | `PRD-026` |
| 30 | `PRODUCT_DEPENDS_ON_PRODUCT` | `Product` → `Product` | `0..n` | Dérivée des consommations d'interface | v0.4 | C-10 §5 |
| 31 | `PLATFORM_PROVIDES_TO_PRODUCT` | `Product` (plateforme) → `Product` | `0..n` | Dérivée des interfaces exposées | v0.4 | `PRD-007` |

### 5.5 Infrastructure et géographie

| # | Relation | De → Vers | Cardinalité | Nature | Statut | Règle |
|---|---|---|---|---|---|---|
| 32 | `NODE_PARENT` | `TechnologyNode` → `TechnologyNode` | `0..1` | Persistée (`parentNodeId`) | v0.4 | — |
| 33 | `NODE_LOCATED_AT_SITE` | `TechnologyNode` → `Site` | `0..1` | Persistée (`siteId`) | v0.4 | `D-029` |
| 34 | `NODE_PROVIDED_BY_TEAM` | `Team` → `TechnologyNode` | `0..n` | Persistée (`providerTeamId`) | v0.4 | — |
| 35 | `NODE_PROVIDES_INTERFACE` | `TechnologyNode` → `Interface` | `0..n` | Via `providerObjectId` | v0.4 | `PRD-029` |

### 5.6 Transformation et traçabilité

| # | Relation | De → Vers | Cardinalité | Nature | Statut | Règle |
|---|---|---|---|---|---|---|
| 36 | `INITIATIVE_CONCERNS_PRODUCT` | `Initiative` → `Product` | `0..n` | Persistée (`productIds`) | Modèle ; UI partielle | — |
| 37 | `INITIATIVE_CONCERNS_APPLICATION` | `Initiative` → `Application` | `0..n` | Persistée (`applicationIds`) | Modèle ; UI partielle | — |
| 38 | `INITIATIVE_CONCERNS_INTERFACE` | `Initiative` → `Interface` | `0..n` | Persistée (`interfaceIds`) | Modèle ; UI partielle | — |
| 39 | `PROCESS_REALIZES_STAGE` | Processus BPMN → `ValueStreamStage` | `0..n` | Traçabilité (`stage.processIds`) | Cible | `PRD-013` |
| 40 | `NATIVE_BINDS_ARCHIMATE` | Objet natif → `ModelElement` | `0..1` | Traçabilité | Cible | C-10 §5 |
| 41 | `UML_IMPLEMENTS_COMPONENT` | Composant UML → `ApplicationComponent` | `0..n` | Traçabilité | Cible | C-10 §5 |
| 42 | `UML_INTERFACE_REALIZES_INTERFACE` | Interface UML → `Interface` | `0..n` | Traçabilité | Cible | C-10 §5 |

## 6. Règles structurantes à retenir

1. **Le produit est le pivot de la carte**, pas l'application : il porte la valeur,
   la responsabilité et le rattachement au value stream.
2. **Une application peut servir plusieurs produits**, et c'est visible : la carte
   ne duplique pas l'application, elle la montre dans chaque produit qui l'utilise.
3. **Une capacité n'est jamais possédée par une application** : elle est réalisée
   par des produits, supportée par des applications.
4. **Un value stream n'est pas un processus** : ses étapes agrègent la valeur ;
   le processus BPMN est la réalisation détaillée d'une étape.
5. **L'interface est un objet**, pas une flèche : fournisseur unique, versions,
   consommations par version, exposition et classification de données.
6. **La business unit organise**, l'équipe **possède et opère**. Aucune des deux
   ne remplace l'autre.
7. **Toute relation `0..n` peut être absente** ; l'absence est signalée comme
   manque de complétude, pas comme erreur bloquante. Seules les règles « exigé à
   la publication » bloquent la publication d'un brouillon.

## 7. Objets liés mais non encore livrés

| Objet / relation | État | Conséquence |
|---|---|---|
| `DataObject` | Cible V0.5 | Les lentilles et sections Données restent grisées. |
| `Risk` | Cible V0.4.1 | La lentille Risque et les sections Risques restent grisées. |
| `Portfolio` | Modèle présent, non exposé | Le portefeuille de navigation reste le catalogue `#/products`. |
| `TeamInteraction` pairwise | Cible | Seuls les modes d'interaction non appariés sont portés par `Team`. |
| Binding ArchiMate | Cible | Les objets natifs ne fusionnent jamais avec les éléments ArchiMate. |
| BPMN / UML | Cible | Traçabilité prévue, pas encore projetée dans la carte. |
