//! Cible v0.4 — ontologie produit et projection de carte (C-10, D-023).
//!
//! Ce module est volontairement pur : aucun accès disque, aucune horloge
//! implicite, aucune dépendance UI. Il fixe ce qui doit être vrai du modèle et
//! de la carte, indépendamment du rendu.
//!
//! Deux vocabulaires coexistent et ne fusionnent jamais :
//! - `Product`, `Team`, `ValueStream`… forment la couche **native** de
//!   responsabilité et de navigation ;
//! - les éléments ArchiMate/BPMN/UML restent la couche de notation.
//!
//! La géographie de la carte est calculée à partir des objets et des ancres ;
//! une lentille ne change que l'encodage, jamais `x`/`y`.

use crate::ids::ObjectId;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

// ---------------------------------------------------------------------------
// Énumérations opposables (C-10 §3)
// ---------------------------------------------------------------------------

macro_rules! string_enum {
    ($name:ident { $($variant:ident => $text:literal => $label:literal),+ $(,)? } default $default:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum $name {
            $($variant),+
        }

        impl Default for $name {
            fn default() -> Self {
                Self::$default
            }
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            pub fn label(self) -> &'static str {
                match self {
                    $(Self::$variant => $label),+
                }
            }

            pub fn parse(value: &str) -> Option<Self> {
                match value.trim().to_ascii_uppercase().as_str() {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

string_enum!(ProductKind {
    Customer => "CUSTOMER" => "Client",
    Internal => "INTERNAL" => "Interne",
    Platform => "PLATFORM" => "Plateforme",
    Data => "DATA" => "Données",
    Partner => "PARTNER" => "Partenaire",
} default Internal);

string_enum!(LifecycleState {
    Idea => "IDEA" => "Idée",
    Discovery => "DISCOVERY" => "Découverte",
    Build => "BUILD" => "Construction",
    Run => "RUN" => "En run",
    Sunset => "SUNSET" => "En retrait",
    Retired => "RETIRED" => "Retiré",
} default Run);

string_enum!(Criticality {
    Critical => "CRITICAL" => "Critique",
    High => "HIGH" => "Élevée",
    Medium => "MEDIUM" => "Moyenne",
    Low => "LOW" => "Faible",
} default Medium);

string_enum!(TeamTopology {
    StreamAligned => "STREAM_ALIGNED" => "Stream-aligned",
    Platform => "PLATFORM" => "Plateforme",
    Enabling => "ENABLING" => "Enabling",
    ComplicatedSubsystem => "COMPLICATED_SUBSYSTEM" => "Sous-système compliqué",
    Other => "OTHER" => "Autre",
} default StreamAligned);

string_enum!(TeamInteractionMode {
    Collaboration => "COLLABORATION" => "Collaboration",
    XAsAService => "X_AS_A_SERVICE" => "X-as-a-Service",
    Facilitation => "FACILITATION" => "Facilitation",
} default Collaboration);

string_enum!(ApplicationKind {
    Internal => "INTERNAL" => "Interne",
    Cots => "COTS" => "COTS",
    Saas => "SAAS" => "SaaS",
    Platform => "PLATFORM" => "Plateforme",
    Legacy => "LEGACY" => "Héritage",
    External => "EXTERNAL" => "Externe",
} default Internal);

string_enum!(InterfaceLevel {
    Business => "BUSINESS" => "Métier",
    Application => "APPLICATION" => "Applicatif",
    Infrastructure => "INFRASTRUCTURE" => "Infrastructure",
} default Business);

string_enum!(InterfaceCategory {
    Business => "BUSINESS" => "Métier",
    Application => "APPLICATION" => "Applicatif",
    Technical => "TECHNICAL" => "Technique",
} default Business);

string_enum!(InterfaceKind {
    Api => "API" => "API",
    Event => "EVENT" => "Événement",
    File => "FILE" => "Fichier",
    Batch => "BATCH" => "Batch",
    Ui => "UI" => "UI",
    Database => "DATABASE" => "Base de données",
    Network => "NETWORK" => "Réseau",
    Other => "OTHER" => "Autre",
} default Api);

string_enum!(InterfaceExposure {
    Internal => "INTERNAL" => "Interne",
    Product => "PRODUCT" => "Produit",
    Partner => "PARTNER" => "Partenaire",
    Public => "PUBLIC" => "Public",
} default Internal);

string_enum!(DataClassification {
    Public => "PUBLIC" => "Public",
    Internal => "INTERNAL" => "Interne",
    Confidential => "CONFIDENTIAL" => "Confidentiel",
    Secret => "SECRET" => "Secret",
} default Internal);

string_enum!(MapLevel {
    Enterprise => "ENTERPRISE" => "Entreprise",
    Portfolio => "PORTFOLIO" => "Portefeuille",
    Product => "PRODUCT" => "Produit",
    Application => "APPLICATION" => "Application",
    Infrastructure => "INFRASTRUCTURE" => "Infrastructure",
} default Enterprise);

string_enum!(MapLens {
    Value => "VALUE" => "Valeur",
    Capability => "CAPABILITY" => "Capacité",
    Product => "PRODUCT" => "Produit",
    Organization => "ORGANIZATION" => "Organisation",
    Application => "APPLICATION" => "Applicatif",
    Interface => "INTERFACE" => "Interface",
    Technology => "TECHNOLOGY" => "Technologie",
    Data => "DATA" => "Données",
    Time => "TIME" => "Temps",
    Risk => "RISK" => "Risque",
} default Product);

string_enum!(MapScopeKind {
    Enterprise => "ENTERPRISE" => "Entreprise",
    ValueStream => "VALUE_STREAM" => "Value stream",
    Portfolio => "PORTFOLIO" => "Portefeuille",
    Product => "PRODUCT" => "Produit",
    Application => "APPLICATION" => "Application",
    Node => "NODE" => "Nœud",
} default Enterprise);

string_enum!(MapEdgeKind {
    ProductInterface => "PRODUCT_INTERFACE" => "Interface produit",
    ApplicationInterface => "APPLICATION_INTERFACE" => "Interface applicative",
    ComponentInterface => "COMPONENT_INTERFACE" => "Interface composant",
    TechnicalInterface => "TECHNICAL_INTERFACE" => "Interface technique",
    Deployment => "DEPLOYMENT" => "Déploiement",
    ValueContribution => "VALUE_CONTRIBUTION" => "Contribution de valeur",
    CapabilitySupport => "CAPABILITY_SUPPORT" => "Support de capacité",
    DataFlow => "DATA_FLOW" => "Flux de données",
} default ProductInterface);

string_enum!(MapMode {
    Read => "READ" => "Lecture",
    Edit => "EDIT" => "Édition",
} default Read);

string_enum!(TechnologyNodeKind {
    Platform => "PLATFORM" => "Plateforme",
    Server => "SERVER" => "Serveur",
    Cluster => "CLUSTER" => "Cluster",
    Network => "NETWORK" => "Réseau",
    Database => "DATABASE" => "Base de données",
    Environment => "ENVIRONMENT" => "Environnement",
    Other => "OTHER" => "Autre",
} default Server);

string_enum!(Environment {
    Dev => "DEV" => "Dev",
    Test => "TEST" => "Test",
    Staging => "STAGING" => "Recette",
    Prod => "PROD" => "Production",
    Dr => "DR" => "PRA",
} default Prod);

string_enum!(ComponentKind {
    Component => "COMPONENT" => "Composant",
    Service => "SERVICE" => "Service",
    Batch => "BATCH" => "Batch",
    Adapter => "ADAPTER" => "Adaptateur",
    Database => "DATABASE" => "Base de données",
    Ui => "UI" => "UI",
} default Component);

string_enum!(PortfolioKind {
    ValueStream => "VALUE_STREAM" => "Value stream",
    BusinessUnit => "BUSINESS_UNIT" => "Unité métier",
    Theme => "THEME" => "Thème",
    PlatformGroup => "PLATFORM_GROUP" => "Groupe de plateformes",
    ProductLine => "PRODUCT_LINE" => "Ligne de produits",
} default Theme);

string_enum!(InitiativeKind {
    Migration => "MIGRATION" => "Migration",
    Program => "PROGRAM" => "Programme",
    Wave => "WAVE" => "Vague",
    Project => "PROJECT" => "Projet",
} default Program);

string_enum!(PublicationState {
    Draft => "DRAFT" => "Brouillon",
    Published => "PUBLISHED" => "Publiée",
    Withdrawn => "WITHDRAWN" => "Retirée",
} default Draft);

string_enum!(ContractType {
    OpenApi => "OPENAPI" => "OpenAPI",
    AsyncApi => "ASYNCAPI" => "AsyncAPI",
    Wsdl => "WSDL" => "WSDL",
    File => "FILE" => "Fichier",
    Other => "OTHER" => "Autre",
} default Other);

string_enum!(MapObjectKind {
    Product => "PRODUCT" => "Produit",
    Application => "APPLICATION" => "Application",
    Component => "COMPONENT" => "Composant",
    Node => "NODE" => "Nœud",
    Capability => "CAPABILITY" => "Capacité",
    Team => "TEAM" => "Équipe",
    Stage => "STAGE" => "Étape",
    Interface => "INTERFACE" => "Interface",
} default Product);

impl MapObjectKind {
    /// Libellé d'un objet utilisé comme **sujet de vue**.
    ///
    /// `Stage` désigne un value stream dans l'inventaire de la carte : le
    /// libellé « Étape » serait faux dans un sélecteur de sujet.
    pub fn subject_label(self) -> &'static str {
        match self {
            Self::Stage => "Value stream",
            other => other.label(),
        }
    }
}

string_enum!(DistrictKind {
    ValueStream => "VALUE_STREAM" => "Value stream",
    Portfolio => "PORTFOLIO" => "Portefeuille",
    BusinessUnit => "BUSINESS_UNIT" => "Unité métier",
    ProductGroup => "PRODUCT_GROUP" => "Groupe de produits",
    PlatformGroup => "PLATFORM_GROUP" => "Groupe de plateformes",
    Environment => "ENVIRONMENT" => "Environnement",
    Unassigned => "UNASSIGNED" => "Non rattaché",
} default ValueStream);
impl MapLevel {
    pub fn rank(self) -> u8 {
        match self {
            Self::Enterprise => 0,
            Self::Portfolio => 1,
            Self::Product => 2,
            Self::Application => 3,
            Self::Infrastructure => 4,
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Self::Enterprise => Some(Self::Portfolio),
            Self::Portfolio => Some(Self::Product),
            Self::Product => Some(Self::Application),
            Self::Application => Some(Self::Infrastructure),
            Self::Infrastructure => None,
        }
    }

    pub fn previous(self) -> Option<Self> {
        match self {
            Self::Enterprise => None,
            Self::Portfolio => Some(Self::Enterprise),
            Self::Product => Some(Self::Portfolio),
            Self::Application => Some(Self::Product),
            Self::Infrastructure => Some(Self::Application),
        }
    }

    /// Le niveau le plus proche compatible avec un périmètre (`MAP-002`).
    pub fn closest_for(scope: MapScopeKind) -> Self {
        match scope {
            MapScopeKind::Enterprise => Self::Enterprise,
            MapScopeKind::ValueStream | MapScopeKind::Portfolio => Self::Portfolio,
            MapScopeKind::Product => Self::Product,
            MapScopeKind::Application => Self::Application,
            MapScopeKind::Node => Self::Infrastructure,
        }
    }

    pub fn compatible_with(self, scope: MapScopeKind) -> bool {
        // Un niveau n'est proposé que si le périmètre porte l'objet racine de
        // ce niveau. On descend d'un niveau en cliquant un objet, jamais en
        // changeant d'onglet sur un périmètre incompatible.
        match scope {
            MapScopeKind::Enterprise => matches!(self, Self::Enterprise | Self::Portfolio),
            // Un value stream ou un portefeuille ne porte pas d'identité de
            // produit : le niveau Produit exigerait un scope PRODUCT. Le zoom
            // vers une fiche produit se fait par clic sur un nœud, jamais par
            // un onglet de niveau.
            MapScopeKind::ValueStream | MapScopeKind::Portfolio => self == Self::Portfolio,
            MapScopeKind::Product => self == Self::Product,
            MapScopeKind::Application => self == Self::Application,
            MapScopeKind::Node => self == Self::Infrastructure,
        }
    }
}

impl MapLens {
    pub fn default_for(level: MapLevel) -> Self {
        match level {
            MapLevel::Enterprise | MapLevel::Portfolio => Self::Value,
            MapLevel::Product | MapLevel::Application => Self::Interface,
            MapLevel::Infrastructure => Self::Technology,
        }
    }

    pub fn available_at(self, level: MapLevel) -> bool {
        match self {
            Self::Value | Self::Capability | Self::Product | Self::Organization | Self::Risk => {
                matches!(
                    level,
                    MapLevel::Enterprise | MapLevel::Portfolio | MapLevel::Product
                )
            }
            Self::Application => matches!(
                level,
                MapLevel::Portfolio | MapLevel::Product | MapLevel::Application
            ),
            Self::Interface => true,
            Self::Technology => matches!(
                level,
                MapLevel::Product | MapLevel::Application | MapLevel::Infrastructure
            ),
            Self::Data => matches!(
                level,
                MapLevel::Portfolio
                    | MapLevel::Product
                    | MapLevel::Application
                    | MapLevel::Infrastructure
            ),
            Self::Time => true,
        }
    }

    pub fn unavailable_reason(self, level: MapLevel) -> Option<String> {
        if self.available_at(level) {
            None
        } else {
            Some(format!(
                "La lentille {} n'est pas disponible au niveau {}.",
                self.as_str(),
                level.as_str()
            ))
        }
    }
}

// ---------------------------------------------------------------------------
// Périmètre et requête
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapScope {
    pub kind: MapScopeKind,
    pub id: Option<ObjectId>,
}

impl Default for MapScope {
    fn default() -> Self {
        Self {
            kind: MapScopeKind::Enterprise,
            id: None,
        }
    }
}

impl MapScope {
    pub fn enterprise() -> Self {
        Self::default()
    }

    pub fn value_stream(id: ObjectId) -> Self {
        Self {
            kind: MapScopeKind::ValueStream,
            id: Some(id),
        }
    }

    pub fn portfolio(id: ObjectId) -> Self {
        Self {
            kind: MapScopeKind::Portfolio,
            id: Some(id),
        }
    }

    pub fn product(id: ObjectId) -> Self {
        Self {
            kind: MapScopeKind::Product,
            id: Some(id),
        }
    }

    pub fn application(id: ObjectId) -> Self {
        Self {
            kind: MapScopeKind::Application,
            id: Some(id),
        }
    }

    pub fn node(id: ObjectId) -> Self {
        Self {
            kind: MapScopeKind::Node,
            id: Some(id),
        }
    }

    /// Forme courte utilisée dans les liens : `ENTERPRISE` ou `KIND:id`.
    pub fn to_param(self) -> String {
        match (self.kind, self.id) {
            (MapScopeKind::Enterprise, _) => "ENTERPRISE".into(),
            (kind, Some(id)) => format!("{}:{id}", kind.as_str()),
            (kind, None) => kind.as_str().into(),
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if value.is_empty() {
            return Some(Self::enterprise());
        }
        if let Some((kind, id)) = value.split_once(':') {
            let kind = MapScopeKind::parse(kind)?;
            let id = id.parse::<ObjectId>().ok()?;
            if kind == MapScopeKind::Enterprise {
                return None;
            }
            return Some(Self { kind, id: Some(id) });
        }
        match MapScopeKind::parse(value) {
            Some(MapScopeKind::Enterprise) => Some(Self::enterprise()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapFilter {
    pub product_kinds: Vec<ProductKind>,
    pub lifecycles: Vec<LifecycleState>,
    pub criticalities: Vec<Criticality>,
    pub team_ids: Vec<ObjectId>,
    pub business_unit_ids: Vec<ObjectId>,
    pub site_ids: Vec<ObjectId>,
    pub interface_levels: Vec<InterfaceLevel>,
    pub interface_kinds: Vec<InterfaceKind>,
    pub exposures: Vec<InterfaceExposure>,
    pub include_external: bool,
    pub include_expired: bool,
}

impl Default for MapFilter {
    fn default() -> Self {
        Self {
            product_kinds: vec![],
            lifecycles: vec![],
            criticalities: vec![],
            team_ids: vec![],
            business_unit_ids: vec![],
            site_ids: vec![],
            interface_levels: vec![],
            interface_kinds: vec![],
            exposures: vec![],
            include_external: true,
            include_expired: false,
        }
    }
}

impl MapFilter {
    pub fn is_empty(&self) -> bool {
        self.product_kinds.is_empty()
            && self.lifecycles.is_empty()
            && self.criticalities.is_empty()
            && self.team_ids.is_empty()
            && self.business_unit_ids.is_empty()
            && self.site_ids.is_empty()
            && self.interface_levels.is_empty()
            && self.interface_kinds.is_empty()
            && self.exposures.is_empty()
            && self.include_external
            && !self.include_expired
    }

    /// Lit un paramètre `filter` de lien profond (C-10 §9).
    ///
    /// Syntaxe : `clé:valeur` séparés par des virgules. Les clés inconnues et
    /// les valeurs invalides sont ignorées : un lien partagé ne casse jamais la
    /// carte. Les clés acceptées sont `kind`, `lifecycle`, `criticality`,
    /// `team`, `bu`, `domain` (alias de `bu`), `interface-level`,
    /// `interface-kind`, `exposure`, `external` et `expired`.
    pub fn from_param(value: &str) -> Self {
        let mut filter = Self::default();
        for clause in value.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (key, raw) = clause.split_once(':').unwrap_or((clause, ""));
            let raw = raw.trim();
            match key.trim().to_ascii_lowercase().as_str() {
                "kind" | "product-kind" | "productkind" => {
                    if let Some(kind) = ProductKind::parse(raw) {
                        filter.product_kinds.push(kind);
                    }
                }
                "lifecycle" => {
                    if let Some(lifecycle) = LifecycleState::parse(raw) {
                        filter.lifecycles.push(lifecycle);
                    }
                }
                "criticality" => {
                    if let Some(criticality) = Criticality::parse(raw) {
                        filter.criticalities.push(criticality);
                    }
                }
                "team" => {
                    if let Ok(id) = raw.parse::<ObjectId>() {
                        filter.team_ids.push(id);
                    }
                }
                "bu" | "business-unit" | "businessunit" | "domain" | "business-domain"
                | "businessdomain" => {
                    if let Ok(id) = raw.parse::<ObjectId>() {
                        filter.business_unit_ids.push(id);
                    }
                }
                "site" | "geography" | "geo" => {
                    if let Ok(id) = raw.parse::<ObjectId>() {
                        filter.site_ids.push(id);
                    }
                }
                "level" | "interface-level" | "interfacelevel" => {
                    if let Some(level) = InterfaceLevel::parse(raw) {
                        filter.interface_levels.push(level);
                    }
                }
                "interface-kind" | "interfacekind" => {
                    if let Some(kind) = InterfaceKind::parse(raw) {
                        filter.interface_kinds.push(kind);
                    }
                }
                "exposure" => {
                    if let Some(exposure) = InterfaceExposure::parse(raw) {
                        filter.exposures.push(exposure);
                    }
                }
                "external" => {
                    filter.include_external = !matches!(
                        raw.to_ascii_lowercase().as_str(),
                        "false" | "0" | "no" | "exclude"
                    );
                }
                "expired" => {
                    filter.include_expired = matches!(
                        raw.to_ascii_lowercase().as_str(),
                        "true" | "1" | "yes" | "include"
                    );
                }
                _ => {}
            }
        }
        filter
    }

    /// Forme canonique du filtre pour un lien profond, `None` si vide.
    pub fn to_param(&self) -> Option<String> {
        let mut clauses = Vec::new();
        for kind in &self.product_kinds {
            clauses.push(format!("kind:{}", kind.as_str()));
        }
        for lifecycle in &self.lifecycles {
            clauses.push(format!("lifecycle:{}", lifecycle.as_str()));
        }
        for criticality in &self.criticalities {
            clauses.push(format!("criticality:{}", criticality.as_str()));
        }
        for id in &self.team_ids {
            clauses.push(format!("team:{id}"));
        }
        for id in &self.business_unit_ids {
            clauses.push(format!("bu:{id}"));
        }
        for id in &self.site_ids {
            clauses.push(format!("site:{id}"));
        }
        for level in &self.interface_levels {
            clauses.push(format!("interface-level:{}", level.as_str()));
        }
        for kind in &self.interface_kinds {
            clauses.push(format!("interface-kind:{}", kind.as_str()));
        }
        for exposure in &self.exposures {
            clauses.push(format!("exposure:{}", exposure.as_str()));
        }
        if !self.include_external {
            clauses.push("external:false".into());
        }
        if self.include_expired {
            clauses.push("expired:true".into());
        }
        if clauses.is_empty() {
            None
        } else {
            Some(clauses.join(","))
        }
    }

    fn accepts_product(&self, data: &MapDataset, product: &Product) -> bool {
        (self.product_kinds.is_empty() || self.product_kinds.contains(&product.kind))
            && (self.lifecycles.is_empty() || self.lifecycles.contains(&product.lifecycle))
            && (self.criticalities.is_empty() || self.criticalities.contains(&product.criticality))
            && (self.team_ids.is_empty()
                || product
                    .accountable_team_id
                    .is_some_and(|id| self.team_ids.contains(&id)))
            && (self.business_unit_ids.is_empty()
                || product
                    .business_unit_id
                    .is_some_and(|id| self.business_unit_ids.contains(&id)))
            && (self.site_ids.is_empty() || data.product_in_sites(product, &self.site_ids))
    }

    fn accepts_interface(&self, interface: &MapInterface) -> bool {
        (self.interface_levels.is_empty() || self.interface_levels.contains(&interface.level))
            && (self.interface_kinds.is_empty() || self.interface_kinds.contains(&interface.kind))
            && (self.exposures.is_empty() || self.exposures.contains(&interface.exposure))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapQuery {
    pub scope: MapScope,
    pub level: MapLevel,
    pub lenses: Vec<MapLens>,
    pub date: Option<String>,
    pub focus: Vec<ObjectId>,
    pub filters: MapFilter,
    pub mode: MapMode,
    /// Légende de lien partagé (C-06 §4.1).
    #[serde(default)]
    pub caption: Option<String>,
    /// Un scope d'URL inconnu a été remplacé par `ENTERPRISE` ; `MAP-ERR-001`
    /// doit être signalé par la projection.
    #[serde(default)]
    pub unknown_scope: bool,
    /// Quartiers dont les liaisons partent des objets enfants. Vide par
    /// défaut : chaque quartier porte les liaisons de ses enfants et masque
    /// les liaisons internes. État de lecture local, non sérialisé en URL.
    #[serde(default)]
    pub expanded_districts: Vec<String>,
}

impl Default for MapQuery {
    fn default() -> Self {
        Self {
            scope: MapScope::enterprise(),
            level: MapLevel::Enterprise,
            lenses: vec![MapLens::Value],
            date: None,
            focus: vec![],
            filters: MapFilter::default(),
            mode: MapMode::Read,
            caption: None,
            unknown_scope: false,
            expanded_districts: vec![],
        }
    }
}

impl MapQuery {
    /// Requête par défaut de la carte (`/map`) : l'entreprise lue par ses value streams.
    ///
    /// La carte n'est plus l'accueil depuis D-025 : l'accueil est le catalogue
    /// produits. Un lien profond qui précise `scope`, `level` ou `lens` reste
    /// prioritaire.
    pub fn map_default() -> Self {
        Self {
            scope: MapScope::enterprise(),
            level: MapLevel::Enterprise,
            lenses: vec![MapLens::Value],
            date: None,
            focus: vec![],
            filters: MapFilter::default(),
            mode: MapMode::Read,
            caption: None,
            unknown_scope: false,
            expanded_districts: vec![],
        }
    }

    pub fn enterprise() -> Self {
        Self::default()
    }

    pub fn level(mut self, level: MapLevel) -> Self {
        self.level = level;
        self.lenses = vec![MapLens::default_for(level)];
        self
    }

    pub fn at_scope(mut self, scope: MapScope) -> Self {
        self.scope = scope;
        self
    }

    pub fn with_lens(mut self, lens: MapLens) -> Self {
        if !self.lenses.contains(&lens) {
            self.lenses.push(lens);
        }
        self
    }

    pub fn with_date(mut self, date: impl Into<String>) -> Self {
        self.date = Some(date.into());
        self
    }

    pub fn with_focus(mut self, focus: Vec<ObjectId>) -> Self {
        self.focus = focus;
        self
    }

    pub fn edit(mut self) -> Self {
        self.mode = MapMode::Edit;
        self
    }

    pub fn primary_lens(&self) -> MapLens {
        self.lenses
            .first()
            .copied()
            .unwrap_or_else(|| MapLens::default_for(self.level))
    }

    /// Normalise la requête et retourne les codes de correction (`MAP-00x`).
    ///
    /// Aucune erreur n'est fatale : un périmètre inconnu retombe sur
    /// l'entreprise, un niveau incompatible sur le niveau le plus proche, une
    /// lentille indisponible est retirée. Le lien reste toujours exploitable.
    pub fn normalized(&self, data: &MapDataset) -> (MapQuery, Vec<MapAnomaly>) {
        let mut anomalies = Vec::new();
        let mut query = self.clone();

        let scope_ok = match query.scope.kind {
            MapScopeKind::Enterprise => true,
            MapScopeKind::ValueStream => query
                .scope
                .id
                .is_some_and(|id| data.value_streams.iter().any(|v| v.id == id)),
            MapScopeKind::Portfolio => query
                .scope
                .id
                .is_some_and(|id| data.portfolios.iter().any(|p| p.id == id)),
            MapScopeKind::Product => query
                .scope
                .id
                .is_some_and(|id| data.products.iter().any(|p| p.id == id)),
            MapScopeKind::Application => query
                .scope
                .id
                .is_some_and(|id| data.applications.iter().any(|p| p.id == id)),
            MapScopeKind::Node => query
                .scope
                .id
                .is_some_and(|id| data.nodes.iter().any(|p| p.id == id)),
        };
        if query.unknown_scope {
            anomalies.push(MapAnomaly::new(
                "MAP-ERR-001",
                "Périmètre inconnu : retour à la carte de l'entreprise.",
                false,
                query.scope.id,
            ));
            query.unknown_scope = false;
        }
        if !scope_ok {
            anomalies.push(MapAnomaly::new(
                "MAP-ERR-001",
                "Périmètre inconnu : retour à la carte de l'entreprise.",
                false,
                query.scope.id,
            ));
            query.scope = MapScope::enterprise();
        }

        if !query.level.compatible_with(query.scope.kind) {
            let closest = MapLevel::closest_for(query.scope.kind);
            anomalies.push(MapAnomaly::new(
                "MAP-ERR-002",
                format!(
                    "Niveau {} incompatible avec le périmètre : niveau {} appliqué.",
                    query.level.as_str(),
                    closest.as_str()
                ),
                false,
                query.scope.id,
            ));
            query.level = closest;
        }

        if query.lenses.is_empty() {
            query.lenses = vec![MapLens::default_for(query.level)];
        }
        let mut kept = Vec::new();
        for lens in query.lenses {
            if lens.available_at(query.level) {
                if !kept.contains(&lens) {
                    kept.push(lens);
                }
            } else {
                anomalies.push(MapAnomaly::new(
                    "MAP-ERR-004",
                    lens.unavailable_reason(query.level).unwrap_or_default(),
                    false,
                    None,
                ));
            }
        }
        if kept.is_empty() {
            kept.push(MapLens::default_for(query.level));
        }
        query.lenses = kept;

        if let Some(date) = &query.date {
            if !is_valid_date(date) {
                anomalies.push(MapAnomaly::new(
                    "MAP-ERR-006",
                    format!("Date illisible « {date} » : carte sans curseur temporel."),
                    false,
                    None,
                ));
                query.date = None;
            }
        }

        (query, anomalies)
    }

    /// Construit une requête depuis les paramètres d'un lien profond.
    pub fn from_params(
        scope: &str,
        level: &str,
        lens: &str,
        date: Option<&str>,
        focus: &str,
        filter: Option<&str>,
        _mode: &str,
    ) -> Self {
        let parsed_scope = MapScope::parse(scope);
        let unknown_scope = parsed_scope.is_none();
        let scope = parsed_scope.unwrap_or_default();
        let level = MapLevel::parse(level).unwrap_or_else(|| MapLevel::closest_for(scope.kind));
        let lenses: Vec<MapLens> = lens.split(',').filter_map(MapLens::parse).collect();
        let lenses = if lenses.is_empty() {
            vec![MapLens::default_for(level)]
        } else {
            lenses
        };
        let focus = focus
            .split(',')
            .filter_map(|value| value.trim().parse::<ObjectId>().ok())
            .collect();
        Self {
            scope,
            level,
            lenses,
            date: date.map(|value| value.to_string()),
            focus,
            filters: filter.map(MapFilter::from_param).unwrap_or_default(),
            mode: MapMode::Read,
            caption: None,
            unknown_scope,
            expanded_districts: vec![],
        }
    }

    /// Forme canonique du lien profond (`MAP-009`).
    pub fn to_query_string(&self) -> String {
        let mut parts = Vec::new();
        parts.push(format!("scope={}", self.scope.to_param()));
        parts.push(format!("level={}", self.level.as_str()));
        parts.push(format!(
            "lens={}",
            self.lenses
                .iter()
                .map(|lens| lens.as_str())
                .collect::<Vec<_>>()
                .join(",")
        ));
        if let Some(date) = &self.date {
            parts.push(format!("date={}", encode(date)));
        }
        if !self.focus.is_empty() {
            parts.push(format!(
                "focus={}",
                self.focus
                    .iter()
                    .map(|id| id.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        if let Some(filter) = self.filters.to_param() {
            parts.push(format!("filter={}", encode(&filter)));
        }
        if let Some(caption) = &self.caption {
            parts.push(format!("caption={}", encode(caption)));
        }
        parts.join("&")
    }
}

fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Date utilisable par le curseur : `AAAA-MM-JJ` ou RFC 3339.
pub fn is_valid_date(value: &str) -> bool {
    let value = value.trim();
    if value.len() < 10 {
        return false;
    }
    let head = &value[..10];
    let mut parts = head.split('-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<i32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    (1..=12).contains(&month) && (1..=31).contains(&day) && (1900..=2400).contains(&year)
}

fn semver_key(value: &str) -> (u64, u64, u64) {
    let mut parts = value.split('.');
    (
        parts.next().and_then(|part| part.parse().ok()).unwrap_or(0),
        parts.next().and_then(|part| part.parse().ok()).unwrap_or(0),
        parts.next().and_then(|part| part.parse().ok()).unwrap_or(0),
    )
}

fn date_only(value: &str) -> &str {
    let value = value.trim();
    if value.len() >= 10 {
        &value[..10]
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// Objets natifs (C-10 §4)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub id: ObjectId,
    pub name: String,
    pub kind: ProductKind,
    pub lifecycle: LifecycleState,
    pub criticality: Criticality,
    pub parent_product_id: Option<ObjectId>,
    /// Business unit d'appartenance (une seule par produit, facultative).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_unit_id: Option<ObjectId>,
    pub portfolio_ids: Vec<ObjectId>,
    pub accountable_team_id: Option<ObjectId>,
    pub contributing_team_ids: Vec<ObjectId>,
    pub primary_value_stream_id: Option<ObjectId>,
    pub primary_portfolio_id: Option<ObjectId>,
    pub value_proposition: String,
    pub capability_ids: Vec<ObjectId>,
    pub application_ids: Vec<ObjectId>,
    pub revision: u64,
}

impl Product {
    /// Identifiant de quartier d'accueil à L0 (`PRD-033`).
    pub fn home_district(&self) -> Option<ObjectId> {
        self.primary_value_stream_id.or(self.primary_portfolio_id)
    }

    pub fn is_platform(&self) -> bool {
        self.kind == ProductKind::Platform
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Team {
    pub id: ObjectId,
    pub name: String,
    pub topology: TeamTopology,
    pub mission: String,
    pub interaction_modes: Vec<TeamInteractionMode>,
    /// Utilisateurs membres de l'équipe (Option B). L'appartenance alimente
    /// « Mes responsabilités » sans créer de propriété individuelle.
    #[serde(default)]
    pub member_user_ids: Vec<String>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValueStream {
    pub id: ObjectId,
    pub name: String,
    pub value_proposition: String,
    pub stage_ids: Vec<ObjectId>,
    pub owner_team_id: Option<ObjectId>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValueStreamStage {
    pub id: ObjectId,
    pub value_stream_id: ObjectId,
    pub name: String,
    pub order: u32,
    pub value_item: String,
    pub capability_ids: Vec<ObjectId>,
    pub product_ids: Vec<ObjectId>,
    pub process_ids: Vec<ObjectId>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Capability {
    pub id: ObjectId,
    pub name: String,
    pub parent_id: Option<ObjectId>,
    pub level: u32,
    pub maturity: Option<u8>,
    pub criticality: Criticality,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Application {
    pub id: ObjectId,
    pub name: String,
    pub kind: ApplicationKind,
    pub lifecycle: LifecycleState,
    pub criticality: Criticality,
    pub operating_team_id: Option<ObjectId>,
    pub component_ids: Vec<ObjectId>,
    pub data_object_ids: Vec<ObjectId>,
    pub node_ids: Vec<ObjectId>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationComponent {
    pub id: ObjectId,
    pub application_id: ObjectId,
    pub name: String,
    pub kind: ComponentKind,
    pub interface_ids: Vec<ObjectId>,
    pub data_object_ids: Vec<ObjectId>,
    pub revision: u64,
}

/// Interface native de la carte.
///
/// Le type historique `Interface` du MVP3 reste le binding de métamodèle ; ce
/// type-ci porte le niveau de navigation, l'exposition et le fournisseur
/// polymorphe exigés par C-10.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapInterface {
    pub id: ObjectId,
    pub name: String,
    pub level: InterfaceLevel,
    pub category: InterfaceCategory,
    pub kind: InterfaceKind,
    pub provider_object_id: ObjectId,
    pub provider_product_id: Option<ObjectId>,
    pub exposure: InterfaceExposure,
    pub criticality: Criticality,
    pub data_classification: Option<DataClassification>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapInterfaceVersion {
    pub id: ObjectId,
    pub interface_id: ObjectId,
    pub semantic_version: String,
    pub publication_status: PublicationState,
    pub available_from: Option<String>,
    pub available_until: Option<String>,
    pub breaking_change: bool,
    pub contract_type: Option<ContractType>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InterfaceConsumption {
    pub id: ObjectId,
    pub interface_version_id: ObjectId,
    pub consumer_object_id: ObjectId,
    pub criticality: Criticality,
    pub since: Option<String>,
    pub until: Option<String>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TechnologyNode {
    pub id: ObjectId,
    pub name: String,
    pub kind: TechnologyNodeKind,
    pub environment: Option<Environment>,
    pub provider_team_id: Option<ObjectId>,
    pub parent_node_id: Option<ObjectId>,
    #[serde(default)]
    pub site_id: Option<ObjectId>,
    pub application_ids: Vec<ObjectId>,
    pub lifecycle: LifecycleState,
    pub revision: u64,
}

// Géographie : région, pays, ville, site, datacenter ou cloud.
string_enum!(SiteKind {
    Region => "REGION" => "Région",
    Country => "COUNTRY" => "Pays",
    City => "CITY" => "Ville",
    Site => "SITE" => "Site",
    Datacenter => "DATACENTER" => "Datacenter",
    Cloud => "CLOUD" => "Cloud",
} default Site);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub id: ObjectId,
    pub name: String,
    pub kind: SiteKind,
    pub description: String,
    #[serde(default)]
    pub parent_site_id: Option<ObjectId>,
    pub revision: u64,
}

/// Domaine : unité d'organisation du portefeuille (ex-business unit).
///
/// Ce n'est ni une société juridique, ni une classification de connaissance,
/// ni un value stream : c'est l'axe « qui porte le portefeuille dans
/// l'organisation ».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessUnit {
    pub id: ObjectId,
    pub name: String,
    pub description: String,
    pub parent_id: Option<ObjectId>,
    pub revision: u64,
}

/// Rattachement d'une business unit à une géographie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessUnitSite {
    pub business_unit_id: ObjectId,
    pub site_id: ObjectId,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Portfolio {
    pub id: ObjectId,
    pub name: String,
    pub kind: PortfolioKind,
    pub product_ids: Vec<ObjectId>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Initiative {
    pub id: ObjectId,
    pub name: String,
    pub kind: InitiativeKind,
    pub start: String,
    pub end: Option<String>,
    pub product_ids: Vec<ObjectId>,
    pub application_ids: Vec<ObjectId>,
    pub interface_ids: Vec<ObjectId>,
    pub revision: u64,
}

/// Ancre persistée par objet et par niveau (`MAP-020`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapAnchor {
    pub object_id: ObjectId,
    pub level: MapLevel,
    pub district_id: Option<String>,
    pub x: f64,
    pub y: f64,
    pub pinned: bool,
    pub updated_at: String,
    pub revision: u64,
}

/// Cadre manuel d'un groupe authored, exprimé en coordonnées de carte.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MapGroupBounds {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Groupe visuel authored : un nom et des objets à encadrer au même niveau.
///
/// Le groupe ne déplace aucun nœud et ne remplace pas les quartiers dérivés :
/// la projection calcule une boîte englobante autour des nœuds visibles, ou
/// utilise le cadre manuel persisté si l'utilisateur l'a redimensionné.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapGroup {
    pub id: ObjectId,
    pub name: String,
    pub level: MapLevel,
    pub object_ids: Vec<ObjectId>,
    #[serde(default)]
    pub bounds: Option<MapGroupBounds>,
    /// Vrai quand les liaisons sont portées par les objets du groupe au lieu
    /// du cadre englobant. Faux par défaut : le groupe porte les liaisons de
    /// ses enfants et masque les liaisons internes.
    #[serde(default)]
    pub show_child_links: bool,
    pub revision: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MapDataset {
    #[serde(default)]
    pub products: Vec<Product>,
    #[serde(default)]
    pub teams: Vec<Team>,
    #[serde(default)]
    pub value_streams: Vec<ValueStream>,
    #[serde(default)]
    pub stages: Vec<ValueStreamStage>,
    #[serde(default)]
    pub capabilities: Vec<Capability>,
    #[serde(default)]
    pub applications: Vec<Application>,
    #[serde(default)]
    pub components: Vec<ApplicationComponent>,
    #[serde(default)]
    pub interfaces: Vec<MapInterface>,
    #[serde(default)]
    pub versions: Vec<MapInterfaceVersion>,
    #[serde(default)]
    pub consumptions: Vec<InterfaceConsumption>,
    #[serde(default)]
    pub nodes: Vec<TechnologyNode>,
    #[serde(default)]
    pub sites: Vec<Site>,
    #[serde(default)]
    pub business_unit_sites: Vec<BusinessUnitSite>,
    #[serde(default)]
    pub business_units: Vec<BusinessUnit>,
    #[serde(default)]
    pub portfolios: Vec<Portfolio>,
    #[serde(default)]
    pub initiatives: Vec<Initiative>,
    #[serde(default)]
    pub anchors: Vec<MapAnchor>,
    #[serde(default)]
    pub groups: Vec<MapGroup>,
    /// Vrai quand la carte contient le référentiel d'exemple chargé depuis
    /// l'état vide. Ce marqueur permet de proposer un retour à un référentiel
    /// vierge sans confondre les données de l'utilisateur avec l'exemple.
    #[serde(default)]
    pub demo: bool,
    #[serde(default)]
    pub revision: u64,
}

impl MapDataset {
    pub fn is_empty(&self) -> bool {
        self.products.is_empty()
            && self.teams.is_empty()
            && self.value_streams.is_empty()
            && self.stages.is_empty()
            && self.capabilities.is_empty()
            && self.applications.is_empty()
            && self.components.is_empty()
            && self.interfaces.is_empty()
            && self.versions.is_empty()
            && self.consumptions.is_empty()
            && self.nodes.is_empty()
            && self.business_units.is_empty()
            && self.portfolios.is_empty()
            && self.initiatives.is_empty()
    }

    pub fn product(&self, id: ObjectId) -> Option<&Product> {
        self.products.iter().find(|p| p.id == id)
    }

    pub fn team(&self, id: ObjectId) -> Option<&Team> {
        self.teams.iter().find(|t| t.id == id)
    }

    /// Équipes dont l'utilisateur est membre (Option B).
    pub fn teams_of_user(&self, user_id: &str) -> Vec<&Team> {
        self.teams
            .iter()
            .filter(|team| team.member_user_ids.iter().any(|member| member == user_id))
            .collect()
    }

    pub fn is_team_member(&self, team_id: ObjectId, user_id: &str) -> bool {
        self.team(team_id)
            .is_some_and(|team| team.member_user_ids.iter().any(|member| member == user_id))
    }

    /// Objets dont l'utilisateur porte une responsabilité via ses équipes.
    ///
    /// La responsabilité reste portée par l'équipe : cette méthode ne fait que
    /// dériver une lecture pour « Mes responsabilités » (Option B).
    pub fn responsibility_object_ids(&self, user_id: &str) -> BTreeSet<ObjectId> {
        let team_ids: BTreeSet<ObjectId> = self
            .teams_of_user(user_id)
            .into_iter()
            .map(|team| team.id)
            .collect();
        let mut ids = BTreeSet::new();
        if team_ids.is_empty() {
            return ids;
        }
        for team_id in &team_ids {
            ids.insert(*team_id);
        }
        for product in &self.products {
            if product
                .accountable_team_id
                .is_some_and(|id| team_ids.contains(&id))
                || product
                    .contributing_team_ids
                    .iter()
                    .any(|id| team_ids.contains(id))
            {
                ids.insert(product.id);
            }
        }
        for stream in &self.value_streams {
            if stream
                .owner_team_id
                .is_some_and(|id| team_ids.contains(&id))
            {
                ids.insert(stream.id);
            }
        }
        for application in &self.applications {
            if application
                .operating_team_id
                .is_some_and(|id| team_ids.contains(&id))
            {
                ids.insert(application.id);
            }
        }
        for node in &self.nodes {
            if node
                .provider_team_id
                .is_some_and(|id| team_ids.contains(&id))
            {
                ids.insert(node.id);
            }
        }
        ids
    }

    pub fn value_stream(&self, id: ObjectId) -> Option<&ValueStream> {
        self.value_streams.iter().find(|v| v.id == id)
    }

    pub fn stage(&self, id: ObjectId) -> Option<&ValueStreamStage> {
        self.stages.iter().find(|s| s.id == id)
    }

    pub fn capability(&self, id: ObjectId) -> Option<&Capability> {
        self.capabilities.iter().find(|c| c.id == id)
    }

    /// Sous-capacités directes et indirectes, dans l'ordre de l'arbre.
    ///
    /// La remontée est bornée par l'ensemble des capacités visitées : un
    /// snapshot importé avec un cycle ne peut pas bloquer l'UI.
    pub fn capability_descendants(&self, id: ObjectId) -> Vec<&Capability> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut queue = vec![id];
        while let Some(parent_id) = queue.pop() {
            for capability in self
                .capabilities
                .iter()
                .filter(|capability| capability.parent_id == Some(parent_id))
            {
                if seen.insert(capability.id) {
                    out.push(capability);
                    queue.push(capability.id);
                }
            }
        }
        out
    }

    pub fn application(&self, id: ObjectId) -> Option<&Application> {
        self.applications.iter().find(|a| a.id == id)
    }

    pub fn component(&self, id: ObjectId) -> Option<&ApplicationComponent> {
        self.components.iter().find(|c| c.id == id)
    }

    pub fn interface(&self, id: ObjectId) -> Option<&MapInterface> {
        self.interfaces.iter().find(|i| i.id == id)
    }

    pub fn interface_version(&self, id: ObjectId) -> Option<&MapInterfaceVersion> {
        self.versions.iter().find(|v| v.id == id)
    }

    pub fn node(&self, id: ObjectId) -> Option<&TechnologyNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn domain(&self, id: ObjectId) -> Option<&BusinessUnit> {
        self.business_units.iter().find(|d| d.id == id)
    }

    pub fn business_unit(&self, id: ObjectId) -> Option<&BusinessUnit> {
        self.business_units.iter().find(|unit| unit.id == id)
    }

    pub fn site(&self, id: ObjectId) -> Option<&Site> {
        self.sites.iter().find(|site| site.id == id)
    }

    pub fn business_unit_site(&self, business_unit_id: ObjectId) -> Option<ObjectId> {
        self.business_unit_sites
            .iter()
            .find(|link| link.business_unit_id == business_unit_id)
            .map(|link| link.site_id)
    }

    pub fn business_unit_sites(&self, business_unit_id: ObjectId) -> Vec<ObjectId> {
        self.business_unit_sites
            .iter()
            .filter(|link| link.business_unit_id == business_unit_id)
            .map(|link| link.site_id)
            .collect()
    }

    pub fn product_site(&self, product: &Product) -> Option<ObjectId> {
        product
            .business_unit_id
            .and_then(|id| self.business_unit_site(id))
    }

    /// Géographies d'un produit : celle de sa business unit et celles des
    /// nœuds sur lesquels ses applications sont déployées.
    pub fn product_sites(&self, product: &Product) -> BTreeSet<ObjectId> {
        let mut sites = BTreeSet::new();
        if let Some(business_unit_id) = product.business_unit_id {
            for link in self
                .business_unit_sites
                .iter()
                .filter(|link| link.business_unit_id == business_unit_id)
            {
                sites.insert(link.site_id);
            }
        }
        for application_id in &product.application_ids {
            if let Some(application) = self.application(*application_id) {
                for node_id in &application.node_ids {
                    if let Some(site) = self.node(*node_id).and_then(|node| node.site_id) {
                        sites.insert(site);
                    }
                }
            }
        }
        sites
    }

    pub fn product_has_site(&self, product: &Product, site: ObjectId) -> bool {
        self.product_sites(product).contains(&site)
    }

    pub fn product_in_sites(&self, product: &Product, sites: &[ObjectId]) -> bool {
        sites.is_empty()
            || self
                .product_sites(product)
                .iter()
                .any(|id| sites.contains(id))
    }

    /// Business units parentes, de la plus proche à la racine.
    ///
    /// La remontée est bornée par l'ensemble des unités visitées : un snapshot
    /// importé avec un cycle ne peut pas bloquer l'UI.
    pub fn business_unit_ancestors(&self, id: ObjectId) -> Vec<&BusinessUnit> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut cursor = self.business_unit(id).and_then(|unit| unit.parent_id);
        while let Some(parent_id) = cursor {
            if !seen.insert(parent_id) {
                break;
            }
            let Some(parent) = self.business_unit(parent_id) else {
                break;
            };
            out.push(parent);
            cursor = parent.parent_id;
        }
        out
    }

    /// Descendants directs et indirects, dans l'ordre de l'arbre.
    pub fn business_unit_descendants(&self, id: ObjectId) -> Vec<&BusinessUnit> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut queue = vec![id];
        while let Some(parent_id) = queue.pop() {
            for unit in self
                .business_units
                .iter()
                .filter(|unit| unit.parent_id == Some(parent_id))
            {
                if seen.insert(unit.id) {
                    out.push(unit);
                    queue.push(unit.id);
                }
            }
        }
        out
    }

    /// Profondeur hiérarchique (0 pour une racine).
    pub fn business_unit_depth(&self, id: ObjectId) -> usize {
        self.business_unit_ancestors(id).len()
    }

    /// Vrai si le nom est libre, hors l'unité `except` (comparaison insensible
    /// à la casse, espaces de bord ignorés).
    pub fn business_unit_name_available(&self, name: &str, except: Option<ObjectId>) -> bool {
        let name = name.trim();
        !name.is_empty()
            && !self
                .business_units
                .iter()
                .any(|unit| Some(unit.id) != except && unit.name.eq_ignore_ascii_case(name))
    }

    /// Aplatit la forêt des business units : racines alphabétiques, enfants
    /// sous leur parente. Les unités orphelines ou cycliques sont ajoutées en
    /// fin de liste pour rester visibles et réparables.
    pub fn business_units_in_tree_order(&self) -> Vec<(&BusinessUnit, usize)> {
        fn sort_units(units: &mut [&BusinessUnit]) {
            units.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        }

        fn collect<'a>(
            data: &'a MapDataset,
            unit: &'a BusinessUnit,
            depth: usize,
            visited: &mut BTreeSet<ObjectId>,
            out: &mut Vec<(&'a BusinessUnit, usize)>,
        ) {
            if !visited.insert(unit.id) {
                return;
            }
            out.push((unit, depth));
            let mut children: Vec<&BusinessUnit> = data
                .business_units
                .iter()
                .filter(|child| child.parent_id == Some(unit.id))
                .collect();
            sort_units(&mut children);
            for child in children {
                collect(data, child, depth + 1, visited, out);
            }
        }

        let mut out = Vec::new();
        let mut visited = BTreeSet::new();
        let mut roots: Vec<&BusinessUnit> = self
            .business_units
            .iter()
            .filter(|unit| {
                unit.parent_id
                    .is_none_or(|parent_id| self.business_unit(parent_id).is_none())
            })
            .collect();
        sort_units(&mut roots);
        for root in roots {
            collect(self, root, 0, &mut visited, &mut out);
        }
        let mut remaining: Vec<&BusinessUnit> = self
            .business_units
            .iter()
            .filter(|unit| !visited.contains(&unit.id))
            .collect();
        sort_units(&mut remaining);
        for unit in remaining {
            out.push((unit, 0));
        }
        out
    }

    pub fn portfolio(&self, id: ObjectId) -> Option<&Portfolio> {
        self.portfolios.iter().find(|p| p.id == id)
    }

    pub fn versions_of(&self, interface_id: ObjectId) -> Vec<&MapInterfaceVersion> {
        let mut versions: Vec<&MapInterfaceVersion> = self
            .versions
            .iter()
            .filter(|v| v.interface_id == interface_id)
            .collect();
        versions
            .sort_by(|a, b| semver_key(&b.semantic_version).cmp(&semver_key(&a.semantic_version)));
        versions
    }

    pub fn latest_version(&self, interface_id: ObjectId) -> Option<&MapInterfaceVersion> {
        self.versions_of(interface_id).into_iter().next()
    }

    pub fn consumptions_of_interface(&self, interface_id: ObjectId) -> Vec<&InterfaceConsumption> {
        let version_ids: BTreeSet<ObjectId> = self
            .versions
            .iter()
            .filter(|v| v.interface_id == interface_id)
            .map(|v| v.id)
            .collect();
        self.consumptions
            .iter()
            .filter(|c| version_ids.contains(&c.interface_version_id))
            .collect()
    }

    pub fn applications_of_product(&self, product_id: ObjectId) -> Vec<&Application> {
        let Some(product) = self.product(product_id) else {
            return vec![];
        };
        self.applications
            .iter()
            .filter(|app| product.application_ids.contains(&app.id))
            .collect()
    }

    pub fn products_using_application(&self, application_id: ObjectId) -> Vec<&Product> {
        self.products
            .iter()
            .filter(|product| product.application_ids.contains(&application_id))
            .collect()
    }

    /// Vrai si le produit expose au moins une interface non interne, directement
    /// ou via une de ses applications/composants (`PRD-007`).
    pub fn product_exposes_interface(&self, product: &Product) -> bool {
        self.interfaces.iter().any(|interface| {
            if interface.exposure == InterfaceExposure::Internal {
                return false;
            }
            if interface.provider_product_id == Some(product.id)
                || interface.provider_object_id == product.id
            {
                return true;
            }
            if product
                .application_ids
                .contains(&interface.provider_object_id)
            {
                return true;
            }
            self.component(interface.provider_object_id)
                .is_some_and(|component| {
                    product.application_ids.contains(&component.application_id)
                })
        })
    }

    pub fn products_of_team(&self, team_id: ObjectId) -> Vec<&Product> {
        self.products
            .iter()
            .filter(|product| product.accountable_team_id == Some(team_id))
            .collect()
    }

    pub fn applications_of_team(&self, team_id: ObjectId) -> Vec<&Application> {
        self.applications
            .iter()
            .filter(|app| app.operating_team_id == Some(team_id))
            .collect()
    }

    pub fn stages_of(&self, value_stream_id: ObjectId) -> Vec<&ValueStreamStage> {
        let mut stages: Vec<&ValueStreamStage> = self
            .stages
            .iter()
            .filter(|stage| stage.value_stream_id == value_stream_id)
            .collect();
        stages.sort_by_key(|stage| stage.order);
        stages
    }

    pub fn interface_provider_label(&self, interface: &MapInterface) -> String {
        self.object_label(interface.provider_object_id)
            .map(|(_, label)| label)
            .unwrap_or_else(|| "Fournisseur inconnu".into())
    }

    /// Nom lisible et type natif d'un objet adressable.
    pub fn object_label(&self, id: ObjectId) -> Option<(MapObjectKind, String)> {
        if let Some(product) = self.product(id) {
            return Some((MapObjectKind::Product, product.name.clone()));
        }
        if let Some(application) = self.application(id) {
            return Some((MapObjectKind::Application, application.name.clone()));
        }
        if let Some(component) = self.component(id) {
            return Some((MapObjectKind::Component, component.name.clone()));
        }
        if let Some(node) = self.node(id) {
            return Some((MapObjectKind::Node, node.name.clone()));
        }
        if let Some(capability) = self.capability(id) {
            return Some((MapObjectKind::Capability, capability.name.clone()));
        }
        if let Some(team) = self.team(id) {
            return Some((MapObjectKind::Team, team.name.clone()));
        }
        if let Some(stage) = self.stage(id) {
            return Some((MapObjectKind::Stage, stage.name.clone()));
        }
        if let Some(interface) = self.interface(id) {
            return Some((MapObjectKind::Interface, interface.name.clone()));
        }
        None
    }

    pub fn product_owning_object(&self, id: ObjectId) -> Option<&Product> {
        if let Some(product) = self.product(id) {
            return Some(product);
        }
        if let Some(application) = self.application(id) {
            return self
                .products
                .iter()
                .find(|product| product.application_ids.contains(&application.id));
        }
        if let Some(component) = self.component(id) {
            let application = self.application(component.application_id)?;
            return self
                .products
                .iter()
                .find(|product| product.application_ids.contains(&application.id));
        }
        None
    }

    pub fn application_of_object(&self, id: ObjectId) -> Option<&Application> {
        if let Some(application) = self.application(id) {
            return Some(application);
        }
        self.component(id)
            .and_then(|component| self.application(component.application_id))
    }

    pub fn node_of_object(&self, id: ObjectId) -> Option<&TechnologyNode> {
        if let Some(node) = self.node(id) {
            return Some(node);
        }
        self.application(id).and_then(|application| {
            application
                .node_ids
                .first()
                .and_then(|node_id| self.node(*node_id))
        })
    }

    pub fn add_revision(&mut self, revision: u64) {
        self.revision = revision;
    }
}

// ---------------------------------------------------------------------------
// Règles et anomalies
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapAnomaly {
    pub code: String,
    pub message: String,
    pub blocking: bool,
    pub object_id: Option<ObjectId>,
}

impl MapAnomaly {
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
        blocking: bool,
        object_id: Option<ObjectId>,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            blocking,
            object_id,
        }
    }

    /// Un signal de complétude décrit un produit encore jeune, pas une
    /// violation de règle. Il ne doit pas être présenté comme une anomalie.
    pub fn is_completeness(&self) -> bool {
        matches!(
            self.code.as_str(),
            "PRD-002" | "PRD-003" | "PRD-032" | "PRD-033"
        )
    }
}

/// Toutes les anomalies de modèle, triées par code puis objet pour rester
/// déterministes (`MAP-012`).
pub fn dataset_anomalies(data: &MapDataset) -> Vec<MapAnomaly> {
    dataset_anomalies_at(data, None)
}

/// Variante datée : permet de signaler une consommation d'interface expirée
/// (`MIG-002`) sans introduire d'horloge implicite dans le module.
pub fn dataset_anomalies_at(data: &MapDataset, at: Option<&str>) -> Vec<MapAnomaly> {
    let mut out = Vec::new();

    for product in &data.products {
        if let Some(issue) = product_issue(data, product) {
            out.push(issue);
        }
        if product.kind == ProductKind::Platform && !data.product_exposes_interface(product) {
            out.push(MapAnomaly::new(
                "PRD-007",
                format!(
                    "Le produit plateforme « {} » n'expose aucune interface aux autres produits.",
                    product.name
                ),
                false,
                Some(product.id),
            ));
        }
        if product.application_ids.is_empty() {
            out.push(MapAnomaly::new(
                "PRD-032",
                format!(
                    "Le produit « {} » n'utilise aucune application.",
                    product.name
                ),
                false,
                Some(product.id),
            ));
        }
        if product.capability_ids.is_empty() {
            out.push(MapAnomaly::new(
                "PRD-003",
                format!(
                    "Le produit « {} » ne réalise aucune capacité.",
                    product.name
                ),
                false,
                Some(product.id),
            ));
        }
        if !product.is_platform() {
            let contributes = data
                .stages
                .iter()
                .any(|stage| stage.product_ids.contains(&product.id));
            if !contributes {
                out.push(MapAnomaly::new(
                    "PRD-002",
                    format!(
                        "Le produit « {} » ne contribue à aucune étape de value stream.",
                        product.name
                    ),
                    false,
                    Some(product.id),
                ));
            }
        }
        if product.home_district().is_none() && !product.is_platform() {
            out.push(MapAnomaly::new(
                "PRD-033",
                format!(
                    "Le produit « {} » n'a pas de value stream principal : il est placé dans « Non rattaché ».",
                    product.name
                ),
                false,
                Some(product.id),
            ));
        }
    }

    for application in &data.applications {
        if application.operating_team_id.is_none() {
            out.push(MapAnomaly::new(
                "PRD-009",
                format!(
                    "L'application « {} » n'a pas d'équipe opératrice.",
                    application.name
                ),
                true,
                Some(application.id),
            ));
        }
        if application.node_ids.is_empty()
            && !matches!(
                application.kind,
                ApplicationKind::Saas | ApplicationKind::External
            )
        {
            out.push(MapAnomaly::new(
                "PRD-022",
                format!(
                    "L'application « {} » n'est déployée sur aucun nœud.",
                    application.name
                ),
                false,
                Some(application.id),
            ));
        }
        if data.products_using_application(application.id).len() > 1 {
            // Signal de couplage assumé (`PRD-006`), jamais une anomalie bloquante.
            out.push(MapAnomaly::new(
                "PRD-006",
                format!(
                    "L'application « {} » est partagée par plusieurs produits ; c'est un couplage à arbitrer.",
                    application.name
                ),
                false,
                Some(application.id),
            ));
        }
    }

    for interface in &data.interfaces {
        if !is_interface_party(data, interface.provider_object_id) {
            out.push(MapAnomaly::new(
                "PRD-024",
                format!(
                    "L'interface « {} » n'a pas de fournisseur résolu.",
                    interface.name
                ),
                true,
                Some(interface.id),
            ));
        }
        let expected_category = match interface.level {
            InterfaceLevel::Business => InterfaceCategory::Business,
            InterfaceLevel::Application => InterfaceCategory::Application,
            InterfaceLevel::Infrastructure => InterfaceCategory::Technical,
        };
        if interface.category != expected_category {
            out.push(MapAnomaly::new(
                "PRD-024",
                format!(
                    "L'interface « {} » a une catégorie incohérente avec son niveau.",
                    interface.name
                ),
                true,
                Some(interface.id),
            ));
        }
        let has_published = data
            .versions_of(interface.id)
            .into_iter()
            .any(|version| version.publication_status == PublicationState::Published);
        if !has_published {
            out.push(MapAnomaly::new(
                "PRD-025",
                format!(
                    "L'interface « {} » n'a aucune version publiée : elle ne peut pas être publiée.",
                    interface.name
                ),
                true,
                Some(interface.id),
            ));
        }
        if interface.level == InterfaceLevel::Infrastructure
            && data.node(interface.provider_object_id).is_none()
        {
            out.push(MapAnomaly::new(
                "PRD-029",
                format!(
                    "L'interface d'infrastructure « {} » doit être fournie par un nœud technique.",
                    interface.name
                ),
                true,
                Some(interface.id),
            ));
        }
        if interface.level == InterfaceLevel::Infrastructure
            && matches!(
                interface.exposure,
                InterfaceExposure::Partner | InterfaceExposure::Public
            )
        {
            out.push(MapAnomaly::new(
                "PRD-029",
                format!(
                    "L'interface d'infrastructure « {} » ne peut pas être exposée au partenaire ou au public.",
                    interface.name
                ),
                true,
                Some(interface.id),
            ));
        }
    }

    for consumption in &data.consumptions {
        if data
            .interface_version(consumption.interface_version_id)
            .is_none()
        {
            out.push(MapAnomaly::new(
                "PRD-026",
                "Une consommation référence une version d'interface inexistante.",
                true,
                None,
            ));
        } else if let Some(date) = at {
            if data
                .interface_version(consumption.interface_version_id)
                .and_then(|version| temporal_status(version, Some(date)))
                .as_deref()
                == Some("EXPIRED")
            {
                out.push(MapAnomaly::new(
                    "MIG-002",
                    "Une consommation référence une version d'interface expirée.",
                    false,
                    Some(consumption.consumer_object_id),
                ));
            }
        }
    }

    for team in &data.teams {
        if team.topology == TeamTopology::Enabling && !data.applications_of_team(team.id).is_empty()
        {
            out.push(MapAnomaly::new(
                "PRD-011",
                format!(
                    "L'équipe enabling « {} » opère une application en propre.",
                    team.name
                ),
                false,
                Some(team.id),
            ));
        }
    }

    for capability in &data.capabilities {
        let realized = data
            .products
            .iter()
            .any(|product| product.capability_ids.contains(&capability.id));
        if !realized {
            out.push(MapAnomaly::new(
                "PRD-018",
                format!(
                    "La capacité « {} » n'est réalisée par aucun produit.",
                    capability.name
                ),
                false,
                Some(capability.id),
            ));
        }
    }

    out.sort_by(|a, b| {
        a.code
            .cmp(&b.code)
            .then_with(|| a.object_id.cmp(&b.object_id))
            .then_with(|| a.message.cmp(&b.message))
    });
    out
}

/// Anomalie principale d'un produit, ou `None` s'il est publiable.
pub fn product_issue(data: &MapDataset, product: &Product) -> Option<MapAnomaly> {
    match product.accountable_team_id {
        Some(team_id) if data.team(team_id).is_some() => None,
        _ => Some(MapAnomaly::new(
            "PRD-001",
            format!(
                "Le produit « {} » n'a pas exactement une équipe accountable.",
                product.name
            ),
            true,
            Some(product.id),
        )),
    }
}

pub fn validate_product(data: &MapDataset, product: &Product) -> Result<(), MapAnomaly> {
    if let Some(issue) = product_issue(data, product) {
        return Err(issue);
    }
    if let Some(parent) = product.parent_product_id {
        if data.product(parent).is_none() {
            return Err(MapAnomaly::new(
                "PRD-004",
                "Le produit parent n'existe pas dans le référentiel.",
                true,
                Some(product.id),
            ));
        }
        let mut depth = 1;
        let mut cursor = data.product(parent);
        while let Some(current) = cursor {
            depth += 1;
            if depth > 3 {
                return Err(MapAnomaly::new(
                    "PRD-004",
                    "La hiérarchie de produits dépasse trois niveaux.",
                    true,
                    Some(product.id),
                ));
            }
            cursor = current.parent_product_id.and_then(|id| data.product(id));
        }
    }
    Ok(())
}

pub fn validate_application(
    data: &MapDataset,
    application: &Application,
) -> Result<(), MapAnomaly> {
    match application.operating_team_id {
        Some(team_id) if data.team(team_id).is_some() => Ok(()),
        _ => Err(MapAnomaly::new(
            "PRD-009",
            format!(
                "L'application « {} » doit avoir exactement une équipe opératrice.",
                application.name
            ),
            true,
            Some(application.id),
        )),
    }
}

/// Une interface a exactement un fournisseur (`PRD-024`) et au moins une
/// version pour être publiée (`PRD-025`).
pub fn validate_interface(
    data: &MapDataset,
    interface: &MapInterface,
    publish: bool,
) -> Result<(), MapAnomaly> {
    if !is_interface_party(data, interface.provider_object_id) {
        return Err(MapAnomaly::new(
            "PRD-024",
            format!(
                "L'interface « {} » n'a pas de fournisseur résolu.",
                interface.name
            ),
            true,
            Some(interface.id),
        ));
    }
    let expected = match interface.level {
        InterfaceLevel::Business => InterfaceCategory::Business,
        InterfaceLevel::Application => InterfaceCategory::Application,
        InterfaceLevel::Infrastructure => InterfaceCategory::Technical,
    };
    if interface.category != expected {
        return Err(MapAnomaly::new(
            "PRD-024",
            format!(
                "L'interface « {} » a une catégorie incohérente avec son niveau.",
                interface.name
            ),
            true,
            Some(interface.id),
        ));
    }
    if interface.level == InterfaceLevel::Infrastructure
        && data.node(interface.provider_object_id).is_none()
    {
        return Err(MapAnomaly::new(
            "PRD-029",
            "Une interface d'infrastructure doit être fournie par un nœud technique.",
            true,
            Some(interface.id),
        ));
    }
    if interface.level == InterfaceLevel::Infrastructure
        && matches!(
            interface.exposure,
            InterfaceExposure::Partner | InterfaceExposure::Public
        )
    {
        return Err(MapAnomaly::new(
            "PRD-029",
            "Une interface d'infrastructure ne peut pas être exposée au partenaire ou au public.",
            true,
            Some(interface.id),
        ));
    }
    if publish {
        let published = data
            .versions_of(interface.id)
            .into_iter()
            .any(|version| version.publication_status == PublicationState::Published);
        if !published {
            return Err(MapAnomaly::new(
                "PRD-025",
                format!(
                    "L'interface « {} » ne peut pas être publiée sans version publiée.",
                    interface.name
                ),
                true,
                Some(interface.id),
            ));
        }
    }
    Ok(())
}

fn is_interface_party(data: &MapDataset, id: ObjectId) -> bool {
    data.product(id).is_some()
        || data.application(id).is_some()
        || data.component(id).is_some()
        || data.node(id).is_some()
}

/// `PRD-026` : une consommation référence toujours une version précise.
pub fn validate_consumption(
    data: &MapDataset,
    version_id: ObjectId,
    consumer_id: ObjectId,
) -> Result<(), MapAnomaly> {
    let Some(version) = data.interface_version(version_id) else {
        return Err(MapAnomaly::new(
            "PRD-026",
            "La consommation doit référencer une version d'interface existante, jamais l'interface nue.",
            true,
            None,
        ));
    };
    if data.interface(version.interface_id).is_none() {
        return Err(MapAnomaly::new(
            "PRD-026",
            "La version consommée n'appartient à aucune interface.",
            true,
            None,
        ));
    }
    if !is_interface_party(data, consumer_id) {
        return Err(MapAnomaly::new(
            "PRD-026",
            "Le consommateur de l'interface n'est ni un produit, ni une application, ni un composant, ni un nœud.",
            true,
            None,
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Analyse d'impact (FR-072, scénario « fin de version »)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImpactReason {
    VersionExpired,
    VersionNotYetAvailable,
    Dependency,
}

impl ImpactReason {
    pub fn label(self) -> &'static str {
        match self {
            Self::VersionExpired => "Version expirée",
            Self::VersionNotYetAvailable => "Version pas encore disponible",
            Self::Dependency => "Dépendance aval",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImpactEntry {
    pub object_id: ObjectId,
    pub object_kind: MapObjectKind,
    pub label: String,
    pub route: String,
    pub reason: ImpactReason,
    pub depth: usize,
    pub path: Vec<ObjectId>,
    /// Libellés lisibles du chemin, dans le même ordre que `path`.
    #[serde(default)]
    pub path_labels: Vec<String>,
    pub via_interface_id: Option<ObjectId>,
    pub via_interface_name: Option<String>,
    pub via_version_id: Option<ObjectId>,
    pub via_version: Option<String>,
    pub product_id: Option<ObjectId>,
    pub product_name: Option<String>,
    pub team_id: Option<ObjectId>,
    pub team_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImpactAnalysis {
    pub source_id: ObjectId,
    pub source_kind: MapObjectKind,
    pub source_label: String,
    pub date: String,
    pub impacts: Vec<ImpactEntry>,
}

/// Calcule les objets impactés par l'indisponibilité d'une interface fournie
/// par `source` à `date`, puis propage l'impact aux consommateurs aval.
///
/// Une version est disponible quand `available_from <= date <= available_until`
/// (bornes absentes = pas de limite). Une consommation n'est retenue que si elle
/// est active à la date. Les impacts directs portent la raison de version ; les
/// impacts plus profonds portent `Dependency` et conservent leur chemin.
pub fn impact_of(data: &MapDataset, source: ObjectId, date: &str) -> ImpactAnalysis {
    let date = date.trim();
    let (source_kind, source_label) = data
        .object_label(source)
        .unwrap_or((MapObjectKind::Product, "Objet inconnu".into()));
    let mut impacts: Vec<ImpactEntry> = Vec::new();
    let mut visited = BTreeSet::new();
    visited.insert(source);
    let mut queue = std::collections::VecDeque::new();
    queue.push_back((source, vec![source], 0usize));

    while let Some((current, path, depth)) = queue.pop_front() {
        let provided: Vec<&MapInterface> = data
            .interfaces
            .iter()
            .filter(|interface| {
                interface.provider_object_id == current
                    || interface.provider_product_id == Some(current)
            })
            .collect();
        for interface in provided {
            let versions: Vec<&MapInterfaceVersion> = data
                .versions
                .iter()
                .filter(|version| version.interface_id == interface.id)
                .collect();
            for version in versions {
                let version_active = version_available_at(version, date);
                for consumption in data
                    .consumptions
                    .iter()
                    .filter(|consumption| consumption.interface_version_id == version.id)
                {
                    if !consumption_active_at(consumption, date) {
                        continue;
                    }
                    if visited.contains(&consumption.consumer_object_id) {
                        continue;
                    }
                    let reason = if depth == 0 {
                        if version_active {
                            continue;
                        }
                        if version
                            .available_from
                            .as_deref()
                            .is_some_and(|from| !date.is_empty() && from > date)
                        {
                            ImpactReason::VersionNotYetAvailable
                        } else {
                            ImpactReason::VersionExpired
                        }
                    } else {
                        ImpactReason::Dependency
                    };
                    let consumer = consumption.consumer_object_id;
                    let (kind, label) = data
                        .object_label(consumer)
                        .unwrap_or((MapObjectKind::Product, "Objet inconnu".into()));
                    let product = data.product_owning_object(consumer);
                    let application = data.application_of_object(consumer);
                    let team = application
                        .and_then(|application| application.operating_team_id)
                        .or_else(|| product.and_then(|product| product.accountable_team_id))
                        .and_then(|id| data.team(id));
                    let mut entry_path = path.clone();
                    entry_path.push(consumer);
                    let path_labels: Vec<String> = entry_path
                        .iter()
                        .map(|id| {
                            data.object_label(*id)
                                .map(|(_, label)| label)
                                .unwrap_or_else(|| id.to_string())
                        })
                        .collect();
                    impacts.push(ImpactEntry {
                        object_id: consumer,
                        object_kind: kind,
                        label,
                        route: object_route(kind, consumer),
                        reason,
                        depth: depth + 1,
                        path: entry_path.clone(),
                        path_labels,
                        via_interface_id: Some(interface.id),
                        via_interface_name: Some(interface.name.clone()),
                        via_version_id: Some(version.id),
                        via_version: Some(version.semantic_version.clone()),
                        product_id: product.map(|product| product.id),
                        product_name: product.map(|product| product.name.clone()),
                        team_id: team.map(|team| team.id),
                        team_name: team.map(|team| team.name.clone()),
                    });
                    visited.insert(consumer);
                    queue.push_back((consumer, entry_path, depth + 1));
                }
            }
        }
    }

    impacts.sort_by(|left, right| {
        left.depth
            .cmp(&right.depth)
            .then_with(|| left.label.cmp(&right.label))
    });
    ImpactAnalysis {
        source_id: source,
        source_kind,
        source_label,
        date: date.to_string(),
        impacts,
    }
}

fn version_available_at(version: &MapInterfaceVersion, date: &str) -> bool {
    if date.is_empty() {
        return true;
    }
    version
        .available_from
        .as_deref()
        .is_none_or(|from| from <= date)
        && version
            .available_until
            .as_deref()
            .is_none_or(|until| until >= date)
}

fn consumption_active_at(consumption: &InterfaceConsumption, date: &str) -> bool {
    if date.is_empty() {
        return true;
    }
    consumption
        .since
        .as_deref()
        .is_none_or(|since| since <= date)
        && consumption
            .until
            .as_deref()
            .is_none_or(|until| until >= date)
}

// ---------------------------------------------------------------------------
// Capability heatmap (couverture, maturité, écarts)
// ---------------------------------------------------------------------------

/// Périmètre de lecture d'une capability map.
///
/// Le périmètre filtre les produits, applications et étapes pris en compte ;
/// il ne retire jamais une capacité de la hiérarchie. Une capacité non réalisée
/// dans le périmètre reste donc visible comme écart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityHeatmapScope {
    pub business_unit: Option<ObjectId>,
    pub value_stream: Option<ObjectId>,
}

impl CapabilityHeatmapScope {
    pub fn enterprise() -> Self {
        Self::default()
    }

    pub fn business_unit(id: ObjectId) -> Self {
        Self {
            business_unit: Some(id),
            value_stream: None,
        }
    }

    pub fn value_stream(id: ObjectId) -> Self {
        Self {
            business_unit: None,
            value_stream: Some(id),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapabilityHeatmapEntry {
    pub id: ObjectId,
    pub name: String,
    pub level: u32,
    pub parent_id: Option<ObjectId>,
    pub depth: usize,
    /// Maturité propre, ou moyenne des enfants si la capacité n'en a pas.
    pub maturity: Option<f32>,
    pub criticality: Criticality,
    pub product_count: usize,
    pub application_count: usize,
    pub stage_count: usize,
    /// Nombre de dimensions couvertes : produit, application, étape (0..3).
    pub coverage: u8,
    pub gap: bool,
    pub shared: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapabilityHeatmap {
    pub entries: Vec<CapabilityHeatmapEntry>,
    pub total: usize,
    pub covered: usize,
    pub gaps: usize,
    pub shared: usize,
}

/// Construit la capability map : hiérarchie, couverture et maturité.
///
/// Les produits sont filtrés par le périmètre demandé (business unit, value
/// stream) ; les applications sont déduites de ces produits. Un produit
/// appartient au périmètre value stream s'il en est le value stream principal
/// ou s'il contribue à l'une de ses étapes. Les étapes prises en compte sont
/// celles du value stream demandé, ou toutes les étapes hors périmètre value
/// stream. La couverture d'une capacité agrège celle de ses sous-capacités :
/// une branche sans aucun produit est un écart, une capacité réalisée par
/// plusieurs produits est signalée comme partagée.
pub fn capability_heatmap(data: &MapDataset, scope: CapabilityHeatmapScope) -> CapabilityHeatmap {
    let stream_product_ids: BTreeSet<ObjectId> = scope
        .value_stream
        .map(|stream_id| {
            data.stages
                .iter()
                .filter(|stage| stage.value_stream_id == stream_id)
                .flat_map(|stage| stage.product_ids.iter().copied())
                .collect()
        })
        .unwrap_or_default();
    let products: Vec<&Product> = data
        .products
        .iter()
        .filter(|product| {
            scope
                .business_unit
                .is_none_or(|id| product.business_unit_id == Some(id))
                && scope.value_stream.is_none_or(|stream_id| {
                    product.primary_value_stream_id == Some(stream_id)
                        || stream_product_ids.contains(&product.id)
                })
        })
        .collect();

    let mut children: BTreeMap<Option<ObjectId>, Vec<ObjectId>> = BTreeMap::new();
    for capability in &data.capabilities {
        children
            .entry(capability.parent_id)
            .or_default()
            .push(capability.id);
    }
    for ids in children.values_mut() {
        ids.sort_by(|left, right| {
            let left = data
                .capability(*left)
                .map(|capability| capability.name.clone())
                .unwrap_or_default();
            let right = data
                .capability(*right)
                .map(|capability| capability.name.clone())
                .unwrap_or_default();
            left.cmp(&right)
        });
    }

    let mut entries: BTreeMap<ObjectId, CapabilityHeatmapEntry> = BTreeMap::new();
    for capability in &data.capabilities {
        let mut product_ids = BTreeSet::new();
        let mut applications: BTreeSet<ObjectId> = BTreeSet::new();
        let mut stage_ids = BTreeSet::new();
        let mut coverage_visiting = BTreeSet::new();
        collect_capability_coverage(
            data,
            &products,
            &children,
            capability.id,
            scope.value_stream,
            &mut product_ids,
            &mut applications,
            &mut stage_ids,
            &mut coverage_visiting,
        );
        let product_count = product_ids.len();
        let application_count = applications.len();
        let stage_count = stage_ids.len();
        let coverage = u8::from(product_count > 0)
            + u8::from(application_count > 0)
            + u8::from(stage_count > 0);
        let mut maturity_visiting = BTreeSet::new();
        let maturity = effective_maturity(data, &children, capability.id, &mut maturity_visiting);
        entries.insert(
            capability.id,
            CapabilityHeatmapEntry {
                id: capability.id,
                name: capability.name.clone(),
                level: capability.level,
                parent_id: capability.parent_id,
                depth: capability_depth(data, capability.id),
                maturity,
                criticality: capability.criticality,
                product_count,
                application_count,
                stage_count,
                coverage,
                gap: product_count == 0,
                shared: product_count > 1,
            },
        );
    }

    let mut ordered = Vec::with_capacity(entries.len());
    let mut visited = BTreeSet::new();
    for root in children.get(&None).cloned().unwrap_or_default() {
        collect_capability_order(root, &children, &entries, &mut ordered, &mut visited);
    }
    for capability in &data.capabilities {
        collect_capability_order(
            capability.id,
            &children,
            &entries,
            &mut ordered,
            &mut visited,
        );
    }

    let total = ordered.len();
    let covered = ordered.iter().filter(|entry| !entry.gap).count();
    let gaps = ordered.iter().filter(|entry| entry.gap).count();
    let shared = ordered.iter().filter(|entry| entry.shared).count();
    CapabilityHeatmap {
        entries: ordered,
        total,
        covered,
        gaps,
        shared,
    }
}

/// Agrège la couverture d'une capacité et de ses sous-capacités.
///
/// Une capacité de niveau 2 ou 3 est couverte dès qu'un produit réalise une
/// capacité de sa branche : la remontée évite de signaler un écart sur une
/// famille dont tous les enfants sont couverts.
#[allow(clippy::too_many_arguments)]
fn collect_capability_coverage(
    data: &MapDataset,
    products: &[&Product],
    children: &BTreeMap<Option<ObjectId>, Vec<ObjectId>>,
    id: ObjectId,
    value_stream: Option<ObjectId>,
    product_ids: &mut BTreeSet<ObjectId>,
    applications: &mut BTreeSet<ObjectId>,
    stage_ids: &mut BTreeSet<ObjectId>,
    visiting: &mut BTreeSet<ObjectId>,
) {
    if !visiting.insert(id) {
        return;
    }
    for product in products {
        if product.capability_ids.contains(&id) {
            product_ids.insert(product.id);
            applications.extend(product.application_ids.iter().copied());
        }
    }
    for stage in &data.stages {
        if value_stream.is_none_or(|stream_id| stage.value_stream_id == stream_id)
            && stage.capability_ids.contains(&id)
        {
            stage_ids.insert(stage.id);
        }
    }
    for child in children.get(&Some(id)).into_iter().flatten() {
        collect_capability_coverage(
            data,
            products,
            children,
            *child,
            value_stream,
            product_ids,
            applications,
            stage_ids,
            visiting,
        );
    }
    visiting.remove(&id);
}

fn effective_maturity(
    data: &MapDataset,
    children: &BTreeMap<Option<ObjectId>, Vec<ObjectId>>,
    id: ObjectId,
    visiting: &mut BTreeSet<ObjectId>,
) -> Option<f32> {
    if !visiting.insert(id) {
        return None;
    }
    let own = data
        .capability(id)
        .and_then(|capability| capability.maturity)
        .map(f32::from);
    let result = own.or_else(|| {
        let values: Vec<f32> = children
            .get(&Some(id))
            .into_iter()
            .flatten()
            .filter_map(|child| effective_maturity(data, children, *child, visiting))
            .collect();
        (!values.is_empty()).then(|| values.iter().sum::<f32>() / values.len() as f32)
    });
    visiting.remove(&id);
    result
}

fn capability_depth(data: &MapDataset, id: ObjectId) -> usize {
    let mut depth = 0usize;
    let mut visited = BTreeSet::new();
    let mut current = data
        .capability(id)
        .and_then(|capability| capability.parent_id);
    while let Some(parent) = current {
        if !visited.insert(parent) {
            break;
        }
        depth += 1;
        current = data
            .capability(parent)
            .and_then(|capability| capability.parent_id);
    }
    depth.min(8)
}

fn collect_capability_order(
    id: ObjectId,
    children: &BTreeMap<Option<ObjectId>, Vec<ObjectId>>,
    entries: &BTreeMap<ObjectId, CapabilityHeatmapEntry>,
    ordered: &mut Vec<CapabilityHeatmapEntry>,
    visited: &mut BTreeSet<ObjectId>,
) {
    if !visited.insert(id) {
        return;
    }
    if let Some(entry) = entries.get(&id) {
        ordered.push(entry.clone());
    }
    for child in children.get(&Some(id)).cloned().unwrap_or_default() {
        collect_capability_order(child, children, entries, ordered, visited);
    }
}

// ---------------------------------------------------------------------------
// Projection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BreadcrumbEntry {
    pub label: String,
    pub level: MapLevel,
    pub scope: MapScope,
    pub route: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapDistrict {
    pub id: String,
    pub kind: DistrictKind,
    pub object_id: Option<ObjectId>,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub color_index: u8,
    pub node_ids: Vec<String>,
    /// Vrai quand les liaisons partent des nœuds enfants. Faux par défaut :
    /// le quartier porte les liaisons et masque celles qui sont internes.
    #[serde(default)]
    pub show_child_links: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapNode {
    pub id: String,
    pub object_id: ObjectId,
    pub object_kind: MapObjectKind,
    pub label: String,
    pub sublabel: Option<String>,
    pub status: Option<String>,
    pub criticality: Option<Criticality>,
    pub parent_node_id: Option<String>,
    pub district_id: Option<String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub aggregate_count: Option<usize>,
    pub expandable: bool,
    pub color_key: String,
    pub route: String,
    pub badges: Vec<String>,
    /// Encodages des lentilles secondaires (`MAP-016`), sans changer la couleur
    /// ni la géométrie du nœud.
    #[serde(default)]
    pub overlay_marks: Vec<MapLensMark>,
    pub focused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapLensMark {
    pub lens: MapLens,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapEdge {
    pub id: String,
    pub kind: MapEdgeKind,
    pub source_node_id: String,
    pub target_node_id: String,
    /// Renseigné quand le cadre du groupe porte l'extrémité source à la place
    /// de ses enfants. `source_node_id` vaut alors `group:<id>`.
    #[serde(default)]
    pub source_group_id: Option<ObjectId>,
    /// Renseigné quand le cadre du groupe porte l'extrémité cible.
    #[serde(default)]
    pub target_group_id: Option<ObjectId>,
    /// Renseigné quand le quartier porte l'extrémité source à la place de ses
    /// enfants. `source_node_id` vaut alors `district:<id>`.
    #[serde(default)]
    pub source_district_id: Option<String>,
    /// Renseigné quand le quartier porte l'extrémité cible.
    #[serde(default)]
    pub target_district_id: Option<String>,
    pub label: Option<String>,
    pub interface_ids: Vec<ObjectId>,
    pub interface_version_ids: Vec<ObjectId>,
    pub count: usize,
    pub criticality: Option<Criticality>,
    pub temporal_status: Option<String>,
    pub aggregated: bool,
    pub expandable: bool,
    pub strategic: bool,
    /// Classes d'encodage des lentilles secondaires (`MAP-016`).
    #[serde(default)]
    pub lens_classes: Vec<String>,
}

/// Port affiché sur la frontière d'un produit (`PRD-028`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapPort {
    pub interface_id: ObjectId,
    pub name: String,
    pub level: InterfaceLevel,
    pub exposure: InterfaceExposure,
    pub latest_version: Option<String>,
    pub consumer_count: usize,
    pub route: String,
}

/// Groupe visuel calculé : boîte englobante des nœuds visibles du groupe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapGroupView {
    pub id: ObjectId,
    pub name: String,
    pub level: MapLevel,
    pub node_ids: Vec<String>,
    pub manual_bounds: bool,
    /// Vrai quand les arêtes partent des nœuds enfants ; faux quand le cadre
    /// les agrège et les porte à la place de ses enfants.
    #[serde(default)]
    pub show_child_links: bool,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegendEntry {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapLegend {
    pub lens: MapLens,
    pub title: String,
    pub entries: Vec<LegendEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MapCounts {
    pub districts: usize,
    pub nodes: usize,
    pub edges: usize,
    pub aggregated_edges: usize,
    pub interfaces: usize,
    pub anomalies: usize,
    pub hidden: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapProjection {
    pub query: MapQuery,
    pub breadcrumb: Vec<BreadcrumbEntry>,
    pub districts: Vec<MapDistrict>,
    pub nodes: Vec<MapNode>,
    pub edges: Vec<MapEdge>,
    pub ports: Vec<MapPort>,
    /// Groupes authored visibles, calculés par boîte englobante.
    #[serde(default)]
    pub groups: Vec<MapGroupView>,
    pub legend: MapLegend,
    /// Légendes des lentilles secondaires superposées, dans l'ordre de la requête.
    #[serde(default)]
    pub overlay_legends: Vec<MapLegend>,
    pub counts: MapCounts,
    pub anomalies: Vec<MapAnomaly>,
    pub source_revision: u64,
}

impl MapProjection {
    pub fn node(&self, id: &str) -> Option<&MapNode> {
        self.nodes.iter().find(|node| node.id == id)
    }

    pub fn objects_in_scope(&self) -> Vec<ObjectId> {
        self.nodes.iter().map(|node| node.object_id).collect()
    }
}

const NODE_W: f64 = 158.0;
const NODE_H: f64 = 64.0;
const NODE_GAP: f64 = 18.0;
const DISTRICT_PAD: f64 = 22.0;
const DISTRICT_HEADER: f64 = 34.0;
const DISTRICT_COLS: usize = 2;
const NODE_COLS: usize = 3;

struct Layout {
    nodes: Vec<MapNode>,
    districts: Vec<MapDistrict>,
}

#[allow(clippy::too_many_arguments)]
fn push_node(
    layout: &mut Layout,
    district: &mut MapDistrict,
    data: &MapDataset,
    query: &MapQuery,
    object_id: ObjectId,
    kind: MapObjectKind,
    label: String,
    sublabel: Option<String>,
    status: Option<String>,
    criticality: Option<Criticality>,
    index: usize,
) {
    let col = index % NODE_COLS;
    let row = index / NODE_COLS;
    let x = district.x + DISTRICT_PAD + col as f64 * (NODE_W + NODE_GAP);
    let y = district.y + DISTRICT_HEADER + row as f64 * (NODE_H + NODE_GAP);
    let mut node = MapNode {
        id: format!("{}:{}", kind.as_str().to_ascii_lowercase(), object_id),
        object_id,
        object_kind: kind,
        label,
        sublabel,
        status,
        criticality,
        parent_node_id: None,
        district_id: Some(district.id.clone()),
        x,
        y,
        w: NODE_W,
        h: NODE_H,
        aggregate_count: None,
        expandable: true,
        color_key: color_key(data, query, kind, object_id),
        route: object_route(kind, object_id),
        badges: badges(data, query, kind, object_id),
        overlay_marks: overlay_marks(data, query, kind, object_id),
        focused: query.focus.contains(&object_id),
    };
    if node.sublabel.is_none() {
        node.sublabel = Some(kind_label(kind).into());
    }
    district.node_ids.push(node.id.clone());
    layout.nodes.push(node);
}

fn district_height(node_count: usize) -> f64 {
    let rows = if node_count == 0 {
        1
    } else {
        node_count.div_ceil(NODE_COLS)
    };
    DISTRICT_HEADER + rows as f64 * (NODE_H + NODE_GAP) - NODE_GAP + DISTRICT_PAD
}

fn add_district(
    layout: &mut Layout,
    index: usize,
    kind: DistrictKind,
    object_id: Option<ObjectId>,
    label: String,
) -> usize {
    let col = index % DISTRICT_COLS;
    let row = index / DISTRICT_COLS;
    let x = 40.0 + col as f64 * (NODE_COLS as f64 * (NODE_W + NODE_GAP) + DISTRICT_PAD);
    let y = 40.0 + row as f64 * 300.0;
    // La hauteur réelle est ajustée après le placement des nœuds.
    let district = MapDistrict {
        id: format!("district-{index}"),
        kind,
        object_id,
        label,
        x,
        y,
        w: NODE_COLS as f64 * (NODE_W + NODE_GAP) + DISTRICT_PAD * 2.0 - NODE_GAP,
        h: district_height(0),
        color_index: (index % 6) as u8,
        node_ids: vec![],
        show_child_links: false,
    };
    layout.districts.push(district);
    layout.districts.len() - 1
}

fn finish_district(layout: &mut Layout, index: usize) {
    let count = layout.districts[index].node_ids.len();
    layout.districts[index].h = district_height(count);
}

fn color_key(
    data: &MapDataset,
    query: &MapQuery,
    kind: MapObjectKind,
    object_id: ObjectId,
) -> String {
    let lens = query.primary_lens();
    match lens {
        MapLens::Product | MapLens::Value | MapLens::Time => {
            if let Some(product) = data.product(object_id) {
                return lifecycle_key(product.lifecycle).into();
            }
            if let Some(application) = data.application(object_id) {
                return lifecycle_key(application.lifecycle).into();
            }
            if let Some(node) = data.node(object_id) {
                return lifecycle_key(node.lifecycle).into();
            }
            "neutral".into()
        }
        MapLens::Organization => {
            let team = data
                .product(object_id)
                .and_then(|p| p.accountable_team_id)
                .or_else(|| {
                    data.application(object_id)
                        .and_then(|a| a.operating_team_id)
                })
                .or_else(|| data.node(object_id).and_then(|n| n.provider_team_id));
            match team {
                Some(id) => format!("team-{}", hash_index(id.as_str(), 6)),
                None => "neutral".into(),
            }
        }
        MapLens::Interface => {
            let count = data
                .interfaces
                .iter()
                .filter(|interface| {
                    interface.provider_object_id == object_id
                        || data
                            .product_owning_object(interface.provider_object_id)
                            .is_some_and(|p| p.id == object_id)
                })
                .count();
            match count {
                0 => "none".into(),
                1..=2 => "few".into(),
                3..=5 => "several".into(),
                _ => "many".into(),
            }
        }
        MapLens::Capability => {
            let count = data
                .product(object_id)
                .map(|p| p.capability_ids.len())
                .unwrap_or(0);
            match count {
                0 => "none".into(),
                1..=2 => "few".into(),
                3..=5 => "several".into(),
                _ => "many".into(),
            }
        }
        MapLens::Application => match data.application(object_id).map(|a| a.kind) {
            Some(ApplicationKind::Legacy) => "legacy".into(),
            Some(ApplicationKind::Saas | ApplicationKind::Cots) => "package".into(),
            Some(ApplicationKind::External) => "external".into(),
            Some(_) => "internal".into(),
            None => "neutral".into(),
        },
        MapLens::Technology => match kind {
            MapObjectKind::Node => data
                .node(object_id)
                .map(|node| match node.kind {
                    TechnologyNodeKind::Cluster => "cluster",
                    TechnologyNodeKind::Network => "network",
                    TechnologyNodeKind::Database => "database",
                    TechnologyNodeKind::Platform => "platform",
                    _ => "server",
                })
                .unwrap_or("neutral")
                .into(),
            _ => "neutral".into(),
        },
        MapLens::Risk => {
            let criticality = data
                .product(object_id)
                .map(|p| p.criticality)
                .or_else(|| data.application(object_id).map(|a| a.criticality))
                .or_else(|| data.capability(object_id).map(|c| c.criticality));
            criticality
                .map(|value| value.as_str().to_ascii_lowercase())
                .unwrap_or_else(|| "none".into())
        }
        MapLens::Data => {
            let classification = data
                .interfaces
                .iter()
                .find(|interface| interface.provider_object_id == object_id)
                .and_then(|interface| interface.data_classification);
            classification
                .map(|value| value.as_str().to_ascii_lowercase())
                .unwrap_or_else(|| "none".into())
        }
    }
}

fn lifecycle_key(lifecycle: LifecycleState) -> &'static str {
    match lifecycle {
        LifecycleState::Run => "run",
        LifecycleState::Build | LifecycleState::Discovery | LifecycleState::Idea => "build",
        LifecycleState::Sunset | LifecycleState::Retired => "sunset",
    }
}

fn hash_index(value: &str, modulo: u8) -> u8 {
    let mut hash: u32 = 2_166_136_261;
    for byte in value.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(16_777_619);
    }
    (hash % modulo as u32) as u8
}

fn kind_label(kind: MapObjectKind) -> &'static str {
    match kind {
        MapObjectKind::Product => "Produit",
        MapObjectKind::Application => "Application",
        MapObjectKind::Component => "Composant",
        MapObjectKind::Node => "Nœud",
        MapObjectKind::Capability => "Capacité",
        MapObjectKind::Team => "Équipe",
        MapObjectKind::Stage => "Étape",
        MapObjectKind::Interface => "Interface",
    }
}

fn object_route(kind: MapObjectKind, id: ObjectId) -> String {
    match kind {
        MapObjectKind::Product => format!("#/products/{id}"),
        MapObjectKind::Application => format!("#/applications/{id}"),
        MapObjectKind::Component => format!("#/applications/{id}"),
        MapObjectKind::Node => format!("#/infrastructure/{id}"),
        MapObjectKind::Capability => format!("#/capabilities/{id}"),
        MapObjectKind::Team => format!("#/teams/{id}"),
        MapObjectKind::Stage => "#/map".to_string(),
        MapObjectKind::Interface => format!("#/interfaces/{id}"),
    }
}

fn badges(data: &MapDataset, query: &MapQuery, kind: MapObjectKind, id: ObjectId) -> Vec<String> {
    if query.primary_lens() == MapLens::Interface {
        let count = data
            .interfaces
            .iter()
            .filter(|interface| {
                interface.provider_object_id == id
                    || data
                        .product_owning_object(interface.provider_object_id)
                        .is_some_and(|product| product.id == id)
            })
            .count();
        return if count == 0 {
            vec!["aucune interface".into()]
        } else {
            vec![format!("{count} interface(s)")]
        };
    }
    match kind {
        MapObjectKind::Product => {
            let mut badges = Vec::new();
            if let Some(product) = data.product(id) {
                if !product.application_ids.is_empty() {
                    badges.push(format!("{} app.", product.application_ids.len()));
                }
                let interfaces = data
                    .interfaces
                    .iter()
                    .filter(|interface| {
                        interface.provider_product_id == Some(id)
                            || interface.provider_object_id == id
                    })
                    .count();
                if interfaces > 0 {
                    badges.push(format!("{interfaces} if."));
                }
                let consumers = data.products_using_application(id).len().saturating_sub(1);
                if consumers > 0 {
                    badges.push(format!("partagé ×{}", consumers + 1));
                }
            }
            badges
        }
        MapObjectKind::Application => {
            let mut count = 0;
            if let Some(app) = data.application(id) {
                count = data.products_using_application(app.id).len();
            }
            if count > 1 {
                vec![format!("{count} produits")]
            } else {
                vec![]
            }
        }
        MapObjectKind::Node => data
            .node(id)
            .map(|node| {
                if node.application_ids.is_empty() {
                    vec![]
                } else {
                    vec![format!("{} app.", node.application_ids.len())]
                }
            })
            .unwrap_or_default(),
        _ => vec![],
    }
}

fn overlay_marks(
    data: &MapDataset,
    query: &MapQuery,
    kind: MapObjectKind,
    id: ObjectId,
) -> Vec<MapLensMark> {
    query
        .lenses
        .iter()
        .skip(1)
        .filter_map(|lens| {
            lens_mark(data, *lens, kind, id).map(|label| MapLensMark { lens: *lens, label })
        })
        .collect()
}

fn lens_mark(
    data: &MapDataset,
    lens: MapLens,
    kind: MapObjectKind,
    id: ObjectId,
) -> Option<String> {
    match lens {
        MapLens::Value => {
            let product = if kind == MapObjectKind::Product {
                data.product(id)
            } else {
                data.product_owning_object(id)
            }?;
            product
                .primary_value_stream_id
                .and_then(|id| data.value_stream(id))
                .map(|stream| stream.name.clone())
                .or_else(|| Some("Hors value stream".into()))
        }
        MapLens::Capability => {
            let count = data.product(id).map(|p| p.capability_ids.len())?;
            Some(count_label(count, "capacité", "capacités"))
        }
        MapLens::Product | MapLens::Time => {
            lifecycle_of(data, kind, id).map(|lifecycle| lifecycle.label().to_string())
        }
        MapLens::Organization => {
            let team_id = match kind {
                MapObjectKind::Product => data.product(id).and_then(|p| p.accountable_team_id),
                MapObjectKind::Application => {
                    data.application(id).and_then(|a| a.operating_team_id)
                }
                MapObjectKind::Node => data.node(id).and_then(|n| n.provider_team_id),
                _ => None,
            };
            Some(
                team_id
                    .and_then(|id| data.team(id))
                    .map(|team| team.name.clone())
                    .unwrap_or_else(|| "Sans équipe".into()),
            )
        }
        MapLens::Application => match kind {
            MapObjectKind::Application => data
                .application(id)
                .map(|application| application.kind.label().to_string()),
            MapObjectKind::Product => data.product(id).map(|product| {
                count_label(product.application_ids.len(), "application", "applications")
            }),
            _ => None,
        },
        MapLens::Interface => {
            let count = data
                .interfaces
                .iter()
                .filter(|interface| {
                    interface.provider_object_id == id
                        || data
                            .product_owning_object(interface.provider_object_id)
                            .is_some_and(|product| product.id == id)
                })
                .count();
            Some(count_label(count, "interface", "interfaces"))
        }
        MapLens::Technology => match kind {
            MapObjectKind::Node => data.node(id).map(|node| match node.environment {
                Some(environment) => format!("{} · {}", node.kind.label(), environment.label()),
                None => node.kind.label().to_string(),
            }),
            MapObjectKind::Application => data
                .application(id)
                .map(|application| count_label(application.node_ids.len(), "nœud", "nœuds")),
            MapObjectKind::Product => data.product(id).map(|product| {
                let nodes: BTreeSet<ObjectId> = product
                    .application_ids
                    .iter()
                    .filter_map(|app_id| data.application(*app_id))
                    .flat_map(|application| application.node_ids.iter().copied())
                    .collect();
                count_label(nodes.len(), "nœud", "nœuds")
            }),
            _ => None,
        },
        MapLens::Data => {
            let count = match kind {
                MapObjectKind::Application => data
                    .application(id)
                    .map(|application| application.data_object_ids.len()),
                MapObjectKind::Product => data.product(id).map(|product| {
                    product
                        .application_ids
                        .iter()
                        .filter_map(|app_id| data.application(*app_id))
                        .map(|application| application.data_object_ids.len())
                        .sum()
                }),
                _ => None,
            }?;
            Some(count_label(count, "objet de données", "objets de données"))
        }
        MapLens::Risk => match kind {
            MapObjectKind::Product => data.product(id).map(|p| p.criticality.label().to_string()),
            MapObjectKind::Application => data
                .application(id)
                .map(|a| a.criticality.label().to_string()),
            _ => None,
        },
    }
}

fn lifecycle_of(data: &MapDataset, kind: MapObjectKind, id: ObjectId) -> Option<LifecycleState> {
    match kind {
        MapObjectKind::Product => data.product(id).map(|product| product.lifecycle),
        MapObjectKind::Application => data
            .application(id)
            .map(|application| application.lifecycle),
        MapObjectKind::Node => data.node(id).map(|node| node.lifecycle),
        _ => None,
    }
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count > 1 { plural } else { singular })
}

fn object_status(data: &MapDataset, kind: MapObjectKind, id: ObjectId) -> Option<String> {
    let lifecycle = match kind {
        MapObjectKind::Product => data.product(id).map(|p| p.lifecycle),
        MapObjectKind::Application => data.application(id).map(|a| a.lifecycle),
        MapObjectKind::Node => data.node(id).map(|n| n.lifecycle),
        _ => None,
    };
    lifecycle.map(|value| value.as_str().to_string())
}

fn scope_label(data: &MapDataset, scope: MapScope) -> String {
    match (scope.kind, scope.id) {
        (MapScopeKind::Enterprise, _) => "Entreprise".into(),
        (MapScopeKind::ValueStream, Some(id)) => data
            .value_stream(id)
            .map(|v| v.name.clone())
            .unwrap_or_else(|| "Value stream".into()),
        (MapScopeKind::Portfolio, Some(id)) => data
            .portfolio(id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Portefeuille".into()),
        (MapScopeKind::Product, Some(id)) => data
            .product(id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Produit".into()),
        (MapScopeKind::Application, Some(id)) => data
            .application(id)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Application".into()),
        (MapScopeKind::Node, Some(id)) => data
            .node(id)
            .map(|n| n.name.clone())
            .unwrap_or_else(|| "Infrastructure".into()),
        _ => "Entreprise".into(),
    }
}

fn breadcrumb(data: &MapDataset, query: &MapQuery) -> Vec<BreadcrumbEntry> {
    let mut entries = vec![BreadcrumbEntry {
        label: "Entreprise".into(),
        level: MapLevel::Enterprise,
        scope: MapScope::enterprise(),
        route: "#/".into(),
    }];

    if query.scope.kind == MapScopeKind::Enterprise {
        return entries;
    }

    // Un produit se situe d'abord dans son value stream principal : le fil
    // d'Ariane raconte le parcours, il n'empile pas des niveaux techniques.
    if query.scope.kind == MapScopeKind::Product {
        if let Some(stream) = query
            .scope
            .id
            .and_then(|id| data.product(id))
            .and_then(|product| product.primary_value_stream_id)
            .and_then(|id| data.value_stream(id))
        {
            entries.push(BreadcrumbEntry {
                label: stream.name.clone(),
                level: MapLevel::Portfolio,
                scope: MapScope::value_stream(stream.id),
                route: format!(
                    "#/map?{}",
                    MapQuery::default()
                        .at_scope(MapScope::value_stream(stream.id))
                        .level(MapLevel::Portfolio)
                        .to_query_string()
                ),
            });
        }
    }

    entries.push(BreadcrumbEntry {
        label: scope_label(data, query.scope),
        level: MapLevel::closest_for(query.scope.kind),
        scope: query.scope,
        route: format!(
            "#/map?{}",
            MapQuery::default()
                .at_scope(query.scope)
                .level(MapLevel::closest_for(query.scope.kind))
                .to_query_string()
        ),
    });

    entries
}

fn legend(lens: MapLens) -> MapLegend {
    let entries = match lens {
        MapLens::Product | MapLens::Value | MapLens::Time => vec![
            ("run", "En run"),
            ("build", "En construction"),
            ("sunset", "En retrait"),
        ],
        MapLens::Organization => vec![
            ("team-0", "Équipe A"),
            ("team-1", "Équipe B"),
            ("team-2", "Équipe C"),
            ("neutral", "Sans équipe"),
        ],
        MapLens::Interface => vec![
            ("none", "Aucune interface"),
            ("few", "1–2 interfaces"),
            ("several", "3–5 interfaces"),
            ("many", "6 interfaces et plus"),
        ],
        MapLens::Capability => vec![
            ("none", "Aucune capacité"),
            ("few", "1–2 capacités"),
            ("several", "3–5 capacités"),
            ("many", "6 capacités et plus"),
        ],
        MapLens::Application => vec![
            ("internal", "Application interne"),
            ("package", "COTS / SaaS"),
            ("legacy", "Héritage"),
            ("external", "Externe"),
        ],
        MapLens::Technology => vec![
            ("server", "Serveur"),
            ("cluster", "Cluster"),
            ("database", "Base de données"),
            ("network", "Réseau"),
            ("platform", "Plateforme"),
        ],
        MapLens::Risk => vec![
            ("critical", "Critique"),
            ("high", "Élevé"),
            ("medium", "Moyen"),
            ("low", "Faible"),
        ],
        MapLens::Data => vec![
            ("public", "Public"),
            ("internal", "Interne"),
            ("confidential", "Confidentiel"),
            ("secret", "Secret"),
        ],
    };
    MapLegend {
        lens,
        title: format!("Lentille {}", lens.label()),
        entries: entries
            .into_iter()
            .map(|(key, label)| LegendEntry {
                key: key.into(),
                label: label.into(),
            })
            .collect(),
    }
}

/// Projette la carte. Déterministe : mêmes données + même requête ⇒ même
/// projection (`MAP-012`).
pub fn project(data: &MapDataset, query: &MapQuery) -> MapProjection {
    let (query, mut anomalies) = query.normalized(data);
    let mut layout = Layout {
        nodes: vec![],
        districts: vec![],
    };

    match query.level {
        MapLevel::Enterprise => project_enterprise(data, &query, &mut layout),
        MapLevel::Portfolio => project_portfolio(data, &query, &mut layout),
        MapLevel::Product => project_product(data, &query, &mut layout),
        MapLevel::Application => project_application(data, &query, &mut layout),
        MapLevel::Infrastructure => project_infrastructure(data, &query, &mut layout),
    }

    // Une ancre l'emporte toujours sur l'heuristique, sans changer le quartier.
    let anchors: HashMap<(ObjectId, MapLevel), &MapAnchor> = data
        .anchors
        .iter()
        .map(|anchor| ((anchor.object_id, anchor.level), anchor))
        .collect();
    for node in &mut layout.nodes {
        if let Some(anchor) = anchors.get(&(node.object_id, query.level)) {
            node.x = anchor.x;
            node.y = anchor.y;
            if anchor.district_id.is_some() {
                node.district_id = anchor.district_id.clone();
            }
        }
    }
    resolve_anchor_conflicts(&mut layout.nodes);
    let raw_nodes = layout.nodes.len();
    let limit = node_limit(query.level);
    let mut edge_nodes = node_membership(&layout.nodes);
    if raw_nodes > limit {
        edge_nodes = aggregate_layout(&mut layout, &query);
    }
    let expanded: BTreeSet<&str> = query
        .expanded_districts
        .iter()
        .map(String::as_str)
        .collect();
    for district in &mut layout.districts {
        district.show_child_links = expanded.contains(district.id.as_str());
    }
    let groups = group_views(data, &query, &layout.nodes, &edge_nodes);
    let carriers = carrier_groups(&groups);
    let district_carriers = district_carriers(&layout.districts);

    let edges = build_edges(data, &query, &edge_nodes, &carriers, &district_carriers);
    let ports = if query.level == MapLevel::Product {
        query
            .scope
            .id
            .map(|id| product_ports(data, id))
            .unwrap_or_default()
    } else {
        vec![]
    };

    let dataset_anomalies = dataset_anomalies(data);
    anomalies.extend(dataset_anomalies.iter().cloned());
    if raw_nodes > limit {
        anomalies.push(MapAnomaly::new(
            "MAP-ERR-003",
            format!(
                "{raw_nodes} nœuds visibles : agrégation par quartier en {} nœuds (limite {limit}).",
                layout.nodes.len()
            ),
            false,
            None,
        ));
    }
    anomalies.sort_by(|a, b| {
        a.code
            .cmp(&b.code)
            .then_with(|| a.object_id.cmp(&b.object_id))
    });
    anomalies.dedup_by(|a, b| a.code == b.code && a.object_id == b.object_id);
    let anomaly_count = anomalies.len();
    let hidden = data
        .products
        .len()
        .saturating_sub(
            layout
                .nodes
                .iter()
                .filter(|n| n.object_kind == MapObjectKind::Product)
                .count(),
        )
        .max(0);

    let counts = MapCounts {
        districts: layout.districts.len(),
        nodes: layout.nodes.len(),
        edges: edges.len(),
        aggregated_edges: edges.iter().filter(|edge| edge.aggregated).count(),
        interfaces: data.interfaces.len(),
        anomalies: anomaly_count,
        hidden,
    };
    let overlay_legends: Vec<MapLegend> = query
        .lenses
        .iter()
        .skip(1)
        .map(|lens| legend(*lens))
        .collect();

    MapProjection {
        breadcrumb: breadcrumb(data, &query),
        districts: layout.districts,
        nodes: layout.nodes,
        edges,
        ports,
        groups,
        legend: legend(query.primary_lens()),
        overlay_legends,
        counts,
        anomalies,
        source_revision: data.revision,
        query,
    }
}

fn resolve_anchor_conflicts(nodes: &mut [MapNode]) {
    let mut seen: BTreeMap<(u64, u64), String> = BTreeMap::new();
    for node in nodes {
        let base_x = node.x;
        let base_y = node.y;
        let mut shift = 0usize;
        loop {
            let x = base_x + 24.0 * shift as f64;
            let y = base_y + 24.0 * shift as f64;
            let key = (x.to_bits(), y.to_bits());
            if let std::collections::btree_map::Entry::Vacant(e) = seen.entry(key) {
                node.x = x;
                node.y = y;
                e.insert(node.id.clone());
                break;
            }
            shift += 1;
        }
    }
}

fn group_views(
    data: &MapDataset,
    query: &MapQuery,
    nodes: &[MapNode],
    membership: &BTreeMap<ObjectId, String>,
) -> Vec<MapGroupView> {
    let mut groups: Vec<MapGroupView> = data
        .groups
        .iter()
        .filter(|group| group.level == query.level)
        .filter_map(|group| {
            let member_ids: BTreeSet<String> = group
                .object_ids
                .iter()
                .filter_map(|id| membership.get(id).cloned())
                .collect();
            let members: Vec<&MapNode> = nodes
                .iter()
                .filter(|node| member_ids.contains(&node.id))
                .collect();
            if members.is_empty() {
                return None;
            }
            if let Some(bounds) = group.bounds {
                return Some(MapGroupView {
                    id: group.id,
                    name: group.name.clone(),
                    level: group.level,
                    node_ids: members.iter().map(|node| node.id.clone()).collect(),
                    manual_bounds: true,
                    show_child_links: group.show_child_links,
                    x: bounds.x,
                    y: bounds.y,
                    w: bounds.w,
                    h: bounds.h,
                });
            }
            let min_x = members
                .iter()
                .map(|node| node.x)
                .fold(f64::INFINITY, f64::min);
            let min_y = members
                .iter()
                .map(|node| node.y)
                .fold(f64::INFINITY, f64::min);
            let max_x = members
                .iter()
                .map(|node| node.x + node.w)
                .fold(f64::NEG_INFINITY, f64::max);
            let max_y = members
                .iter()
                .map(|node| node.y + node.h)
                .fold(f64::NEG_INFINITY, f64::max);
            Some(MapGroupView {
                id: group.id,
                name: group.name.clone(),
                level: group.level,
                node_ids: members.iter().map(|node| node.id.clone()).collect(),
                manual_bounds: false,
                show_child_links: group.show_child_links,
                x: min_x - 12.0,
                y: min_y - 30.0,
                w: max_x - min_x + 24.0,
                h: max_y - min_y + 42.0,
            })
        })
        .collect();
    groups.sort_by(|left, right| left.name.cmp(&right.name));
    groups
}

/// Nœud appartenant à un cadre qui porte les liaisons à la place de ses
/// enfants. Les cadres actifs (`show_child_links`) n'y figurent pas : leurs
/// enfants conservent leurs propres arêtes.
fn carrier_groups(groups: &[MapGroupView]) -> BTreeMap<String, ObjectId> {
    let mut carriers = BTreeMap::new();
    for group in groups.iter().filter(|group| !group.show_child_links) {
        for node_id in &group.node_ids {
            carriers.entry(node_id.clone()).or_insert(group.id);
        }
    }
    carriers
}

/// Nœud appartenant à un quartier qui porte les liaisons à la place de ses
/// enfants. Le quartier est le conteneur extérieur : il l'emporte sur un
/// groupe authored plus local.
fn district_carriers(districts: &[MapDistrict]) -> BTreeMap<String, String> {
    let mut carriers = BTreeMap::new();
    for district in districts
        .iter()
        .filter(|district| !district.show_child_links)
    {
        for node_id in &district.node_ids {
            carriers
                .entry(node_id.clone())
                .or_insert_with(|| district.id.clone());
        }
    }
    carriers
}

fn node_membership(nodes: &[MapNode]) -> BTreeMap<ObjectId, String> {
    nodes
        .iter()
        .map(|node| (node.object_id, node.id.clone()))
        .collect()
}

fn aggregate_kind(level: MapLevel) -> MapObjectKind {
    match level {
        MapLevel::Enterprise | MapLevel::Portfolio => MapObjectKind::Product,
        MapLevel::Product => MapObjectKind::Application,
        MapLevel::Application => MapObjectKind::Component,
        MapLevel::Infrastructure => MapObjectKind::Node,
    }
}

fn synthetic_object_id(seed: &str) -> ObjectId {
    let mut hash: u128 = 0xcbf2_9ce4_8422_2325;
    for byte in seed.bytes() {
        hash ^= byte as u128;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    ObjectId::from_parts((hash >> 64) as u64, hash)
}

fn aggregate_route(query: &MapQuery, district: Option<&MapDistrict>) -> String {
    let Some(district) = district else {
        return "#/map".into();
    };
    match (query.level, district.kind) {
        (MapLevel::Enterprise | MapLevel::Portfolio, DistrictKind::ValueStream) => {
            let Some(id) = district.object_id else {
                return "#/map".into();
            };
            let level = if query.level == MapLevel::Enterprise {
                MapLevel::Portfolio
            } else {
                MapLevel::Product
            };
            format!(
                "#/map?{}",
                MapQuery::default()
                    .at_scope(MapScope::value_stream(id))
                    .level(level)
                    .to_query_string()
            )
        }
        (MapLevel::Enterprise | MapLevel::Portfolio, DistrictKind::PlatformGroup) => {
            let mut next = MapQuery::default().level(query.level);
            next.filters.product_kinds = vec![ProductKind::Platform];
            format!("#/map?{}", next.to_query_string())
        }
        (MapLevel::Enterprise | MapLevel::Portfolio, DistrictKind::Unassigned) => {
            "#/products".into()
        }
        (MapLevel::Product, _) => query
            .scope
            .id
            .map(|id| format!("#/products/{id}"))
            .unwrap_or_else(|| "#/map".into()),
        (MapLevel::Application, _) => query
            .scope
            .id
            .map(|id| format!("#/applications/{id}"))
            .unwrap_or_else(|| "#/map".into()),
        _ => "#/map".into(),
    }
}

fn aggregate_layout(layout: &mut Layout, query: &MapQuery) -> BTreeMap<ObjectId, String> {
    let mut order: Vec<Option<String>> = Vec::new();
    let mut by_district: BTreeMap<Option<String>, Vec<MapNode>> = BTreeMap::new();
    for node in std::mem::take(&mut layout.nodes) {
        let key = node.district_id.clone();
        if !by_district.contains_key(&key) {
            order.push(key.clone());
        }
        by_district.entry(key).or_default().push(node);
    }

    let mut mapping = BTreeMap::new();
    let mut nodes = Vec::with_capacity(order.len());
    for key in order {
        let Some(members) = by_district.remove(&key) else {
            continue;
        };
        let district = key
            .as_deref()
            .and_then(|id| layout.districts.iter().find(|district| district.id == id));
        let label = district
            .map(|district| district.label.clone())
            .unwrap_or_else(|| "Agrégat".into());
        let route = aggregate_route(query, district);
        let aggregate_id = format!(
            "aggregate:{}:{}",
            query.level.as_str().to_ascii_lowercase(),
            key.as_deref().unwrap_or("none")
        );
        let object_id = synthetic_object_id(&aggregate_id);
        let count = members.len();
        let x = members
            .iter()
            .map(|node| node.x)
            .fold(f64::INFINITY, f64::min);
        let y = members
            .iter()
            .map(|node| node.y)
            .fold(f64::INFINITY, f64::min);
        let criticality = members
            .iter()
            .filter_map(|node| node.criticality)
            .reduce(max_criticality);
        for member in &members {
            mapping.insert(member.object_id, aggregate_id.clone());
        }
        nodes.push(MapNode {
            id: aggregate_id,
            object_id,
            object_kind: aggregate_kind(query.level),
            label,
            sublabel: Some(format!("{count} objets agrégés")),
            status: None,
            criticality,
            parent_node_id: None,
            district_id: key,
            x,
            y,
            w: NODE_W,
            h: NODE_H,
            aggregate_count: Some(count),
            expandable: route != "#/map",
            color_key: "aggregate".into(),
            route,
            badges: vec![format!("{count} objets")],
            overlay_marks: vec![],
            focused: false,
        });
    }
    layout.nodes = nodes;
    mapping
}

fn node_limit(level: MapLevel) -> usize {
    match level {
        MapLevel::Enterprise | MapLevel::Portfolio => 500,
        MapLevel::Product => 200,
        MapLevel::Application | MapLevel::Infrastructure => 150,
    }
}

fn visible_products<'a>(data: &'a MapDataset, filter: &MapFilter) -> Vec<&'a Product> {
    let mut products: Vec<&Product> = data
        .products
        .iter()
        .filter(|product| filter.accepts_product(data, product))
        .collect();
    products.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    products
}

fn push_product_node(
    data: &MapDataset,
    query: &MapQuery,
    layout: &mut Layout,
    district_index: usize,
    product: &Product,
    index: usize,
) {
    let mut district = layout.districts[district_index].clone();
    push_node(
        layout,
        &mut district,
        data,
        query,
        product.id,
        MapObjectKind::Product,
        product.name.clone(),
        data.team(product.accountable_team_id.unwrap_or(product.id))
            .map(|team| team.name.clone())
            .or_else(|| Some("Sans équipe accountable".into())),
        object_status(data, MapObjectKind::Product, product.id),
        Some(product.criticality),
        index,
    );
    layout.districts[district_index] = district;
}

fn project_enterprise(data: &MapDataset, query: &MapQuery, layout: &mut Layout) {
    let products = visible_products(data, &query.filters);
    let platforms: Vec<&Product> = products
        .iter()
        .copied()
        .filter(|product| product.is_platform())
        .collect();
    let value_streams: Vec<&ValueStream> = {
        let mut list: Vec<&ValueStream> = data.value_streams.iter().collect();
        list.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
        list
    };

    let mut district_index = 0;
    let mut placed: BTreeSet<ObjectId> = BTreeSet::new();
    for value_stream in &value_streams {
        let members: Vec<&Product> = products
            .iter()
            .copied()
            .filter(|product| {
                !product.is_platform() && product.primary_value_stream_id == Some(value_stream.id)
            })
            .collect();
        if members.is_empty() {
            continue;
        }
        let index = add_district(
            layout,
            district_index,
            DistrictKind::ValueStream,
            Some(value_stream.id),
            value_stream.name.clone(),
        );
        for (i, product) in members.iter().enumerate() {
            push_product_node(data, query, layout, index, product, i);
            placed.insert(product.id);
        }
        finish_district(layout, index);
        district_index += 1;
    }

    if !platforms.is_empty() {
        let index = add_district(
            layout,
            district_index,
            DistrictKind::PlatformGroup,
            None,
            "Plateformes partagées".into(),
        );
        for (i, product) in platforms.iter().enumerate() {
            push_product_node(data, query, layout, index, product, i);
            placed.insert(product.id);
        }
        finish_district(layout, index);
        district_index += 1;
    }

    let unassigned: Vec<&Product> = products
        .iter()
        .copied()
        .filter(|product| !placed.contains(&product.id))
        .collect();
    if !unassigned.is_empty() {
        let index = add_district(
            layout,
            district_index,
            DistrictKind::Unassigned,
            None,
            "Non rattaché".into(),
        );
        for (i, product) in unassigned.iter().enumerate() {
            push_product_node(data, query, layout, index, product, i);
        }
        finish_district(layout, index);
    }
}

fn project_portfolio(data: &MapDataset, query: &MapQuery, layout: &mut Layout) {
    let products = visible_products(data, &query.filters);
    // Dans un value stream, les plateformes affichées doivent réellement
    // contribuer à ce stream (étape ou value stream principal). Les autres
    // plateformes partagées n'ont pas de lien et ne doivent pas apparaître.
    let mut value_stream_contribution: Option<BTreeSet<ObjectId>> = None;
    let (scope_label, members): (String, Vec<&Product>) = match query.scope.kind {
        MapScopeKind::ValueStream => {
            let id = query.scope.id;
            let contributing: BTreeSet<ObjectId> = data
                .stages
                .iter()
                .filter(|stage| Some(stage.value_stream_id) == id)
                .flat_map(|stage| stage.product_ids.iter().copied())
                .collect();
            value_stream_contribution = Some(contributing);
            (
                scope_label(data, query.scope),
                products
                    .iter()
                    .copied()
                    .filter(|product| {
                        !product.is_platform() && product.primary_value_stream_id == id
                    })
                    .collect(),
            )
        }
        MapScopeKind::Portfolio => {
            let id = query.scope.id;
            (
                scope_label(data, query.scope),
                products
                    .iter()
                    .copied()
                    .filter(|product| match id {
                        Some(id) => {
                            product.primary_portfolio_id == Some(id)
                                || product.portfolio_ids.contains(&id)
                        }
                        None => false,
                    })
                    .collect(),
            )
        }
        _ => (
            "Entreprise".into(),
            products
                .iter()
                .copied()
                .filter(|product| !product.is_platform())
                .collect(),
        ),
    };

    let index = add_district(
        layout,
        0,
        DistrictKind::ValueStream,
        query.scope.id,
        scope_label.clone(),
    );
    for (i, product) in members.iter().enumerate() {
        push_product_node(data, query, layout, index, product, i);
    }
    finish_district(layout, index);

    let platforms: Vec<&Product> = products
        .iter()
        .copied()
        .filter(|product| product.is_platform())
        .filter(|product| match &value_stream_contribution {
            Some(contributing) => {
                product.primary_value_stream_id == query.scope.id
                    || contributing.contains(&product.id)
            }
            None => true,
        })
        .collect();
    if !platforms.is_empty() {
        let index = add_district(
            layout,
            1,
            DistrictKind::PlatformGroup,
            None,
            "Plateformes partagées".into(),
        );
        for (i, product) in platforms.iter().enumerate() {
            push_product_node(data, query, layout, index, product, i);
        }
        finish_district(layout, index);
    }
}

fn project_product(data: &MapDataset, query: &MapQuery, layout: &mut Layout) {
    let Some(product_id) = query.scope.id else {
        return;
    };
    let Some(product) = data.product(product_id) else {
        return;
    };

    let index = add_district(
        layout,
        0,
        DistrictKind::ProductGroup,
        Some(product.id),
        product.name.clone(),
    );
    let own_applications: Vec<ObjectId> = product.application_ids.clone();
    let mut applications: Vec<&Application> = data
        .applications
        .iter()
        .filter(|application| own_applications.contains(&application.id))
        .collect();
    applications.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));

    // Dépendances externes : une application hors produit reste visible,
    // atténuée, pour montrer les interfaces entrantes et sortantes (MAP-007).
    let mut external: Vec<&Application> = Vec::new();
    for consumption in &data.consumptions {
        let Some(version) = data.interface_version(consumption.interface_version_id) else {
            continue;
        };
        let Some(interface) = data.interface(version.interface_id) else {
            continue;
        };
        let provider = data.application_of_object(interface.provider_object_id);
        let consumer = data.application_of_object(consumption.consumer_object_id);
        if let (Some(provider), Some(consumer)) = (provider, consumer) {
            let provider_inside = own_applications.contains(&provider.id);
            let consumer_inside = own_applications.contains(&consumer.id);
            if provider_inside && !consumer_inside && !external.contains(&consumer) {
                external.push(consumer);
            }
            if consumer_inside && !provider_inside && !external.contains(&provider) {
                external.push(provider);
            }
        }
    }
    external.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));

    if applications.is_empty() {
        // État vide explicite : la frontière produit existe même sans application.
        let mut district = layout.districts[index].clone();
        push_node(
            layout,
            &mut district,
            data,
            query,
            product.id,
            MapObjectKind::Product,
            "Aucune application".into(),
            Some("Ajouter une application au produit".into()),
            Some("EMPTY".into()),
            Some(product.criticality),
            0,
        );
        layout.districts[index] = district;
        if let Some(node) = layout.nodes.last_mut() {
            node.expandable = false;
            node.color_key = "none".into();
        };
    } else {
        for (i, application) in applications.iter().enumerate() {
            let mut district = layout.districts[index].clone();
            push_node(
                layout,
                &mut district,
                data,
                query,
                application.id,
                MapObjectKind::Application,
                application.name.clone(),
                data.team(application.operating_team_id.unwrap_or(application.id))
                    .map(|team| team.name.clone()),
                object_status(data, MapObjectKind::Application, application.id),
                Some(application.criticality),
                i,
            );
            layout.districts[index] = district;
        }
    }
    finish_district(layout, index);

    if !external.is_empty() && query.filters.include_external {
        let index = add_district(
            layout,
            1,
            DistrictKind::ProductGroup,
            None,
            "Dépendances externes".into(),
        );
        for (i, application) in external.iter().enumerate() {
            let mut district = layout.districts[index].clone();
            push_node(
                layout,
                &mut district,
                data,
                query,
                application.id,
                MapObjectKind::Application,
                application.name.clone(),
                data.team(application.operating_team_id.unwrap_or(application.id))
                    .map(|team| team.name.clone()),
                object_status(data, MapObjectKind::Application, application.id),
                Some(application.criticality),
                i,
            );
            layout.districts[index] = district;
        }
        finish_district(layout, index);
    }
}

fn project_application(data: &MapDataset, query: &MapQuery, layout: &mut Layout) {
    let Some(application_id) = query.scope.id else {
        return;
    };
    let Some(application) = data.application(application_id) else {
        return;
    };
    let index = add_district(
        layout,
        0,
        DistrictKind::ProductGroup,
        Some(application.id),
        application.name.clone(),
    );
    let mut components: Vec<&ApplicationComponent> = data
        .components
        .iter()
        .filter(|component| component.application_id == application.id)
        .collect();
    components.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    if components.is_empty() {
        // Application feuille (COTS/SaaS) : la frontière reste visible même
        // sans composant, sinon la page L3 serait un écran blanc.
        let mut district = layout.districts[index].clone();
        push_node(
            layout,
            &mut district,
            data,
            query,
            application.id,
            MapObjectKind::Application,
            application.name.clone(),
            Some("Application feuille · aucun composant".into()),
            object_status(data, MapObjectKind::Application, application.id),
            Some(application.criticality),
            0,
        );
        layout.districts[index] = district;
        if let Some(node) = layout.nodes.last_mut() {
            node.color_key = "package".into();
            node.expandable = false;
        }
        finish_district(layout, index);
        return;
    }
    for (i, component) in components.iter().enumerate() {
        let mut district = layout.districts[index].clone();
        push_node(
            layout,
            &mut district,
            data,
            query,
            component.id,
            MapObjectKind::Component,
            component.name.clone(),
            Some(component.kind.label().into()),
            None,
            None,
            i,
        );
        layout.districts[index] = district;
    }
    finish_district(layout, index);
}

fn project_infrastructure(data: &MapDataset, query: &MapQuery, layout: &mut Layout) {
    let scoped = query.scope.id.and_then(|id| data.node(id));
    let mut nodes: Vec<&TechnologyNode> = data
        .nodes
        .iter()
        .filter(|node| match scoped {
            Some(scoped) => {
                node.id == scoped.id
                    || (node.environment.is_some() && node.environment == scoped.environment)
            }
            None => true,
        })
        .collect();
    nodes.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    let mut environments: Vec<(String, String, Vec<&TechnologyNode>)> = Vec::new();
    for node in nodes {
        let (key, label) = match node.environment {
            Some(environment) => (
                environment.as_str().to_string(),
                environment.label().to_string(),
            ),
            None => ("NONE".into(), "Sans environnement".into()),
        };
        if let Some((_, _, members)) = environments.iter_mut().find(|(k, _, _)| *k == key) {
            members.push(node);
        } else {
            environments.push((key, label, vec![node]));
        }
    }
    for (i, (_, label, members)) in environments.iter().enumerate() {
        let index = add_district(
            layout,
            i,
            DistrictKind::Environment,
            None,
            format!("Environnement {label}"),
        );
        for (j, node) in members.iter().enumerate() {
            let mut district = layout.districts[index].clone();
            push_node(
                layout,
                &mut district,
                data,
                query,
                node.id,
                MapObjectKind::Node,
                node.name.clone(),
                Some(node.kind.label().into()),
                object_status(data, MapObjectKind::Node, node.id),
                None,
                j,
            );
            layout.districts[index] = district;
        }
        finish_district(layout, index);
    }
}

fn product_ports(data: &MapDataset, product_id: ObjectId) -> Vec<MapPort> {
    let Some(product) = data.product(product_id) else {
        return vec![];
    };
    let mut interfaces: Vec<&MapInterface> = data
        .interfaces
        .iter()
        .filter(|interface| {
            interface.provider_product_id == Some(product_id)
                || interface.provider_object_id == product_id
                || (product
                    .application_ids
                    .contains(&interface.provider_object_id)
                    && interface.exposure == InterfaceExposure::Product)
        })
        .collect();
    interfaces.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    interfaces
        .into_iter()
        .map(|interface| MapPort {
            interface_id: interface.id,
            name: interface.name.clone(),
            level: interface.level,
            exposure: interface.exposure,
            latest_version: data
                .latest_version(interface.id)
                .map(|version| version.semantic_version.clone()),
            consumer_count: data.consumptions_of_interface(interface.id).len(),
            route: format!("#/interfaces/{}", interface.id),
        })
        .collect()
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum EdgeEndpoint {
    Node(String),
    Group(ObjectId),
    District(String),
}

fn edge_endpoint(
    node_id: &str,
    carriers: &BTreeMap<String, ObjectId>,
    district_carriers: &BTreeMap<String, String>,
) -> EdgeEndpoint {
    if let Some(district_id) = district_carriers.get(node_id) {
        return EdgeEndpoint::District(district_id.clone());
    }
    match carriers.get(node_id) {
        Some(group_id) => EdgeEndpoint::Group(*group_id),
        None => EdgeEndpoint::Node(node_id.to_string()),
    }
}

fn build_edges(
    data: &MapDataset,
    query: &MapQuery,
    node_ids: &BTreeMap<ObjectId, String>,
    carriers: &BTreeMap<String, ObjectId>,
    district_carriers: &BTreeMap<String, String>,
) -> Vec<MapEdge> {
    #[derive(Default)]
    struct Accumulator {
        kind: MapEdgeKind,
        interface_ids: BTreeSet<ObjectId>,
        version_ids: BTreeSet<ObjectId>,
        criticality: Option<Criticality>,
        temporal: Option<String>,
    }

    let mut accumulators: BTreeMap<(EdgeEndpoint, EdgeEndpoint), Accumulator> = BTreeMap::new();
    let date = query.date.as_deref();

    for consumption in &data.consumptions {
        let Some(version) = data.interface_version(consumption.interface_version_id) else {
            continue;
        };
        let Some(interface) = data.interface(version.interface_id) else {
            continue;
        };
        if !query.filters.accepts_interface(interface) {
            continue;
        }
        let temporal = temporal_status(version, date);
        if temporal.as_deref() == Some("EXPIRED") && !query.filters.include_expired {
            continue;
        }

        let provider_objects = provider_objects_for(data, query.level, interface);
        let consumer_objects =
            consumer_objects_for(data, query.level, consumption.consumer_object_id);
        for source_id in &provider_objects {
            let Some(source_node) = node_ids.get(source_id) else {
                continue;
            };
            let source = edge_endpoint(source_node, carriers, district_carriers);
            for target_id in &consumer_objects {
                let Some(target_node) = node_ids.get(target_id) else {
                    continue;
                };
                let target = edge_endpoint(target_node, carriers, district_carriers);
                // Les deux extrémités partagent le même cadre : la liaison est
                // interne au groupe et reste masquée.
                if source == target {
                    continue;
                }
                let entry = accumulators
                    .entry((source.clone(), target.clone()))
                    .or_insert_with(|| Accumulator {
                        kind: edge_kind(query.level, interface.level),
                        interface_ids: BTreeSet::new(),
                        version_ids: BTreeSet::new(),
                        criticality: None,
                        temporal: None,
                    });
                entry.interface_ids.insert(interface.id);
                entry.version_ids.insert(version.id);
                entry.criticality = Some(max_criticality(
                    entry.criticality.unwrap_or(Criticality::Low),
                    max_criticality(interface.criticality, consumption.criticality),
                ));
                let candidate = temporal.clone();
                if entry.temporal.as_deref() != Some("EXPIRED") {
                    entry.temporal = match (entry.temporal.take(), candidate) {
                        (Some(current), Some(next)) => Some(most_constraining(&current, &next)),
                        (current, next) => current.or(next),
                    };
                }
            }
        }
    }

    accumulators
        .into_iter()
        .zip(0..)
        .map(|(((source, target), acc), index)| {
            let count = acc.interface_ids.len();
            let (source_node_id, source_group_id, source_district_id) = match source {
                EdgeEndpoint::Node(id) => (id, None, None),
                EdgeEndpoint::Group(id) => (format!("group:{id}"), Some(id), None),
                EdgeEndpoint::District(id) => (format!("district:{id}"), None, Some(id)),
            };
            let (target_node_id, target_group_id, target_district_id) = match target {
                EdgeEndpoint::Node(id) => (id, None, None),
                EdgeEndpoint::Group(id) => (format!("group:{id}"), Some(id), None),
                EdgeEndpoint::District(id) => (format!("district:{id}"), None, Some(id)),
            };
            MapEdge {
                id: format!("edge-{index}-{}", count),
                kind: acc.kind,
                source_node_id,
                target_node_id,
                source_group_id,
                target_group_id,
                source_district_id,
                target_district_id,
                label: if count > 1 {
                    Some(format!("{count} interfaces"))
                } else {
                    None
                },
                interface_ids: acc.interface_ids.into_iter().collect(),
                interface_version_ids: acc.version_ids.into_iter().collect(),
                count,
                criticality: acc.criticality,
                temporal_status: acc.temporal,
                aggregated: count > 1,
                expandable: true,
                strategic: false,
                lens_classes: query
                    .lenses
                    .iter()
                    .skip(1)
                    .map(|lens| format!("overlay-{}", lens.as_str().to_ascii_lowercase()))
                    .collect(),
            }
        })
        .collect()
}

fn products_of_object(data: &MapDataset, id: ObjectId) -> Vec<ObjectId> {
    if let Some(product) = data.product(id) {
        return vec![product.id];
    }
    if let Some(application) = data.application(id) {
        return data
            .products_using_application(application.id)
            .into_iter()
            .map(|product| product.id)
            .collect();
    }
    if let Some(component) = data.component(id) {
        if let Some(application) = data.application(component.application_id) {
            return data
                .products_using_application(application.id)
                .into_iter()
                .map(|product| product.id)
                .collect();
        }
    }
    vec![]
}

fn provider_objects_for(
    data: &MapDataset,
    level: MapLevel,
    interface: &MapInterface,
) -> Vec<ObjectId> {
    match level {
        MapLevel::Enterprise | MapLevel::Portfolio => {
            if let Some(product_id) = interface.provider_product_id {
                if data.product(product_id).is_some() {
                    return vec![product_id];
                }
            }
            products_of_object(data, interface.provider_object_id)
        }
        MapLevel::Product => data
            .application_of_object(interface.provider_object_id)
            .map(|application| vec![application.id])
            .unwrap_or_default(),
        MapLevel::Application => data
            .component(interface.provider_object_id)
            .map(|component| vec![component.id])
            .unwrap_or_default(),
        MapLevel::Infrastructure => data
            .node_of_object(interface.provider_object_id)
            .map(|node| vec![node.id])
            .unwrap_or_default(),
    }
}

fn consumer_objects_for(data: &MapDataset, level: MapLevel, id: ObjectId) -> Vec<ObjectId> {
    match level {
        MapLevel::Enterprise | MapLevel::Portfolio => products_of_object(data, id),
        MapLevel::Product => data
            .application_of_object(id)
            .map(|application| vec![application.id])
            .unwrap_or_default(),
        MapLevel::Application => data
            .component(id)
            .map(|component| vec![component.id])
            .unwrap_or_default(),
        MapLevel::Infrastructure => data
            .node_of_object(id)
            .map(|node| vec![node.id])
            .unwrap_or_default(),
    }
}

fn edge_kind(level: MapLevel, interface_level: InterfaceLevel) -> MapEdgeKind {
    match level {
        MapLevel::Enterprise | MapLevel::Portfolio => MapEdgeKind::ProductInterface,
        MapLevel::Product => MapEdgeKind::ApplicationInterface,
        MapLevel::Application => MapEdgeKind::ComponentInterface,
        MapLevel::Infrastructure => {
            if interface_level == InterfaceLevel::Infrastructure {
                MapEdgeKind::TechnicalInterface
            } else {
                MapEdgeKind::Deployment
            }
        }
    }
}

fn max_criticality(a: Criticality, b: Criticality) -> Criticality {
    let rank = |value: Criticality| match value {
        Criticality::Critical => 4,
        Criticality::High => 3,
        Criticality::Medium => 2,
        Criticality::Low => 1,
    };
    if rank(a) >= rank(b) {
        a
    } else {
        b
    }
}

fn most_constraining(a: &str, b: &str) -> String {
    let rank = |value: &str| match value {
        "EXPIRED" => 3,
        "SCHEDULED" => 2,
        "ACTIVE" => 1,
        _ => 0,
    };
    if rank(a) >= rank(b) {
        a.into()
    } else {
        b.into()
    }
}

/// État temporel d'une version à la date demandée (`MAP-008`).
pub fn temporal_status(version: &MapInterfaceVersion, date: Option<&str>) -> Option<String> {
    let Some(date) = date else {
        return Some("ACTIVE".into());
    };
    let day = date_only(date);
    if let Some(from) = &version.available_from {
        if day < date_only(from) {
            return Some("SCHEDULED".into());
        }
    }
    if let Some(until) = &version.available_until {
        if day > date_only(until) {
            return Some("EXPIRED".into());
        }
    }
    Some("ACTIVE".into())
}

// ---------------------------------------------------------------------------
// Recherche et helpers d'interface
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapSearchHit {
    pub object_id: ObjectId,
    pub kind: MapObjectKind,
    pub label: String,
    pub detail: String,
    pub route: String,
}

pub fn search(data: &MapDataset, query: &str) -> Vec<MapSearchHit> {
    let needle = query.trim().to_lowercase();
    if needle.len() < 2 {
        return vec![];
    }
    let mut hits = Vec::new();
    for product in &data.products {
        if product.name.to_lowercase().contains(&needle) {
            hits.push(MapSearchHit {
                object_id: product.id,
                kind: MapObjectKind::Product,
                label: product.name.clone(),
                detail: format!(
                    "Produit · {} · {}",
                    product.kind.label(),
                    product.lifecycle.label()
                ),
                route: object_route(MapObjectKind::Product, product.id),
            });
        }
    }
    for team in &data.teams {
        if team.name.to_lowercase().contains(&needle) {
            hits.push(MapSearchHit {
                object_id: team.id,
                kind: MapObjectKind::Team,
                label: team.name.clone(),
                detail: format!("Équipe · {}", team.topology.label()),
                route: object_route(MapObjectKind::Team, team.id),
            });
        }
    }
    for application in &data.applications {
        if application.name.to_lowercase().contains(&needle) {
            hits.push(MapSearchHit {
                object_id: application.id,
                kind: MapObjectKind::Application,
                label: application.name.clone(),
                detail: format!(
                    "Application · {} · {}",
                    application.kind.label(),
                    application.lifecycle.label()
                ),
                route: object_route(MapObjectKind::Application, application.id),
            });
        }
    }
    for capability in &data.capabilities {
        if capability.name.to_lowercase().contains(&needle) {
            hits.push(MapSearchHit {
                object_id: capability.id,
                kind: MapObjectKind::Capability,
                label: capability.name.clone(),
                detail: format!("Capacité · {}", capability.criticality.label()),
                route: object_route(MapObjectKind::Capability, capability.id),
            });
        }
    }
    for node in &data.nodes {
        if node.name.to_lowercase().contains(&needle) {
            let environment = node
                .environment
                .map(|value| value.label().to_string())
                .unwrap_or_else(|| "Environnement non renseigné".into());
            hits.push(MapSearchHit {
                object_id: node.id,
                kind: MapObjectKind::Node,
                label: node.name.clone(),
                detail: format!("Nœud · {} · {}", node.kind.label(), environment),
                route: object_route(MapObjectKind::Node, node.id),
            });
        }
    }
    for interface in &data.interfaces {
        if interface.name.to_lowercase().contains(&needle) {
            hits.push(MapSearchHit {
                object_id: interface.id,
                kind: MapObjectKind::Interface,
                label: interface.name.clone(),
                detail: format!(
                    "Interface · {} · {} · {}",
                    interface.level.label(),
                    interface.exposure.label(),
                    interface.criticality.label()
                ),
                route: object_route(MapObjectKind::Interface, interface.id),
            });
        }
    }
    for value_stream in &data.value_streams {
        if value_stream.name.to_lowercase().contains(&needle) {
            hits.push(MapSearchHit {
                object_id: value_stream.id,
                kind: MapObjectKind::Stage,
                label: value_stream.name.clone(),
                detail: {
                    let stages = data
                        .stages
                        .iter()
                        .filter(|stage| stage.value_stream_id == value_stream.id)
                        .count();
                    format!("Value stream · {stages} étape(s)")
                },
                route: format!("#/value-streams/{}", value_stream.id),
            });
        }
    }
    hits.sort_by(|a, b| a.label.cmp(&b.label));
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{
        product_catalog, ExplorerObjectType, ProductGap, ProductQuery, ProductSort,
    };

    fn id(n: u8) -> ObjectId {
        ObjectId::from_parts(1_700_000_000_000 + n as u64, n as u128)
    }

    fn fixture() -> MapDataset {
        let team_a = Team {
            id: id(1),
            name: "Équipe Souscription".into(),
            topology: TeamTopology::StreamAligned,
            mission: "Posséder le parcours de souscription.".into(),
            interaction_modes: vec![],
            member_user_ids: vec![],
            revision: 1,
        };
        let team_b = Team {
            id: id(2),
            name: "Équipe Paiements".into(),
            topology: TeamTopology::Platform,
            mission: "Fournir le hub de paiement.".into(),
            interaction_modes: vec![],
            member_user_ids: vec![],
            revision: 1,
        };
        let value_stream = ValueStream {
            id: id(3),
            name: "Souscrire un contrat".into(),
            value_proposition: "Un contrat souscrit en moins de dix minutes.".into(),
            stage_ids: vec![id(4), id(5)],
            owner_team_id: Some(team_a.id),
            revision: 1,
        };
        let stages = vec![
            ValueStreamStage {
                id: id(4),
                value_stream_id: value_stream.id,
                name: "Choisir une offre".into(),
                order: 1,
                value_item: "Une offre adaptée".into(),
                capability_ids: vec![id(9)],
                product_ids: vec![id(6)],
                process_ids: vec![],
                revision: 1,
            },
            ValueStreamStage {
                id: id(5),
                value_stream_id: value_stream.id,
                name: "Payer".into(),
                order: 2,
                value_item: "Un paiement encaissé".into(),
                capability_ids: vec![id(10)],
                product_ids: vec![id(6)],
                process_ids: vec![],
                revision: 1,
            },
        ];
        let product = Product {
            id: id(6),
            name: "Parcours Souscription".into(),
            kind: ProductKind::Customer,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(id(20)),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_a.id),
            contributing_team_ids: vec![team_b.id],
            primary_value_stream_id: Some(value_stream.id),
            primary_portfolio_id: None,
            value_proposition: "Souscrire sans friction.".into(),
            capability_ids: vec![id(9), id(10)],
            application_ids: vec![id(7), id(8)],
            revision: 1,
        };
        let platform = Product {
            id: id(12),
            name: "Hub Paiements".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: None,
            portfolio_ids: vec![],
            accountable_team_id: Some(team_b.id),
            contributing_team_ids: vec![],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            value_proposition: "Encaisser pour tous les produits.".into(),
            capability_ids: vec![id(10)],
            application_ids: vec![id(8)],
            revision: 1,
        };
        let applications = vec![
            Application {
                id: id(7),
                name: "Portail Souscription".into(),
                kind: ApplicationKind::Internal,
                lifecycle: LifecycleState::Run,
                criticality: Criticality::High,
                operating_team_id: Some(team_a.id),
                component_ids: vec![id(13)],
                data_object_ids: vec![],
                node_ids: vec![id(16)],
                revision: 1,
            },
            Application {
                id: id(8),
                name: "Payment Hub".into(),
                kind: ApplicationKind::Platform,
                lifecycle: LifecycleState::Run,
                criticality: Criticality::Critical,
                operating_team_id: Some(team_b.id),
                component_ids: vec![],
                data_object_ids: vec![],
                node_ids: vec![id(15)],
                revision: 1,
            },
        ];
        let components = vec![ApplicationComponent {
            id: id(13),
            application_id: id(7),
            name: "Formulaire".into(),
            kind: ComponentKind::Ui,
            interface_ids: vec![id(14)],
            data_object_ids: vec![],
            revision: 1,
        }];
        let interfaces = vec![
            MapInterface {
                id: id(14),
                name: "Payment API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: id(8),
                provider_product_id: Some(platform.id),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::Critical,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterface {
                id: id(17),
                name: "Portail API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: id(7),
                provider_product_id: Some(product.id),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Internal),
                revision: 1,
            },
        ];
        let versions = vec![
            MapInterfaceVersion {
                id: id(18),
                interface_id: id(14),
                semantic_version: "2.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-01-01".into()),
                available_until: None,
                breaking_change: true,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
            MapInterfaceVersion {
                id: id(19),
                interface_id: id(17),
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2025-06-01".into()),
                available_until: Some("2027-01-01".into()),
                breaking_change: false,
                contract_type: None,
                revision: 1,
            },
        ];
        let consumptions = vec![InterfaceConsumption {
            id: id(20),
            interface_version_id: id(18),
            consumer_object_id: id(7),
            criticality: Criticality::Critical,
            since: None,
            until: None,
            revision: 1,
        }];
        let nodes = vec![
            TechnologyNode {
                id: id(15),
                name: "Kubernetes Prod".into(),
                kind: TechnologyNodeKind::Cluster,
                environment: Some(Environment::Prod),
                provider_team_id: Some(team_b.id),
                parent_node_id: None,
                site_id: None,
                application_ids: vec![id(8)],
                lifecycle: LifecycleState::Run,
                revision: 1,
            },
            TechnologyNode {
                id: id(16),
                name: "Cluster Souscription".into(),
                kind: TechnologyNodeKind::Cluster,
                environment: Some(Environment::Prod),
                provider_team_id: Some(team_a.id),
                parent_node_id: None,
                site_id: None,
                application_ids: vec![id(7)],
                lifecycle: LifecycleState::Run,
                revision: 1,
            },
        ];
        let capabilities = vec![
            Capability {
                id: id(9),
                name: "Tarification".into(),
                parent_id: None,
                level: 1,
                maturity: Some(4),
                criticality: Criticality::High,
                revision: 1,
            },
            Capability {
                id: id(10),
                name: "Encaissement".into(),
                parent_id: None,
                level: 1,
                maturity: Some(3),
                criticality: Criticality::Critical,
                revision: 1,
            },
        ];
        MapDataset {
            products: vec![product, platform],
            teams: vec![team_a, team_b],
            value_streams: vec![value_stream],
            stages,
            capabilities,
            applications,
            components,
            interfaces,
            versions,
            consumptions,
            nodes,
            sites: vec![],
            business_unit_sites: vec![],
            business_units: vec![BusinessUnit {
                id: id(20),
                name: "R&D".into(),
                description: "Recherche et développement.".into(),
                parent_id: None,
                revision: 1,
            }],
            portfolios: vec![],
            initiatives: vec![],
            anchors: vec![],
            groups: vec![],
            demo: false,
            revision: 7,
        }
    }

    #[test]
    fn product_requires_accountable_team() {
        let data = fixture();
        let mut product = data.products[0].clone();
        product.accountable_team_id = None;
        assert_eq!(
            product_issue(&data, &product).map(|issue| issue.code),
            Some("PRD-001".into())
        );
        assert!(validate_product(&data, &product).is_err());
        assert!(validate_product(&data, &data.products[0]).is_ok());
    }

    #[test]
    fn saas_without_deployment_is_exempt_from_prd_022() {
        let mut data = fixture();
        let application_id = data.applications[0].id;
        let application = data
            .applications
            .iter_mut()
            .find(|application| application.id == application_id)
            .expect("application de la fixture");
        application.kind = ApplicationKind::Saas;
        application.node_ids.clear();
        assert!(!dataset_anomalies(&data)
            .iter()
            .any(|issue| issue.code == "PRD-022" && issue.object_id == Some(application_id)));
    }

    #[test]
    fn product_primary_value_stream_alone_does_not_count_as_stage_contribution() {
        let mut data = fixture();
        let product_id = id(6);
        for stage in &mut data.stages {
            stage.product_ids.retain(|id| *id != product_id);
        }
        assert!(dataset_anomalies(&data)
            .iter()
            .any(|issue| issue.code == "PRD-002" && issue.object_id == Some(product_id)));
    }

    #[test]
    fn application_is_used_by_products_not_owned() {
        let data = fixture();
        let app = &data.applications[1];
        let users = data.products_using_application(app.id);
        assert_eq!(users.len(), 2, "le hub paiement sert deux produits");
        // Aucun champ de possession n'existe sur l'application : la relation
        // n'est lisible que depuis les produits utilisateurs.
        let shared = dataset_anomalies(&data)
            .into_iter()
            .any(|issue| issue.code == "PRD-006" && issue.object_id == Some(app.id));
        assert!(shared, "l'application partagée est signalée comme couplage");
    }

    #[test]
    fn domain_is_organisation_not_owner() {
        let data = fixture();
        let product = &data.products[0];
        assert_eq!(product.business_unit_id, Some(id(20)));
        // Une équipe reste la seule responsable : le domaine (business unit)
        // n'est pas une équipe et ne peut pas satisfaire `PRD-001`.
        let mut orphan = product.clone();
        orphan.accountable_team_id = None;
        orphan.business_unit_id = Some(id(20));
        assert_eq!(
            product_issue(&data, &orphan).map(|issue| issue.code),
            Some("PRD-001".into())
        );
    }

    #[test]
    fn interface_consumption_requires_version() {
        let data = fixture();
        assert!(validate_consumption(&data, id(99), id(7)).is_err());
        assert!(validate_consumption(&data, id(18), id(7)).is_ok());
    }

    #[test]
    fn map_opens_enterprise() {
        let data = fixture();
        let projection = project(&data, &MapQuery::enterprise());
        assert_eq!(projection.query.level, MapLevel::Enterprise);
        assert_eq!(projection.query.scope.kind, MapScopeKind::Enterprise);
        assert!(projection
            .nodes
            .iter()
            .all(|node| node.object_kind == MapObjectKind::Product));
        assert!(projection
            .nodes
            .iter()
            .any(|node| node.label == "Parcours Souscription"));
    }

    #[test]
    fn map_opens_on_value_streams() {
        let projection = project(&fixture(), &MapQuery::map_default());
        assert_eq!(projection.query.scope.kind, MapScopeKind::Enterprise);
        assert_eq!(projection.query.level, MapLevel::Enterprise);
        assert_eq!(projection.query.primary_lens(), MapLens::Value);
        assert!(!projection.nodes.is_empty());
    }

    #[test]
    fn map_default_lens_is_value() {
        assert_eq!(MapLens::default_for(MapLevel::Enterprise), MapLens::Value);
        assert_eq!(MapLens::default_for(MapLevel::Portfolio), MapLens::Value);
        assert_eq!(MapQuery::map_default().primary_lens(), MapLens::Value);
    }

    #[test]
    fn map_products_are_the_only_nodes_at_l0() {
        let projection = project(&fixture(), &MapQuery::map_default());
        assert!(projection
            .nodes
            .iter()
            .all(|node| node.object_kind == MapObjectKind::Product));
    }

    // -----------------------------------------------------------------------
    // Catalogue produits (D-025)
    // -----------------------------------------------------------------------

    // -----------------------------------------------------------------------
    // Explorer et appartenance (Option B)
    // -----------------------------------------------------------------------

    #[test]
    fn explorer_mine_derives_from_team_membership() {
        let mut data = fixture();
        data.teams
            .iter_mut()
            .find(|team| team.id == id(1))
            .expect("equipe accountable")
            .member_user_ids = vec!["u1".into()];

        let ids = data.responsibility_object_ids("u1");
        assert!(ids.contains(&id(1)), "l'equipe elle-meme");
        assert!(ids.contains(&id(6)), "le produit accountable");
        assert!(ids.contains(&id(3)), "le value stream possede");
        assert!(ids.contains(&id(7)), "l'application operee");
        assert!(!ids.contains(&id(12)), "le produit d'une autre equipe");
    }

    #[test]
    fn explorer_lists_all_navigable_types() {
        let labels: Vec<&str> = ExplorerObjectType::ALL
            .iter()
            .map(|kind| kind.label())
            .collect();
        assert!(labels.contains(&"Produits"));
        assert!(labels.contains(&"Value streams"));
        assert!(labels.contains(&"Capacites") || labels.contains(&"Capacités"));
        assert!(labels.contains(&"Infrastructure"));
        assert_eq!(
            ExplorerObjectType::parse("BUSINESS_UNIT"),
            Some(ExplorerObjectType::BusinessUnit)
        );
    }

    #[test]
    fn explorer_product_view_matches_catalog() {
        let data = fixture();
        let product_query = ProductQuery::home();
        let explorer_query = crate::catalog::ExplorerQuery::products(product_query.clone());
        assert_eq!(explorer_query.object_type, ExplorerObjectType::Product);
        assert_eq!(explorer_query.product, product_query);
        let catalog = product_catalog(&data, &explorer_query.product);
        assert_eq!(catalog.total, 2);
    }

    #[test]
    fn catalog_lists_all_products() {
        let catalog = product_catalog(&fixture(), &ProductQuery::home());
        assert_eq!(catalog.total, 2);
        assert_eq!(catalog.filtered, 2);
    }

    #[test]
    fn catalog_groups_products_by_business_unit() {
        let catalog = product_catalog(&fixture(), &ProductQuery::home());
        assert_eq!(catalog.groups.len(), 2);
        assert_eq!(catalog.groups[0].business_unit_name.as_deref(), Some("R&D"));
        assert_eq!(catalog.groups[0].items.len(), 1);
        assert_eq!(catalog.groups[0].items[0].name, "Parcours Souscription");
        assert_eq!(catalog.groups[1].business_unit_id, None);
        assert_eq!(catalog.groups[1].items.len(), 1);
        assert_eq!(catalog.groups[1].items[0].name, "Hub Paiements");
    }

    #[test]
    fn catalog_filters_by_business_unit() {
        let mut query = ProductQuery::home();
        query.business_unit_ids = vec![id(20)];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 1);
        assert_eq!(catalog.items[0].name, "Parcours Souscription");
        assert_eq!(catalog.items[0].business_unit_name.as_deref(), Some("R&D"));
    }

    #[test]
    fn map_filter_filters_by_domain() {
        let data = fixture();
        let filter = MapFilter {
            business_unit_ids: vec![id(20)],
            ..Default::default()
        };
        let products = visible_products(&data, &filter);
        assert_eq!(products.len(), 1);
        assert_eq!(products[0].name, "Parcours Souscription");

        let unknown = MapFilter {
            business_unit_ids: vec![id(12)],
            ..Default::default()
        };
        assert!(visible_products(&data, &unknown).is_empty());
    }

    // -----------------------------------------------------------------------
    // Hiérarchie des business units (D-027 §4)
    // -----------------------------------------------------------------------

    fn hierarchy_fixture() -> MapDataset {
        MapDataset {
            business_units: vec![
                BusinessUnit {
                    id: id(30),
                    name: "Groupe".into(),
                    description: String::new(),
                    parent_id: None,
                    revision: 1,
                },
                BusinessUnit {
                    id: id(31),
                    name: "R&D".into(),
                    description: String::new(),
                    parent_id: Some(id(30)),
                    revision: 1,
                },
                BusinessUnit {
                    id: id(32),
                    name: "Matériaux".into(),
                    description: String::new(),
                    parent_id: Some(id(31)),
                    revision: 1,
                },
                BusinessUnit {
                    id: id(33),
                    name: "Industrie".into(),
                    description: String::new(),
                    parent_id: None,
                    revision: 1,
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn business_unit_tree_orders_parents_before_children() {
        let data = hierarchy_fixture();
        let names: Vec<(&str, usize)> = data
            .business_units_in_tree_order()
            .into_iter()
            .map(|(unit, depth)| (unit.name.as_str(), depth))
            .collect();
        assert_eq!(
            names,
            vec![
                ("Groupe", 0),
                ("R&D", 1),
                ("Matériaux", 2),
                ("Industrie", 0)
            ]
        );
    }

    #[test]
    fn business_unit_ancestors_and_descendants_are_bounded() {
        let data = hierarchy_fixture();
        let ancestors: Vec<&str> = data
            .business_unit_ancestors(id(32))
            .into_iter()
            .map(|unit| unit.name.as_str())
            .collect();
        assert_eq!(ancestors, vec!["R&D", "Groupe"]);
        let descendants: Vec<&str> = data
            .business_unit_descendants(id(30))
            .into_iter()
            .map(|unit| unit.name.as_str())
            .collect();
        assert_eq!(descendants, vec!["R&D", "Matériaux"]);
        assert_eq!(data.business_unit_depth(id(32)), 2);
    }

    #[test]
    fn capability_descendants_are_ordered_and_bounded() {
        let mut data = fixture();
        data.capabilities.push(Capability {
            id: id(50),
            name: "Enfants".into(),
            parent_id: Some(id(9)),
            level: 2,
            maturity: None,
            criticality: Criticality::High,
            revision: 1,
        });
        data.capabilities.push(Capability {
            id: id(51),
            name: "Petit-enfant".into(),
            parent_id: Some(id(50)),
            level: 3,
            maturity: None,
            criticality: Criticality::Medium,
            revision: 1,
        });
        let descendants: Vec<&str> = data
            .capability_descendants(id(9))
            .into_iter()
            .map(|capability| capability.name.as_str())
            .collect();
        assert_eq!(descendants, vec!["Enfants", "Petit-enfant"]);
    }

    #[test]
    fn business_unit_name_availability_ignores_self() {
        let data = hierarchy_fixture();
        assert!(data.business_unit_name_available("  r&d ", Some(id(31))));
        assert!(!data.business_unit_name_available("r&d", None));
        assert!(!data.business_unit_name_available("  ", Some(id(31))));
    }

    #[test]
    fn business_unit_tree_survives_an_imported_cycle() {
        let mut data = hierarchy_fixture();
        data.business_units[0].parent_id = Some(id(32));
        let ordered = data.business_units_in_tree_order();
        assert_eq!(ordered.len(), data.business_units.len());
    }

    #[test]
    fn catalog_filters_by_team() {
        let mut query = ProductQuery::home();
        query.team_ids = vec![id(2)];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 1);
        assert_eq!(catalog.items[0].name, "Hub Paiements");
    }

    #[test]
    fn catalog_filters_by_value_stream() {
        let mut query = ProductQuery::home();
        query.value_stream_ids = vec![id(3)];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 1);
        assert_eq!(catalog.items[0].name, "Parcours Souscription");
    }

    #[test]
    fn catalog_filters_by_capability() {
        let mut query = ProductQuery::home();
        query.capability_ids = vec![id(10)];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 2);
    }

    #[test]
    fn catalog_filters_by_application() {
        let mut query = ProductQuery::home();
        query.application_ids = vec![id(8)];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 2);
    }

    #[test]
    fn catalog_filter_or_within_facet() {
        let mut query = ProductQuery::home();
        query.kinds = vec![ProductKind::Customer, ProductKind::Platform];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 2);
    }

    #[test]
    fn catalog_filter_and_across_facets() {
        let mut query = ProductQuery::home();
        query.team_ids = vec![id(2)];
        query.kinds = vec![ProductKind::Platform];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 1);
        assert_eq!(catalog.items[0].name, "Hub Paiements");
    }

    #[test]
    fn catalog_gap_without_value_stream() {
        let mut query = ProductQuery::home();
        query.gaps = vec![ProductGap::NoValueStream];
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 1);
        assert_eq!(catalog.items[0].name, "Hub Paiements");
    }

    #[test]
    fn catalog_card_counts_relations() {
        let catalog = product_catalog(&fixture(), &ProductQuery::home());
        let product = catalog
            .items
            .iter()
            .find(|item| item.name == "Parcours Souscription")
            .unwrap();
        assert_eq!(product.capability_count, 2);
        assert_eq!(product.application_count, 2);
        assert_eq!(product.exposed_interface_count, 2);
        assert_eq!(product.consumed_interface_count, 1);
    }

    #[test]
    fn catalog_sorts_by_criticality() {
        let mut query = ProductQuery::home();
        query.sort = ProductSort::Criticality;
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.items[0].name, "Parcours Souscription");
    }

    #[test]
    fn catalog_search_matches_related_objects() {
        let mut query = ProductQuery::home();
        query.search = "Portail API".into();
        let catalog = product_catalog(&fixture(), &query);
        assert_eq!(catalog.filtered, 1);
        assert_eq!(catalog.items[0].name, "Parcours Souscription");
    }

    #[test]
    fn map_does_not_show_components_at_enterprise_level() {
        let data = fixture();
        let projection = project(&data, &MapQuery::enterprise());
        assert!(!projection
            .nodes
            .iter()
            .any(|node| node.object_kind == MapObjectKind::Component));
    }

    #[test]
    fn map_keeps_geometry_across_lenses() {
        let data = fixture();
        let base = MapQuery::enterprise();
        let a = project(&data, &base.clone().with_lens(MapLens::Product));
        let b = project(&data, &base.with_lens(MapLens::Organization));
        assert_eq!(a.nodes.len(), b.nodes.len());
        for (left, right) in a.nodes.iter().zip(b.nodes.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(
                (left.x, left.y, left.w, left.h),
                (right.x, right.y, right.w, right.h)
            );
        }
    }

    #[test]
    fn lens_overlays_add_marks_and_legend_without_moving_nodes() {
        let data = fixture();
        let base = MapQuery::enterprise();
        let single = project(&data, &base.clone());
        let mut query = base;
        query.lenses = vec![MapLens::Product, MapLens::Organization];
        let projection = project(&data, &query);

        assert_eq!(projection.query.primary_lens(), MapLens::Product);
        assert_eq!(projection.overlay_legends.len(), 1);
        assert_eq!(projection.overlay_legends[0].lens, MapLens::Organization);

        let single_node = single
            .nodes
            .iter()
            .find(|node| node.object_id == id(6))
            .expect("produit visible");
        let node = projection
            .nodes
            .iter()
            .find(|node| node.object_id == id(6))
            .expect("produit visible");
        assert_eq!(
            (single_node.x, single_node.y, single_node.w, single_node.h),
            (node.x, node.y, node.w, node.h)
        );
        assert_eq!(single_node.color_key, node.color_key);
        assert!(node
            .overlay_marks
            .iter()
            .any(|mark| mark.lens == MapLens::Organization && mark.label == "Équipe Souscription"));
    }

    #[test]
    fn changing_the_primary_lens_changes_colour_not_overlay_semantics() {
        let data = fixture();
        let mut query = MapQuery::enterprise();
        query.lenses = vec![MapLens::Organization, MapLens::Product];
        let projection = project(&data, &query);
        let node = projection
            .nodes
            .iter()
            .find(|node| node.object_id == id(6))
            .expect("produit visible");
        assert!(node.color_key.starts_with("team-"));
        assert!(node
            .overlay_marks
            .iter()
            .any(|mark| mark.lens == MapLens::Product && mark.label == "En run"));
    }

    #[test]
    fn lens_overlays_style_edges_with_secondary_lens_classes() {
        let data = fixture();
        let mut query = MapQuery::enterprise();
        query.expanded_districts = expanded_districts(&data);
        query.lenses = vec![MapLens::Product, MapLens::Time];
        let projection = project(&data, &query);
        let edge = projection
            .edges
            .iter()
            .find(|edge| edge.source_node_id == format!("product:{}", id(12)))
            .expect("route entre produits");
        assert!(edge.lens_classes.contains(&"overlay-time".to_string()));
    }

    #[test]
    fn map_zooms_enterprise_to_infrastructure() {
        let data = fixture();
        let enterprise = project(&data, &MapQuery::enterprise());
        assert_eq!(enterprise.query.level, MapLevel::Enterprise);

        let product = project(
            &data,
            &MapQuery::default()
                .at_scope(MapScope::product(id(6)))
                .level(MapLevel::Product),
        );
        assert!(product
            .nodes
            .iter()
            .any(|node| node.object_kind == MapObjectKind::Application));

        let application = project(
            &data,
            &MapQuery::default()
                .at_scope(MapScope::application(id(7)))
                .level(MapLevel::Application),
        );
        assert!(application
            .nodes
            .iter()
            .any(|node| node.object_kind == MapObjectKind::Component));

        let infrastructure = project(
            &data,
            &MapQuery::default()
                .at_scope(MapScope::node(id(15)))
                .level(MapLevel::Infrastructure),
        );
        assert!(infrastructure
            .nodes
            .iter()
            .any(|node| node.object_kind == MapObjectKind::Node));
    }

    #[test]
    fn map_aggregate_edge_expands_to_interfaces() {
        let data = fixture();
        let projection = project(&data, &MapQuery::enterprise());
        let edge = projection.edges.first().expect("une route attendue");
        assert!(edge.expandable);
        assert_eq!(edge.interface_ids, vec![id(14)]);
        assert_eq!(edge.count, 1);
        assert!(!edge.interface_version_ids.is_empty());
    }

    #[test]
    fn map_temporal_cursor_does_not_mutate_layout() {
        let data = fixture();
        let base = MapQuery::enterprise();
        let today = project(&data, &base.clone().with_date("2026-11-19"));
        let past = project(&data, &base.with_date("2024-01-01"));
        for (left, right) in today.nodes.iter().zip(past.nodes.iter()) {
            assert_eq!((left.x, left.y), (right.x, right.y));
        }
        assert_eq!(
            past.edges[0].temporal_status.as_deref(),
            Some("SCHEDULED"),
            "en 2024 la version n'est pas encore disponible"
        );
        assert_eq!(
            today.edges[0].temporal_status.as_deref(),
            Some("ACTIVE"),
            "à la date courante la version est active"
        );
    }

    #[test]
    fn map_deep_link_restores_context() {
        let query = MapQuery::from_params(
            &format!("PRODUCT:{}", id(6)),
            "PRODUCT",
            "INTERFACE,TIME",
            Some("2026-11-19"),
            &id(6).to_string(),
            None,
            "read",
        );
        let projection = project(&fixture(), &query);
        assert_eq!(projection.query.scope.kind, MapScopeKind::Product);
        assert_eq!(projection.query.level, MapLevel::Product);
        assert_eq!(
            projection.query.lenses,
            vec![MapLens::Interface, MapLens::Time]
        );
        let restored = MapQuery::from_params(
            &projection.query.scope.to_param(),
            projection.query.level.as_str(),
            "INTERFACE,TIME",
            projection.query.date.as_deref(),
            &id(6).to_string(),
            projection.query.filters.to_param().as_deref(),
            "read",
        );
        assert_eq!(restored, projection.query);
    }

    #[test]
    fn impact_of_expired_version_names_consumer_product_and_team() {
        let mut data = fixture();
        data.versions
            .iter_mut()
            .find(|version| version.id == id(18))
            .expect("version de la fixture")
            .available_until = Some("2027-06-30".into());
        let analysis = impact_of(&data, id(12), "2027-07-01");
        assert_eq!(analysis.source_label, "Hub Paiements");
        let entry = analysis
            .impacts
            .iter()
            .find(|entry| entry.object_id == id(7))
            .expect("l'application consommatrice est impactée");
        assert_eq!(entry.reason, ImpactReason::VersionExpired);
        assert_eq!(entry.via_interface_name.as_deref(), Some("Payment API"));
        assert_eq!(entry.via_version.as_deref(), Some("2.0.0"));
        assert_eq!(entry.product_id, Some(id(6)));
        assert_eq!(entry.product_name.as_deref(), Some("Parcours Souscription"));
        assert_eq!(entry.team_name.as_deref(), Some("Équipe Souscription"));
        assert_eq!(entry.path, vec![id(12), id(7)]);
        assert_eq!(
            entry.path_labels,
            vec!["Hub Paiements", "Portail Souscription"]
        );
        assert_eq!(entry.route, format!("#/applications/{}", id(7)));
    }

    #[test]
    fn impact_of_ignores_versions_that_are_still_available() {
        let analysis = impact_of(&fixture(), id(12), "2026-06-01");
        assert!(analysis.impacts.is_empty());
    }

    #[test]
    fn impact_of_propagates_downstream_consumers_as_dependency() {
        let mut data = fixture();
        data.versions
            .iter_mut()
            .find(|version| version.id == id(18))
            .expect("version de la fixture")
            .available_until = Some("2027-06-30".into());
        data.consumptions.push(InterfaceConsumption {
            id: id(21),
            interface_version_id: id(19),
            consumer_object_id: id(8),
            criticality: Criticality::High,
            since: None,
            until: None,
            revision: 1,
        });
        let analysis = impact_of(&data, id(12), "2027-07-01");
        let downstream = analysis
            .impacts
            .iter()
            .find(|entry| entry.object_id == id(8))
            .expect("le consommateur aval est impacté");
        assert_eq!(downstream.reason, ImpactReason::Dependency);
        assert_eq!(downstream.depth, 2);
        assert_eq!(downstream.path, vec![id(12), id(7), id(8)]);
        assert_eq!(
            downstream.path_labels,
            vec!["Hub Paiements", "Portail Souscription", "Payment Hub"]
        );
    }

    #[test]
    fn map_flags_crowded_level_with_map_003() {
        let data = crowded_fixture();
        let projection = project(&data, &MapQuery::enterprise());
        assert!(projection.nodes.len() <= 500);
        let aggregated: usize = projection
            .nodes
            .iter()
            .filter_map(|node| node.aggregate_count)
            .sum();
        assert_eq!(aggregated, data.products.len());
        assert!(projection
            .anomalies
            .iter()
            .any(|issue| issue.code == "MAP-ERR-003" && !issue.blocking));
    }

    #[test]
    fn map_aggregation_is_deterministic_and_drills_down() {
        let data = crowded_fixture();
        let first = project(&data, &MapQuery::enterprise());
        let second = project(&data, &MapQuery::enterprise());
        assert_eq!(first.nodes, second.nodes);
        assert_eq!(first.edges, second.edges);
        assert!(first
            .nodes
            .iter()
            .all(|node| node.aggregate_count.is_some()));
        let value_stream = first
            .nodes
            .iter()
            .find(|node| node.route.contains("scope=VALUE_STREAM"))
            .expect("agrégat de value stream avec route de drill-down");
        assert!(value_stream.expandable);
        assert!(value_stream.id.starts_with("aggregate:enterprise:"));
    }

    #[test]
    fn map_aggregated_edges_connect_districts() {
        let data = crowded_fixture();
        let projection = project(&data, &MapQuery::enterprise());
        let edge = projection
            .edges
            .iter()
            .find(|edge| {
                edge.source_node_id.starts_with("aggregate:")
                    && edge.target_node_id.starts_with("aggregate:")
            })
            .expect("une route agrégée relie les quartiers");
        assert!(edge.count >= 1);
    }

    #[test]
    fn groups_survive_aggregation_through_membership() {
        let mut data = crowded_fixture();
        data.groups.push(MapGroup {
            id: id(40),
            name: "Paiement".into(),
            level: MapLevel::Enterprise,
            object_ids: vec![id(6), id(12)],
            bounds: None,
            show_child_links: false,
            revision: 1,
        });
        let projection = project(&data, &MapQuery::enterprise());
        assert_eq!(projection.groups.len(), 1);
        assert!(projection.groups[0]
            .node_ids
            .iter()
            .all(|node_id| node_id.starts_with("aggregate:")));
    }

    fn crowded_fixture() -> MapDataset {
        let mut data = fixture();
        let template = data.products[0].clone();
        for index in 0..501u64 {
            let mut product = template.clone();
            product.id = ObjectId::from_parts(10_000 + index, 0);
            product.name = format!("Produit {index}");
            data.products.push(product);
        }
        data
    }

    #[test]
    fn map_does_not_flag_map_003_below_the_limit() {
        let projection = project(&fixture(), &MapQuery::enterprise());
        assert!(!projection
            .anomalies
            .iter()
            .any(|issue| issue.code == "MAP-ERR-003"));
    }

    #[test]
    fn capability_heatmap_counts_coverage_and_sharing() {
        let heatmap = capability_heatmap(&fixture(), CapabilityHeatmapScope::enterprise());
        assert_eq!(heatmap.total, 2);
        assert_eq!(heatmap.covered, 2);
        assert_eq!(heatmap.gaps, 0);
        assert_eq!(heatmap.shared, 1);

        let pricing = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(9))
            .expect("capacité Tarification");
        assert_eq!(pricing.product_count, 1);
        assert_eq!(pricing.application_count, 2);
        assert_eq!(pricing.stage_count, 1);
        assert_eq!(pricing.coverage, 3);
        assert_eq!(pricing.maturity, Some(4.0));
        assert!(!pricing.shared);

        let cash = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(10))
            .expect("capacité Encaissement");
        assert_eq!(cash.product_count, 2);
        assert!(cash.shared);
    }

    #[test]
    fn capability_heatmap_marks_gaps_and_averages_children() {
        let mut data = fixture();
        let pricing = data
            .capabilities
            .iter_mut()
            .find(|capability| capability.id == id(9))
            .expect("capacité Tarification");
        pricing.maturity = None;
        data.capabilities.push(Capability {
            id: id(50),
            name: "Tarification dynamique".into(),
            parent_id: Some(id(9)),
            level: 2,
            maturity: Some(2),
            criticality: Criticality::Medium,
            revision: 1,
        });
        data.capabilities.push(Capability {
            id: id(51),
            name: "Capacité orpheline".into(),
            parent_id: None,
            level: 1,
            maturity: None,
            criticality: Criticality::Low,
            revision: 1,
        });
        let heatmap = capability_heatmap(&data, CapabilityHeatmapScope::enterprise());
        let parent = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(9))
            .expect("capacité parente");
        assert_eq!(parent.maturity, Some(2.0));
        let child = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(50))
            .expect("capacité enfant");
        assert_eq!(child.depth, 1);
        assert!(child.gap);
        assert_eq!(child.coverage, 0);
        let orphan = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(51))
            .expect("capacité orpheline");
        assert!(orphan.gap);
        assert_eq!(heatmap.gaps, 2);
    }

    #[test]
    fn capability_heatmap_rolls_up_coverage_from_children() {
        let mut data = fixture();
        for capability in &mut data.capabilities {
            if capability.id == id(9) {
                capability.parent_id = Some(id(52));
                capability.level = 2;
            }
        }
        data.capabilities.push(Capability {
            id: id(52),
            name: "R&D".into(),
            parent_id: None,
            level: 1,
            maturity: None,
            criticality: Criticality::Critical,
            revision: 1,
        });
        let heatmap = capability_heatmap(&data, CapabilityHeatmapScope::enterprise());
        let root = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(52))
            .expect("capacité racine");
        assert_eq!(root.product_count, 1);
        assert_eq!(root.application_count, 2);
        assert_eq!(root.stage_count, 1);
        assert_eq!(root.coverage, 3);
        assert!(!root.gap);
        assert_eq!(root.maturity, Some(4.0));
    }

    #[test]
    fn capability_heatmap_respects_business_unit_context() {
        let heatmap = capability_heatmap(&fixture(), CapabilityHeatmapScope::business_unit(id(20)));
        let cash = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(10))
            .expect("capacité Encaissement");
        assert_eq!(cash.product_count, 1);
        assert!(!cash.shared);
    }

    #[test]
    fn capability_heatmap_scopes_to_value_stream() {
        let mut data = fixture();
        let stream_id = id(30);
        data.value_streams.push(ValueStream {
            id: stream_id,
            name: "Payer autrement".into(),
            value_proposition: "Un paiement alternatif.".into(),
            stage_ids: vec![id(31)],
            owner_team_id: Some(id(2)),
            revision: 1,
        });
        data.stages.push(ValueStreamStage {
            id: id(31),
            value_stream_id: stream_id,
            name: "Encaisser autrement".into(),
            order: 1,
            value_item: "Un paiement alternatif encaissé".into(),
            capability_ids: vec![id(10)],
            product_ids: vec![id(6)],
            process_ids: vec![],
            revision: 1,
        });
        data.products.push(Product {
            id: id(32),
            name: "Paiement alternatif".into(),
            kind: ProductKind::Customer,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: Some(id(20)),
            portfolio_ids: vec![],
            accountable_team_id: Some(id(2)),
            contributing_team_ids: vec![],
            primary_value_stream_id: Some(stream_id),
            primary_portfolio_id: None,
            value_proposition: "Payer autrement.".into(),
            capability_ids: vec![id(9)],
            application_ids: vec![id(7)],
            revision: 1,
        });

        let heatmap = capability_heatmap(&data, CapabilityHeatmapScope::value_stream(stream_id));
        let pricing = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(9))
            .expect("capacité Tarification");
        assert_eq!(pricing.product_count, 2);
        assert_eq!(pricing.stage_count, 0);
        assert!(pricing.shared);

        let cash = heatmap
            .entries
            .iter()
            .find(|entry| entry.id == id(10))
            .expect("capacité Encaissement");
        // La plateforme hors périmètre réalise aussi cette capacité : si elle
        // était retenue, le compteur passerait à 2.
        assert_eq!(cash.product_count, 1);
        assert_eq!(cash.stage_count, 1);
        assert!(!cash.shared);
    }

    #[test]
    fn capability_heatmap_keeps_gaps_in_value_stream_scope() {
        let mut data = fixture();
        let empty_stream = id(40);
        data.value_streams.push(ValueStream {
            id: empty_stream,
            name: "Value stream sans produit".into(),
            value_proposition: String::new(),
            stage_ids: vec![],
            owner_team_id: None,
            revision: 1,
        });

        let heatmap = capability_heatmap(&data, CapabilityHeatmapScope::value_stream(empty_stream));
        assert_eq!(heatmap.total, data.capabilities.len());
        assert_eq!(heatmap.gaps, heatmap.total);
        assert!(heatmap
            .entries
            .iter()
            .all(|entry| entry.gap && entry.coverage == 0));
    }

    #[test]
    fn map_filter_filters_by_site_through_business_unit() {
        let mut data = fixture();
        data.sites.push(Site {
            id: id(60),
            name: "Europe".into(),
            kind: SiteKind::Region,
            description: String::new(),
            parent_site_id: None,
            revision: 1,
        });
        data.business_unit_sites.push(BusinessUnitSite {
            business_unit_id: id(20),
            site_id: id(60),
            revision: 1,
        });
        let filter = MapFilter {
            site_ids: vec![id(60)],
            ..Default::default()
        };
        let products = visible_products(&data, &filter);
        assert_eq!(products.len(), 1);
        assert_eq!(products[0].id, id(6));

        let query = crate::catalog::ProductQuery {
            site_ids: vec![id(60)],
            ..Default::default()
        };
        let catalog = crate::catalog::product_catalog(&data, &query);
        assert_eq!(catalog.filtered, 1);
        assert_eq!(catalog.items[0].id, id(6));
    }

    #[test]
    fn product_sites_include_deployment_nodes() {
        let mut data = fixture();
        data.sites.push(Site {
            id: id(60),
            name: "Europe".into(),
            kind: SiteKind::Region,
            description: String::new(),
            parent_site_id: None,
            revision: 1,
        });
        data.nodes
            .iter_mut()
            .find(|node| node.id == id(16))
            .expect("nœud de la fixture")
            .site_id = Some(id(60));
        let product = data.product(id(6)).expect("produit de la fixture");
        assert!(data.product_has_site(product, id(60)));
        assert_eq!(data.product_sites(product).len(), 1);

        let filter = MapFilter {
            site_ids: vec![id(60)],
            ..Default::default()
        };
        let products = visible_products(&data, &filter);
        assert_eq!(products.len(), 1);
        assert_eq!(products[0].id, id(6));
    }

    #[test]
    fn map_filter_param_round_trips() {
        let filter = MapFilter {
            product_kinds: vec![ProductKind::Platform, ProductKind::Customer],
            lifecycles: vec![LifecycleState::Run],
            criticalities: vec![Criticality::High],
            team_ids: vec![id(2)],
            business_unit_ids: vec![id(20)],
            site_ids: vec![id(60)],
            interface_levels: vec![InterfaceLevel::Application],
            interface_kinds: vec![InterfaceKind::Api],
            exposures: vec![InterfaceExposure::Product],
            include_external: false,
            include_expired: true,
        };
        let param = filter.to_param().expect("filtre non vide");
        assert_eq!(MapFilter::from_param(&param), filter);
        assert_eq!(
            MapFilter::from_param(&param).to_param().as_deref(),
            Some(param.as_str())
        );
    }

    #[test]
    fn map_filter_param_ignores_unknown_and_invalid_clauses() {
        let filter = MapFilter::from_param(
            "kind:PLATFORM,unknown:x,team:not-an-id,lifecycle:,criticality:HIGH",
        );
        assert_eq!(filter.product_kinds, vec![ProductKind::Platform]);
        assert_eq!(filter.criticalities, vec![Criticality::High]);
        assert!(filter.lifecycles.is_empty());
        assert!(filter.team_ids.is_empty());
    }

    #[test]
    fn map_filter_param_filters_product_nodes() {
        let data = fixture();
        let filter = MapFilter::from_param("kind:PLATFORM");
        let mut query = MapQuery::enterprise();
        query.filters = filter.clone();
        let projection = project(&data, &query);
        let products: Vec<_> = projection
            .nodes
            .iter()
            .filter(|node| node.object_kind == MapObjectKind::Product)
            .collect();
        assert!(!products.is_empty());
        assert!(products.iter().all(|node| node.object_id == id(12)));
        assert_eq!(
            MapQuery::from_params(
                "ENTERPRISE",
                "ENTERPRISE",
                "PRODUCT",
                None,
                "",
                filter.to_param().as_deref(),
                "read",
            )
            .filters,
            filter
        );
    }

    #[test]
    fn map_rejects_unavailable_lens_without_moving_objects() {
        let data = fixture();
        let query = MapQuery::enterprise().with_lens(MapLens::Technology);
        let projection = project(&data, &query);
        assert_eq!(projection.query.lenses, vec![MapLens::Value]);
        assert!(projection
            .anomalies
            .iter()
            .any(|issue| issue.code == "MAP-ERR-004"));
    }

    #[test]
    fn map_unknown_scope_falls_back_to_enterprise() {
        let data = fixture();
        let query = MapQuery::default().at_scope(MapScope::product(id(99)));
        let projection = project(&data, &query);
        assert_eq!(projection.query.scope.kind, MapScopeKind::Enterprise);
        assert!(projection
            .anomalies
            .iter()
            .any(|issue| issue.code == "MAP-ERR-001"));
    }

    #[test]
    fn map_unknown_scope_parameter_is_signalled() {
        let data = fixture();
        let query = MapQuery::from_params("NOPE", "", "", None, "", None, "read");
        let projection = project(&data, &query);
        assert_eq!(projection.query.scope.kind, MapScopeKind::Enterprise);
        assert!(projection
            .anomalies
            .iter()
            .any(|issue| issue.code == "MAP-ERR-001"));
    }

    #[test]
    fn projection_is_deterministic() {
        let data = fixture();
        let query = MapQuery::enterprise();
        let a = project(&data, &query);
        let b = project(&data, &query);
        assert_eq!(a, b);
    }

    #[test]
    fn completeness_signals_are_not_anomalies() {
        assert!(MapAnomaly::new("PRD-033", "", false, None).is_completeness());
        assert!(MapAnomaly::new("PRD-003", "", false, None).is_completeness());
        assert!(!MapAnomaly::new("PRD-006", "", false, None).is_completeness());
        assert!(!MapAnomaly::new("MAP-ERR-002", "", false, None).is_completeness());
    }

    #[test]
    fn value_stream_scope_rejects_product_level() {
        assert!(!MapLevel::Product.compatible_with(MapScopeKind::ValueStream));
        assert_eq!(
            MapLevel::closest_for(MapScopeKind::ValueStream),
            MapLevel::Portfolio
        );
    }

    #[test]
    fn value_stream_product_level_is_corrected_to_portfolio() {
        let data = fixture();
        let query = MapQuery::default()
            .at_scope(MapScope::value_stream(id(3)))
            .level(MapLevel::Product);
        let projection = project(&data, &query);
        assert_eq!(projection.query.level, MapLevel::Portfolio);
        assert!(projection
            .anomalies
            .iter()
            .any(|issue| issue.code == "MAP-ERR-002"));
        assert!(!projection.nodes.is_empty());
    }

    #[test]
    fn value_stream_scope_hides_platforms_without_a_link() {
        let mut data = fixture();
        let query = MapQuery::default()
            .at_scope(MapScope::value_stream(id(3)))
            .level(MapLevel::Portfolio);

        let projection = project(&data, &query);
        assert!(
            projection.nodes.iter().all(|node| node.object_id != id(12)),
            "une plateforme hors périmètre ne doit pas apparaître dans le schéma du value stream"
        );

        // Dès qu'elle contribue à une étape, la plateforme rejoint le schéma.
        data.stages[0].product_ids.push(id(12));
        let projection = project(&data, &query);
        assert!(
            projection.nodes.iter().any(|node| node.object_id == id(12)),
            "une plateforme contributrice reste visible"
        );
    }

    #[test]
    fn anchors_override_heuristic_without_changing_lens() {
        let mut data = fixture();
        data.anchors.push(MapAnchor {
            object_id: id(6),
            level: MapLevel::Enterprise,
            district_id: None,
            x: 11.0,
            y: 22.0,
            pinned: true,
            updated_at: "2026-11-19T00:00:00Z".into(),
            revision: 1,
        });
        let projection = project(&data, &MapQuery::enterprise());
        let node = projection
            .nodes
            .iter()
            .find(|node| node.object_id == id(6))
            .expect("produit visible");
        assert_eq!((node.x, node.y), (11.0, 22.0));
    }

    #[test]
    fn group_manual_bounds_override_the_automatic_box() {
        let mut data = fixture();
        data.groups.push(MapGroup {
            id: id(40),
            name: "Paiement".into(),
            level: MapLevel::Enterprise,
            object_ids: vec![id(6), id(12)],
            bounds: Some(MapGroupBounds {
                x: 10.0,
                y: 20.0,
                w: 300.0,
                h: 200.0,
            }),
            show_child_links: false,
            revision: 2,
        });
        let projection = project(&data, &MapQuery::enterprise());
        let group = &projection.groups[0];
        assert_eq!(
            (group.x, group.y, group.w, group.h),
            (10.0, 20.0, 300.0, 200.0)
        );
    }

    #[test]
    fn anchor_conflicts_are_offset_visually_without_writing_data() {
        let mut data = fixture();
        for object_id in [id(6), id(12)] {
            data.anchors.push(MapAnchor {
                object_id,
                level: MapLevel::Enterprise,
                district_id: None,
                x: 100.0,
                y: 100.0,
                pinned: true,
                updated_at: "2026-11-19T00:00:00Z".into(),
                revision: 1,
            });
        }
        let before = data.anchors.clone();
        let projection = project(&data, &MapQuery::enterprise());
        let first = projection
            .nodes
            .iter()
            .find(|node| node.object_id == id(6))
            .expect("premier produit visible");
        let second = projection
            .nodes
            .iter()
            .find(|node| node.object_id == id(12))
            .expect("second produit visible");
        assert_ne!((first.x, first.y), (second.x, second.y));
        assert_eq!(data.anchors, before);
    }

    #[test]
    fn groups_wrap_visible_nodes_without_moving_them() {
        let mut data = fixture();
        data.groups.push(MapGroup {
            id: id(40),
            name: "Paiement".into(),
            level: MapLevel::Enterprise,
            object_ids: vec![id(6), id(12)],
            bounds: None,
            show_child_links: false,
            revision: 1,
        });
        let base = project(&fixture(), &MapQuery::enterprise());
        let projection = project(&data, &MapQuery::enterprise());
        assert_eq!(projection.groups.len(), 1);
        let group = &projection.groups[0];
        assert_eq!(group.name, "Paiement");
        assert_eq!(group.node_ids.len(), 2);
        for node in projection
            .nodes
            .iter()
            .filter(|node| group.node_ids.contains(&node.id))
        {
            assert!(node.x >= group.x && node.y >= group.y);
            assert!(node.x + node.w <= group.x + group.w);
            assert!(node.y + node.h <= group.y + group.h);
            let original = base
                .nodes
                .iter()
                .find(|candidate| candidate.id == node.id)
                .expect("nœud de base");
            assert_eq!((node.x, node.y), (original.x, original.y));
        }
    }

    fn expanded_districts(data: &MapDataset) -> Vec<String> {
        project(data, &MapQuery::enterprise())
            .districts
            .iter()
            .map(|district| district.id.clone())
            .collect()
    }

    #[test]
    fn districts_carry_child_links_by_default_and_release_them_when_expanded() {
        let data = fixture();
        let projection = project(&data, &MapQuery::enterprise());
        assert!(projection
            .districts
            .iter()
            .all(|district| !district.show_child_links));
        let edge = projection
            .edges
            .first()
            .expect("route portée par les quartiers");
        assert!(edge.source_district_id.is_some());
        assert!(edge.target_district_id.is_some());
        assert!(edge.source_node_id.starts_with("district:"));

        let mut query = MapQuery::enterprise();
        query.expanded_districts = projection
            .districts
            .iter()
            .map(|district| district.id.clone())
            .collect();
        let projection = project(&data, &query);
        let edge = projection.edges.first().expect("route depuis les enfants");
        assert!(edge.source_district_id.is_none());
        assert!(edge.target_district_id.is_none());
        assert_eq!(edge.source_node_id, format!("product:{}", id(12)));
        assert_eq!(edge.target_node_id, format!("product:{}", id(6)));
    }

    #[test]
    fn collapsed_district_hides_internal_links() {
        let mut data = fixture();
        let value_stream_id = data.value_streams[0].id;
        data.products[1].kind = ProductKind::Customer;
        data.products[1].primary_value_stream_id = Some(value_stream_id);
        let projection = project(&data, &MapQuery::enterprise());
        assert_eq!(projection.districts.len(), 1);
        assert!(!projection.districts[0].show_child_links);
        assert!(
            projection.edges.is_empty(),
            "l'intérieur du quartier reste propre : aucune liaison interne"
        );

        let mut query = MapQuery::enterprise();
        query.expanded_districts = vec![projection.districts[0].id.clone()];
        let projection = project(&data, &query);
        assert!(projection.districts[0].show_child_links);
        assert_eq!(projection.edges.len(), 1);
    }

    #[test]
    fn group_carries_child_links_by_default_and_releases_them_when_asked() {
        let mut data = fixture();
        data.groups.push(MapGroup {
            id: id(40),
            name: "Paiement".into(),
            level: MapLevel::Enterprise,
            object_ids: vec![id(12)],
            bounds: None,
            show_child_links: false,
            revision: 1,
        });
        let mut query = MapQuery::enterprise();
        query.expanded_districts = expanded_districts(&data);
        let projection = project(&data, &query);
        let group_id = projection.groups[0].id;
        let edge = projection
            .edges
            .first()
            .expect("route portée par le groupe");
        assert_eq!(edge.source_group_id, Some(group_id));
        assert_eq!(edge.source_node_id, format!("group:{group_id}"));
        assert_eq!(edge.target_group_id, None);
        assert_eq!(edge.target_node_id, format!("product:{}", id(6)));

        data.groups[0].show_child_links = true;
        let projection = project(&data, &query);
        assert!(projection.groups[0].show_child_links);
        let edge = projection.edges.first().expect("route depuis l'enfant");
        assert_eq!(edge.source_group_id, None);
        assert_eq!(edge.source_node_id, format!("product:{}", id(12)));
        assert_eq!(edge.target_node_id, format!("product:{}", id(6)));
    }

    #[test]
    fn group_hides_internal_links_until_child_links_are_shown() {
        let mut data = fixture();
        data.groups.push(MapGroup {
            id: id(40),
            name: "Paiement".into(),
            level: MapLevel::Enterprise,
            object_ids: vec![id(6), id(12)],
            bounds: None,
            show_child_links: false,
            revision: 1,
        });
        let mut query = MapQuery::enterprise();
        query.expanded_districts = expanded_districts(&data);
        let projection = project(&data, &query);
        assert!(!projection.groups[0].show_child_links);
        assert!(
            projection.edges.is_empty(),
            "l'intérieur du groupe reste propre : aucune liaison interne"
        );

        data.groups[0].show_child_links = true;
        let projection = project(&data, &query);
        assert_eq!(projection.edges.len(), 1);
        let edge = &projection.edges[0];
        assert_eq!(edge.source_node_id, format!("product:{}", id(12)));
        assert_eq!(edge.target_node_id, format!("product:{}", id(6)));
    }
}
