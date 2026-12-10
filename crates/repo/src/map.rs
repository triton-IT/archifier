//! Persistance et commandes de la couche native v0.4.
//!
//! Le dépôt historique reste la source de vérité ; la carte est un champ
//! additif du snapshot (`Dataset::map`). Toute écriture passe par `mutate`,
//! donc par la sérialisation atomique et l'index reconstruit.

use crate::{RepoError, RepoResult, Repository};
use archifier_core::map::*;
use archifier_core::ObjectId;
use std::collections::BTreeSet;
use time::format_description::well_known::Rfc3339;

fn issue_error(issue: MapAnomaly) -> RepoError {
    RepoError::new(issue.code, issue.message)
}

fn require_name(name: &str) -> RepoResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(RepoError::new(
            "OBJ-001",
            "Le nom est obligatoire pour créer un objet de carte.",
        ));
    }
    if name.chars().count() > 120 {
        return Err(RepoError::new("OBJ-002", "Le nom dépasse 120 caractères."));
    }
    Ok(name.to_string())
}

fn ensure_business_unit_name_free(
    data: &MapDataset,
    name: &str,
    except: Option<ObjectId>,
) -> RepoResult<()> {
    if data.business_unit_name_available(name, except) {
        return Ok(());
    }
    Err(RepoError::new(
        "BU-002",
        "Une business unit porte déjà ce nom.",
    ))
}

/// Vérifie qu'une unité peut être rattachée à `parent_id` sans créer de cycle.
fn validate_business_unit_parent(
    data: &MapDataset,
    unit_id: ObjectId,
    parent_id: Option<ObjectId>,
) -> RepoResult<()> {
    let Some(parent_id) = parent_id else {
        return Ok(());
    };
    if parent_id == unit_id {
        return Err(RepoError::new(
            "BU-004",
            "Une business unit ne peut pas être sa propre parente.",
        ));
    }
    if data.business_unit(parent_id).is_none() {
        return Err(RepoError::new(
            "BU-404",
            "Business unit parente introuvable.",
        ));
    }
    let mut cursor = Some(parent_id);
    let mut seen = BTreeSet::new();
    while let Some(id) = cursor {
        if !seen.insert(id) {
            break;
        }
        if id == unit_id {
            return Err(RepoError::new(
                "BU-006",
                "Une business unit ne peut pas descendre de l'une de ses descendantes.",
            ));
        }
        cursor = data.business_unit(id).and_then(|unit| unit.parent_id);
    }
    Ok(())
}

/// Vrai si l'unité `candidate` est `ancestor` ou l'une de ses descendantes.
fn business_unit_is_within(data: &MapDataset, candidate: ObjectId, ancestor: ObjectId) -> bool {
    candidate == ancestor
        || data
            .business_unit_ancestors(candidate)
            .iter()
            .any(|unit| unit.id == ancestor)
}

// ---------------------------------------------------------------------------
// Entrées de commande
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct NewTeam {
    pub name: String,
    pub topology: TeamTopology,
    pub mission: String,
}

#[derive(Debug, Clone, Default)]
pub struct NewValueStream {
    pub name: String,
    pub value_proposition: String,
    pub stages: Vec<String>,
    pub owner_team_id: Option<ObjectId>,
}

#[derive(Debug, Clone, Default)]
pub struct NewProduct {
    pub name: String,
    pub kind: ProductKind,
    pub criticality: Criticality,
    pub lifecycle: LifecycleState,
    pub accountable_team_id: Option<ObjectId>,
    pub business_unit_id: Option<ObjectId>,
    pub primary_value_stream_id: Option<ObjectId>,
    pub primary_portfolio_id: Option<ObjectId>,
    pub application_ids: Vec<ObjectId>,
    pub capability_ids: Vec<ObjectId>,
    pub value_proposition: String,
}

#[derive(Debug, Clone, Default)]
pub struct NewCapability {
    pub name: String,
    pub parent_id: Option<ObjectId>,
    pub criticality: Criticality,
}

#[derive(Debug, Clone, Default)]
pub struct NewApplication {
    pub name: String,
    pub kind: ApplicationKind,
    pub criticality: Criticality,
    pub lifecycle: LifecycleState,
    pub operating_team_id: Option<ObjectId>,
    pub node_ids: Vec<ObjectId>,
}

#[derive(Debug, Clone)]
pub struct NewComponent {
    pub application_id: ObjectId,
    pub name: String,
    pub kind: ComponentKind,
}

#[derive(Debug, Clone)]
pub struct NewInterface {
    pub name: String,
    pub level: InterfaceLevel,
    pub kind: InterfaceKind,
    pub exposure: InterfaceExposure,
    pub criticality: Criticality,
    pub provider_object_id: ObjectId,
    pub provider_product_id: Option<ObjectId>,
    pub data_classification: Option<DataClassification>,
}

#[derive(Debug, Clone)]
pub struct NewVersion {
    pub interface_id: ObjectId,
    pub semantic_version: String,
    pub available_from: Option<String>,
    pub available_until: Option<String>,
    pub breaking_change: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NewNode {
    pub name: String,
    pub kind: TechnologyNodeKind,
    pub environment: Environment,
    pub provider_team_id: Option<ObjectId>,
    pub site_id: Option<ObjectId>,
}

#[derive(Debug, Clone)]
pub struct NewStage {
    pub value_stream_id: ObjectId,
    pub name: String,
    pub value_item: String,
}

#[derive(Debug, Clone, Default)]
pub struct NewBusinessUnit {
    pub name: String,
    pub description: String,
    pub parent_id: Option<ObjectId>,
}

#[derive(Debug, Clone, Default)]
pub struct UpdateBusinessUnit {
    pub name: String,
    pub description: String,
    pub parent_id: Option<ObjectId>,
}

#[derive(Debug, Clone, Default)]
pub struct NewSite {
    pub name: String,
    pub kind: SiteKind,
    pub description: String,
    pub parent_site_id: Option<ObjectId>,
}

#[derive(Debug, Clone, Default)]
pub struct UpdateSite {
    pub name: String,
    pub kind: SiteKind,
    pub description: String,
    pub parent_site_id: Option<ObjectId>,
}

/// Effets d'une suppression de business unit, pour un message exact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BusinessUnitRemoval {
    pub products_detached: usize,
    pub children_reparented: usize,
}

/// Effets d'une fusion de business unit, pour un message exact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BusinessUnitMerge {
    pub products_moved: usize,
    pub children_moved: usize,
}

// ---------------------------------------------------------------------------
// Lecture
// ---------------------------------------------------------------------------

impl Repository {
    pub fn map_data(&self) -> MapDataset {
        self.inner.borrow().data.map.clone()
    }

    pub fn map_is_empty(&self) -> bool {
        self.inner.borrow().data.map.is_empty()
    }

    /// Vrai quand la carte courante est le référentiel d'exemple.
    pub fn map_is_demo(&self) -> bool {
        self.inner.borrow().data.map.demo
    }

    pub fn map_projection(&self, query: &MapQuery) -> MapProjection {
        project(&self.inner.borrow().data.map, query)
    }

    pub fn map_search(&self, needle: &str) -> Vec<MapSearchHit> {
        search(&self.inner.borrow().data.map, needle)
    }

    /// Objets natifs pour la Bibliothèque (nom, type, route).
    pub fn map_inventory(&self) -> Vec<MapSearchHit> {
        let data = self.inner.borrow();
        let mut out = Vec::new();
        for product in &data.data.map.products {
            let team = product
                .accountable_team_id
                .and_then(|id| data.data.map.team(id))
                .map(|team| team.name.clone())
                .unwrap_or_else(|| "Sans équipe".into());
            out.push(MapSearchHit {
                object_id: product.id,
                kind: MapObjectKind::Product,
                label: product.name.clone(),
                detail: format!(
                    "Produit · {} · {} · {} · {}",
                    product.kind.label(),
                    product.lifecycle.label(),
                    product.criticality.label(),
                    team
                ),
                route: format!("#/products/{}", product.id),
            });
        }
        for team in &data.data.map.teams {
            out.push(MapSearchHit {
                object_id: team.id,
                kind: MapObjectKind::Team,
                label: team.name.clone(),
                detail: format!("Équipe · {}", team.topology.label()),
                route: format!("#/teams/{}", team.id),
            });
        }
        for value_stream in &data.data.map.value_streams {
            let stages = data
                .data
                .map
                .stages
                .iter()
                .filter(|stage| stage.value_stream_id == value_stream.id)
                .count();
            out.push(MapSearchHit {
                object_id: value_stream.id,
                kind: MapObjectKind::Stage,
                label: value_stream.name.clone(),
                detail: format!("Value stream · {stages} étape(s)"),
                route: format!("#/value-streams/{}", value_stream.id),
            });
        }
        for application in &data.data.map.applications {
            let team = application
                .operating_team_id
                .and_then(|id| data.data.map.team(id))
                .map(|team| team.name.clone())
                .unwrap_or_else(|| "Sans équipe".into());
            out.push(MapSearchHit {
                object_id: application.id,
                kind: MapObjectKind::Application,
                label: application.name.clone(),
                detail: format!(
                    "Application · {} · {} · {}",
                    application.kind.label(),
                    application.lifecycle.label(),
                    team
                ),
                route: format!("#/applications/{}", application.id),
            });
        }
        for capability in &data.data.map.capabilities {
            out.push(MapSearchHit {
                object_id: capability.id,
                kind: MapObjectKind::Capability,
                label: capability.name.clone(),
                detail: format!("Capacité · {}", capability.criticality.label()),
                route: format!("#/capabilities/{}", capability.id),
            });
        }
        for node in &data.data.map.nodes {
            let environment = node
                .environment
                .map(|value| value.label().to_string())
                .unwrap_or_else(|| "Environnement non renseigné".into());
            out.push(MapSearchHit {
                object_id: node.id,
                kind: MapObjectKind::Node,
                label: node.name.clone(),
                detail: format!("Nœud · {} · {}", node.kind.label(), environment),
                route: format!("#/infrastructure/{}", node.id),
            });
        }
        for interface in &data.data.map.interfaces {
            out.push(MapSearchHit {
                object_id: interface.id,
                kind: MapObjectKind::Interface,
                label: interface.name.clone(),
                detail: format!(
                    "Interface · {} · {} · {}",
                    interface.level.label(),
                    interface.exposure.label(),
                    interface.criticality.label()
                ),
                route: format!("#/interfaces/{}", interface.id),
            });
        }
        out.sort_by(|a, b| a.label.cmp(&b.label));
        out
    }

    pub fn map_anomalies(&self) -> Vec<MapAnomaly> {
        // L'horloge du dépôt est injectée (`now_ms`) : `OffsetDateTime::now_utc`
        // panique dans le runtime wasm sans implémentation d'horloge système.
        let today = self.now().format(&Rfc3339).unwrap_or_default();
        dataset_anomalies_at(&self.inner.borrow().data.map, Some(&today))
    }
}

// ---------------------------------------------------------------------------
// Écritures
// ---------------------------------------------------------------------------

impl Repository {
    pub fn map_create_team(&self, input: NewTeam) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            inner.data.map.teams.push(Team {
                id,
                name,
                topology: input.topology,
                mission: input.mission,
                interaction_modes: vec![],
                member_user_ids: vec![],
                revision: 1,
            });
            inner.data.map.revision += 1;
            Ok(id)
        })
    }

    /// Remplace les membres d'une équipe (Option B).
    ///
    /// L'appartenance est un fait d'organisation, pas une propriété d'objet :
    /// elle alimente « Mes responsabilités » sans modifier les liens de
    /// responsabilité existants.
    pub fn map_set_team_members(&self, team_id: ObjectId, user_ids: Vec<String>) -> RepoResult<()> {
        self.mutate(|inner| {
            for user_id in &user_ids {
                if !inner.data.users.iter().any(|user| &user.id == user_id) {
                    return Err(RepoError::new(
                        "USER-404",
                        "L'utilisateur rattaché à l'équipe n'existe pas.",
                    ));
                }
            }
            let data = &mut inner.data.map;
            let team = data
                .teams
                .iter_mut()
                .find(|team| team.id == team_id)
                .ok_or_else(|| RepoError::new("TEAM-404", "Équipe introuvable."))?;
            let mut seen = BTreeSet::new();
            team.member_user_ids = user_ids
                .into_iter()
                .filter(|id| seen.insert(id.clone()))
                .collect();
            team.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    pub fn map_create_value_stream(&self, input: NewValueStream) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        let labels: Vec<String> = input
            .stages
            .iter()
            .map(|label| label.trim().to_string())
            .filter(|label| !label.is_empty())
            .collect();
        let stage_ids: Vec<ObjectId> = (0..labels.len()).map(|_| self.new_id()).collect();
        self.mutate(|inner| {
            if let Some(team_id) = input.owner_team_id {
                if inner.data.map.team(team_id).is_none() {
                    return Err(RepoError::new(
                        "TEAM-404",
                        "L'équipe propriétaire du value stream n'existe pas.",
                    ));
                }
            }
            let mut stages = Vec::new();
            for (index, (stage_id, label)) in stage_ids.iter().zip(labels.iter()).enumerate() {
                stages.push(ValueStreamStage {
                    id: *stage_id,
                    value_stream_id: id,
                    name: label.clone(),
                    order: index as u32 + 1,
                    value_item: String::new(),
                    capability_ids: vec![],
                    product_ids: vec![],
                    process_ids: vec![],
                    revision: 1,
                });
            }
            inner.data.map.stages.extend(stages);
            inner.data.map.value_streams.push(ValueStream {
                id,
                name,
                value_proposition: input.value_proposition,
                stage_ids,
                owner_team_id: input.owner_team_id,
                revision: 1,
            });
            inner.data.map.revision += 1;
            Ok(id)
        })
    }

    /// Ajoute une étape à la fin d'un value stream existant.
    pub fn map_create_stage(&self, input: NewStage) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let Some(stream) = data.value_stream(input.value_stream_id) else {
                return Err(RepoError::new("VS-404", "Value stream introuvable."));
            };
            let order = data
                .stages
                .iter()
                .filter(|stage| stage.value_stream_id == stream.id)
                .map(|stage| stage.order)
                .max()
                .unwrap_or(0)
                + 1;
            data.stages.push(ValueStreamStage {
                id,
                value_stream_id: input.value_stream_id,
                name,
                order,
                value_item: input.value_item,
                capability_ids: vec![],
                product_ids: vec![],
                process_ids: vec![],
                revision: 1,
            });
            if let Some(stream) = data
                .value_streams
                .iter_mut()
                .find(|stream| stream.id == input.value_stream_id)
            {
                stream.stage_ids.push(id);
                stream.revision += 1;
            }
            data.revision += 1;
            Ok(id)
        })
    }

    /// Rattache un produit à une étape de value stream.
    pub fn map_add_product_to_stage(
        &self,
        stage_id: ObjectId,
        product_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.product(product_id).is_none() {
                return Err(RepoError::new("PRD-404", "Produit introuvable."));
            }
            let stage = data
                .stages
                .iter_mut()
                .find(|stage| stage.id == stage_id)
                .ok_or_else(|| RepoError::new("VS-404", "Étape introuvable."))?;
            if !stage.product_ids.contains(&product_id) {
                stage.product_ids.push(product_id);
                stage.revision += 1;
            }
            data.revision += 1;
            Ok(())
        })
    }

    /// Rattache une capacité à une étape de value stream.
    pub fn map_add_capability_to_stage(
        &self,
        stage_id: ObjectId,
        capability_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.capability(capability_id).is_none() {
                return Err(RepoError::new("CAP-404", "Capacité introuvable."));
            }
            let stage = data
                .stages
                .iter_mut()
                .find(|stage| stage.id == stage_id)
                .ok_or_else(|| RepoError::new("VS-404", "Étape introuvable."))?;
            if !stage.capability_ids.contains(&capability_id) {
                stage.capability_ids.push(capability_id);
                stage.revision += 1;
            }
            data.revision += 1;
            Ok(())
        })
    }

    /// Crée une business unit (domaine), éventuellement enfant d'une unité existante.
    pub fn map_create_business_unit(&self, input: NewBusinessUnit) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            ensure_business_unit_name_free(data, &name, None)?;
            validate_business_unit_parent(data, id, input.parent_id)?;
            data.business_units.push(BusinessUnit {
                id,
                name,
                description: input.description,
                parent_id: input.parent_id,
                revision: 1,
            });
            data.revision += 1;
            Ok(id)
        })
    }

    /// Renomme, re-décrit ou déplace une business unit.
    ///
    /// Un déplacement ne peut ni créer de cycle ni désigner l'unité elle-même.
    /// Toute modification incrémente la révision de l'unité et du jeu de données.
    pub fn map_update_business_unit(
        &self,
        id: ObjectId,
        input: UpdateBusinessUnit,
    ) -> RepoResult<()> {
        let name = require_name(&input.name)?;
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let index = data
                .business_units
                .iter()
                .position(|unit| unit.id == id)
                .ok_or_else(|| RepoError::new("BU-404", "Business unit introuvable."))?;
            ensure_business_unit_name_free(data, &name, Some(id))?;
            validate_business_unit_parent(data, id, input.parent_id)?;
            let unit = &mut data.business_units[index];
            let changed = unit.name != name
                || unit.description != input.description
                || unit.parent_id != input.parent_id;
            if changed {
                unit.name = name;
                unit.description = input.description;
                unit.parent_id = input.parent_id;
                unit.revision += 1;
                data.revision += 1;
            }
            Ok(())
        })
    }

    pub fn map_create_site(&self, input: NewSite) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.sites.iter().any(|site| site.name == name) {
                return Err(RepoError::new(
                    "SITE-002",
                    "Une géographie porte déjà ce nom.",
                ));
            }
            if let Some(parent_id) = input.parent_site_id {
                if data.site(parent_id).is_none() {
                    return Err(RepoError::new(
                        "SITE-404",
                        "Géographie parente introuvable.",
                    ));
                }
            }
            data.sites.push(Site {
                id,
                name,
                kind: input.kind,
                description: input.description,
                parent_site_id: input.parent_site_id,
                revision: 1,
            });
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_update_site(&self, id: ObjectId, input: UpdateSite) -> RepoResult<()> {
        let name = require_name(&input.name)?;
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data
                .sites
                .iter()
                .any(|site| site.id != id && site.name == name)
            {
                return Err(RepoError::new(
                    "SITE-002",
                    "Une géographie porte déjà ce nom.",
                ));
            }
            if input.parent_site_id == Some(id) {
                return Err(RepoError::new(
                    "SITE-003",
                    "Une géographie ne peut pas être sa propre parente.",
                ));
            }
            if let Some(parent_id) = input.parent_site_id {
                if data.site(parent_id).is_none() {
                    return Err(RepoError::new(
                        "SITE-404",
                        "Géographie parente introuvable.",
                    ));
                }
            }
            let site = data
                .sites
                .iter_mut()
                .find(|site| site.id == id)
                .ok_or_else(|| RepoError::new("SITE-404", "Géographie introuvable."))?;
            if site.name != name
                || site.kind != input.kind
                || site.description != input.description
                || site.parent_site_id != input.parent_site_id
            {
                site.name = name;
                site.kind = input.kind;
                site.description = input.description;
                site.parent_site_id = input.parent_site_id;
                site.revision += 1;
                data.revision += 1;
            }
            Ok(())
        })
    }

    pub fn map_delete_site(&self, id: ObjectId) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let before = data.sites.len();
            data.sites.retain(|site| site.id != id);
            if data.sites.len() == before {
                return Err(RepoError::new("SITE-404", "Géographie introuvable."));
            }
            data.business_unit_sites.retain(|link| link.site_id != id);
            for node in &mut data.nodes {
                if node.site_id == Some(id) {
                    node.site_id = None;
                    node.revision += 1;
                }
            }
            data.revision += 1;
            Ok(())
        })
    }

    pub fn map_assign_business_unit_site(
        &self,
        business_unit_id: ObjectId,
        site_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.business_unit(business_unit_id).is_none() {
                return Err(RepoError::new("BU-404", "Business unit introuvable."));
            }
            if let Some(site_id) = site_id {
                if data.site(site_id).is_none() {
                    return Err(RepoError::new("SITE-404", "Géographie introuvable."));
                }
            }
            data.business_unit_sites
                .retain(|link| link.business_unit_id != business_unit_id);
            if let Some(site_id) = site_id {
                data.business_unit_sites.push(BusinessUnitSite {
                    business_unit_id,
                    site_id,
                    revision: 1,
                });
            }
            data.revision += 1;
            Ok(())
        })
    }

    /// Ajoute un rattachement BU → site sans retirer les autres.
    pub fn map_add_business_unit_site(
        &self,
        business_unit_id: ObjectId,
        site_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.business_unit(business_unit_id).is_none() {
                return Err(RepoError::new("BU-404", "Business unit introuvable."));
            }
            if data.site(site_id).is_none() {
                return Err(RepoError::new("SITE-404", "Géographie introuvable."));
            }
            if !data
                .business_unit_sites
                .iter()
                .any(|link| link.business_unit_id == business_unit_id && link.site_id == site_id)
            {
                data.business_unit_sites.push(BusinessUnitSite {
                    business_unit_id,
                    site_id,
                    revision: 1,
                });
                data.revision += 1;
            }
            Ok(())
        })
    }

    pub fn map_remove_business_unit_site(
        &self,
        business_unit_id: ObjectId,
        site_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            data.business_unit_sites.retain(|link| {
                !(link.business_unit_id == business_unit_id && link.site_id == site_id)
            });
            data.revision += 1;
            Ok(())
        })
    }
    ///
    /// Les produits rattachés sont détachés (aucun produit ne disparaît) et les
    /// sous-unités remontent à la parente de l'unité supprimée, ou à la racine.
    pub fn map_delete_business_unit(&self, id: ObjectId) -> RepoResult<BusinessUnitRemoval> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let index = data
                .business_units
                .iter()
                .position(|unit| unit.id == id)
                .ok_or_else(|| RepoError::new("BU-404", "Business unit introuvable."))?;
            let parent_id = data.business_units[index].parent_id;
            data.business_units.remove(index);
            data.business_unit_sites
                .retain(|link| link.business_unit_id != id);

            let mut removal = BusinessUnitRemoval::default();
            for product in &mut data.products {
                if product.business_unit_id == Some(id) {
                    product.business_unit_id = None;
                    product.revision += 1;
                    removal.products_detached += 1;
                }
            }
            for unit in &mut data.business_units {
                if unit.parent_id == Some(id) {
                    unit.parent_id = parent_id;
                    unit.revision += 1;
                    removal.children_reparented += 1;
                }
            }
            data.revision += 1;
            Ok(removal)
        })
    }

    /// Fusionne `source` dans `target` : produits et sous-unités sont déplacés,
    /// puis la source est supprimée. La cible ne peut pas être une descendante
    /// de la source (le déplacement créerait un cycle).
    pub fn map_merge_business_units(
        &self,
        source: ObjectId,
        target: ObjectId,
    ) -> RepoResult<BusinessUnitMerge> {
        if source == target {
            return Err(RepoError::new(
                "BU-005",
                "Une business unit ne peut pas être fusionnée avec elle-même.",
            ));
        }
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.business_unit(source).is_none() || data.business_unit(target).is_none() {
                return Err(RepoError::new("BU-404", "Business unit introuvable."));
            }
            if business_unit_is_within(data, target, source) {
                return Err(RepoError::new(
                    "BU-006",
                    "Impossible de fusionner une business unit dans l'une de ses descendantes.",
                ));
            }

            let mut merge = BusinessUnitMerge::default();
            for product in &mut data.products {
                if product.business_unit_id == Some(source) {
                    product.business_unit_id = Some(target);
                    product.revision += 1;
                    merge.products_moved += 1;
                }
            }
            for unit in &mut data.business_units {
                if unit.parent_id == Some(source) {
                    unit.parent_id = Some(target);
                    unit.revision += 1;
                    merge.children_moved += 1;
                }
            }
            data.business_units.retain(|unit| unit.id != source);
            data.revision += 1;
            Ok(merge)
        })
    }

    /// Rattache un produit à une business unit (une seule, facultative).
    pub fn map_set_product_business_unit(
        &self,
        product_id: ObjectId,
        business_unit_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(unit_id) = business_unit_id {
                if data.business_unit(unit_id).is_none() {
                    return Err(RepoError::new("BU-404", "Business unit introuvable."));
                }
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            if product.business_unit_id != business_unit_id {
                product.business_unit_id = business_unit_id;
                product.revision += 1;
                data.revision += 1;
            }
            Ok(())
        })
    }

    pub fn map_create_product(&self, input: NewProduct) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(team_id) = input.accountable_team_id {
                if data.team(team_id).is_none() {
                    return Err(RepoError::new(
                        "PRD-001",
                        "L'équipe accountable doit exister dans le référentiel.",
                    ));
                }
            }
            if let Some(value_stream_id) = input.primary_value_stream_id {
                if data.value_stream(value_stream_id).is_none() {
                    return Err(RepoError::new(
                        "PRD-033",
                        "Le value stream principal doit exister.",
                    ));
                }
            }
            if let Some(business_unit_id) = input.business_unit_id {
                if data.business_unit(business_unit_id).is_none() {
                    return Err(RepoError::new("BU-404", "La business unit doit exister."));
                }
            }
            if let Some(portfolio_id) = input.primary_portfolio_id {
                if data.portfolio(portfolio_id).is_none() {
                    return Err(RepoError::new(
                        "PRD-033",
                        "Le portefeuille de repli doit exister.",
                    ));
                }
            }
            for application_id in &input.application_ids {
                if data.application(*application_id).is_none() {
                    return Err(RepoError::new(
                        "PRD-005",
                        "Un produit utilise des applications existantes ; il ne les possède pas.",
                    ));
                }
            }
            let product = Product {
                id,
                name,
                kind: input.kind,
                lifecycle: input.lifecycle,
                criticality: input.criticality,
                parent_product_id: None,
                business_unit_id: input.business_unit_id,
                portfolio_ids: input.primary_portfolio_id.into_iter().collect(),
                accountable_team_id: input.accountable_team_id,
                contributing_team_ids: vec![],
                primary_value_stream_id: input.primary_value_stream_id,
                primary_portfolio_id: input.primary_portfolio_id,
                value_proposition: input.value_proposition,
                capability_ids: input.capability_ids,
                application_ids: input.application_ids,
                revision: 1,
            };
            // Un brouillon peut exister sans équipe ; `PRD-001` est vérifié à
            // la publication. La hiérarchie parente est vide à la création.
            data.products.push(product);
            data.revision += 1;
            Ok(id)
        })
    }

    /// Rattache un produit à un parent (`PRD-004`, profondeur max 3).
    pub fn map_set_product_parent(
        &self,
        product_id: ObjectId,
        parent_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(parent_id) = parent_id {
                if parent_id == product_id {
                    return Err(RepoError::new(
                        "PRD-004",
                        "Un produit ne peut pas être son propre parent.",
                    ));
                }
                if data.product(parent_id).is_none() {
                    return Err(RepoError::new(
                        "PRD-004",
                        "Le produit parent est introuvable.",
                    ));
                }
                let mut depth = 1;
                let mut cursor = data.product(parent_id);
                while let Some(current) = cursor {
                    depth += 1;
                    if depth > 3 {
                        return Err(RepoError::new(
                            "PRD-004",
                            "La hiérarchie de produits dépasse trois niveaux.",
                        ));
                    }
                    cursor = current.parent_product_id.and_then(|id| data.product(id));
                }
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            if product.parent_product_id != parent_id {
                product.parent_product_id = parent_id;
                product.revision += 1;
                data.revision += 1;
            }
            Ok(())
        })
    }

    /// Déclare une équipe contributrice (`PRD-010`).
    pub fn map_add_contributing_team(
        &self,
        product_id: ObjectId,
        team_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.team(team_id).is_none() {
                return Err(RepoError::new("TEAM-404", "Équipe introuvable."));
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            if !product.contributing_team_ids.contains(&team_id) {
                product.contributing_team_ids.push(team_id);
                product.revision += 1;
                data.revision += 1;
            }
            Ok(())
        })
    }

    /// Rattache une application existante à un produit : relation d'usage,
    /// jamais de possession (`PRD-005`).
    pub fn map_add_application_to_product(
        &self,
        product_id: ObjectId,
        application_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.application(application_id).is_none() {
                return Err(RepoError::new("APP-404", "Application introuvable."));
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            if !product.application_ids.contains(&application_id) {
                product.application_ids.push(application_id);
                product.revision += 1;
            }
            data.revision += 1;
            Ok(())
        })
    }

    /// Ajoute une capacité réalisée par un produit (`PRD-016`).
    pub fn map_add_capability_to_product(
        &self,
        product_id: ObjectId,
        capability_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.capability(capability_id).is_none() {
                return Err(RepoError::new("CAP-404", "Capacité introuvable."));
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            if !product.capability_ids.contains(&capability_id) {
                product.capability_ids.push(capability_id);
                product.revision += 1;
            }
            data.revision += 1;
            Ok(())
        })
    }

    /// Rattache ou détache un produit de son value stream principal (`PRD-033`).
    pub fn map_set_product_value_stream(
        &self,
        product_id: ObjectId,
        value_stream_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(value_stream_id) = value_stream_id {
                if data.value_stream(value_stream_id).is_none() {
                    return Err(RepoError::new("VS-404", "Value stream introuvable."));
                }
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            product.primary_value_stream_id = value_stream_id;
            product.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    /// Définit l'équipe accountable d'un produit (`PRD-001`).
    pub fn map_set_product_accountable_team(
        &self,
        product_id: ObjectId,
        team_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(team_id) = team_id {
                if data.team(team_id).is_none() {
                    return Err(RepoError::new("TEAM-404", "Équipe introuvable."));
                }
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            product.accountable_team_id = team_id;
            product.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    /// Définit l'équipe opératrice d'une application (`PRD-009`).
    pub fn map_set_application_operating_team(
        &self,
        application_id: ObjectId,
        team_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(team_id) = team_id {
                if data.team(team_id).is_none() {
                    return Err(RepoError::new("TEAM-404", "Équipe introuvable."));
                }
            }
            let application = data
                .applications
                .iter_mut()
                .find(|application| application.id == application_id)
                .ok_or_else(|| RepoError::new("APP-404", "Application introuvable."))?;
            application.operating_team_id = team_id;
            application.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    /// Définit l'équipe propriétaire d'un value stream.
    pub fn map_set_value_stream_owner(
        &self,
        value_stream_id: ObjectId,
        team_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(team_id) = team_id {
                if data.team(team_id).is_none() {
                    return Err(RepoError::new("TEAM-404", "Équipe introuvable."));
                }
            }
            let stream = data
                .value_streams
                .iter_mut()
                .find(|stream| stream.id == value_stream_id)
                .ok_or_else(|| RepoError::new("VS-404", "Value stream introuvable."))?;
            stream.owner_team_id = team_id;
            stream.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    /// Définit l'équipe fournisseur d'un nœud d'infrastructure.
    pub fn map_set_node_provider_team(
        &self,
        node_id: ObjectId,
        team_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(team_id) = team_id {
                if data.team(team_id).is_none() {
                    return Err(RepoError::new("TEAM-404", "Équipe introuvable."));
                }
            }
            let node = data
                .nodes
                .iter_mut()
                .find(|node| node.id == node_id)
                .ok_or_else(|| RepoError::new("NODE-404", "Nœud introuvable."))?;
            node.provider_team_id = team_id;
            node.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    pub fn map_create_capability(&self, input: NewCapability) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let level = input
                .parent_id
                .and_then(|parent_id| data.capability(parent_id))
                .map(|parent| parent.level + 1)
                .unwrap_or(1);
            if level > 3 {
                return Err(RepoError::new(
                    "PRD-017",
                    "La profondeur utile d'une capacité s'arrête à trois niveaux.",
                ));
            }
            data.capabilities.push(Capability {
                id,
                name,
                parent_id: input.parent_id,
                level,
                maturity: None,
                criticality: input.criticality,
                revision: 1,
            });
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_create_application(&self, input: NewApplication) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(team_id) = input.operating_team_id {
                if data.team(team_id).is_none() {
                    return Err(RepoError::new(
                        "PRD-009",
                        "L'équipe opératrice doit exister dans le référentiel.",
                    ));
                }
            }
            for node_id in &input.node_ids {
                if data.node(*node_id).is_none() {
                    return Err(RepoError::new(
                        "PRD-022",
                        "Le nœud de déploiement doit exister.",
                    ));
                }
            }
            let application = Application {
                id,
                name,
                kind: input.kind,
                lifecycle: input.lifecycle,
                criticality: input.criticality,
                operating_team_id: input.operating_team_id,
                component_ids: vec![],
                data_object_ids: vec![],
                node_ids: input.node_ids,
                revision: 1,
            };
            // Un brouillon peut exister sans équipe opératrice ; `PRD-009`
            // est vérifié à la publication.
            data.applications.push(application);
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_create_component(&self, input: NewComponent) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.application(input.application_id).is_none() {
                return Err(RepoError::new("APP-404", "Application introuvable."));
            }
            data.components.push(ApplicationComponent {
                id,
                application_id: input.application_id,
                name,
                kind: input.kind,
                interface_ids: vec![],
                data_object_ids: vec![],
                revision: 1,
            });
            if let Some(application) = data
                .applications
                .iter_mut()
                .find(|application| application.id == input.application_id)
            {
                application.component_ids.push(id);
                application.revision += 1;
            }
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_create_interface(&self, input: NewInterface) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        if input.provider_object_id.as_str().is_empty() {
            return Err(RepoError::new("PRD-024", "Une interface a un fournisseur."));
        }
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.object_label(input.provider_object_id).is_none() {
                return Err(RepoError::new(
                    "PRD-024",
                    "Le fournisseur de l'interface doit exister.",
                ));
            }
            let interface = MapInterface {
                id,
                name,
                level: input.level,
                category: match input.level {
                    InterfaceLevel::Business => InterfaceCategory::Business,
                    InterfaceLevel::Application => InterfaceCategory::Application,
                    InterfaceLevel::Infrastructure => InterfaceCategory::Technical,
                },
                kind: input.kind,
                provider_object_id: input.provider_object_id,
                provider_product_id: input.provider_product_id,
                exposure: input.exposure,
                criticality: input.criticality,
                data_classification: input.data_classification,
                revision: 1,
            };
            validate_interface(data, &interface, false).map_err(issue_error)?;
            data.interfaces.push(interface);
            // Une interface fournie par un composant doit apparaître dans son
            // application : la liste des ports du composant reste la source de
            // vérité de la frontière applicative.
            if let Some(component) = data
                .components
                .iter_mut()
                .find(|component| component.id == input.provider_object_id)
            {
                if !component.interface_ids.contains(&id) {
                    component.interface_ids.push(id);
                    component.revision += 1;
                }
            }
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_create_interface_version(&self, input: NewVersion) -> RepoResult<ObjectId> {
        let version = input.semantic_version.trim();
        if !valid_semver(version) {
            return Err(RepoError::new(
                "PRD-025",
                "La version sémantique doit respecter MAJEUR.MINEUR.CORRECTIF.",
            ));
        }
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let Some(interface) = data.interface(input.interface_id) else {
                return Err(RepoError::new("INT-404", "Interface introuvable."));
            };
            if !version_after_existing(data, interface.id, version) {
                return Err(RepoError::new(
                    "PRD-030",
                    "Une nouvelle version doit être supérieure à la version existante.",
                ));
            }
            data.versions.push(MapInterfaceVersion {
                id,
                interface_id: input.interface_id,
                semantic_version: version.to_string(),
                publication_status: PublicationState::Published,
                available_from: input.available_from,
                available_until: input.available_until,
                breaking_change: input.breaking_change,
                contract_type: None,
                revision: 1,
            });
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_add_interface_consumption(
        &self,
        version_id: ObjectId,
        consumer_object_id: ObjectId,
        criticality: Criticality,
    ) -> RepoResult<ObjectId> {
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            validate_consumption(data, version_id, consumer_object_id).map_err(issue_error)?;
            let already = data.consumptions.iter().any(|consumption| {
                consumption.interface_version_id == version_id
                    && consumption.consumer_object_id == consumer_object_id
            });
            if already {
                return Err(RepoError::new(
                    "PRD-026",
                    "Ce consommateur référence déjà cette version.",
                ));
            }
            data.consumptions.push(InterfaceConsumption {
                id,
                interface_version_id: version_id,
                consumer_object_id,
                criticality,
                since: None,
                until: None,
                revision: 1,
            });
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_create_node(&self, input: NewNode) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(team_id) = input.provider_team_id {
                if data.team(team_id).is_none() {
                    return Err(RepoError::new("TEAM-404", "Équipe introuvable."));
                }
            }
            if let Some(site_id) = input.site_id {
                if data.site(site_id).is_none() {
                    return Err(RepoError::new("SITE-404", "Géographie introuvable."));
                }
            }
            data.nodes.push(TechnologyNode {
                id,
                name,
                kind: input.kind,
                environment: Some(input.environment),
                provider_team_id: input.provider_team_id,
                parent_node_id: None,
                site_id: input.site_id,
                application_ids: vec![],
                lifecycle: LifecycleState::Run,
                revision: 1,
            });
            data.revision += 1;
            Ok(id)
        })
    }

    pub fn map_set_node_site(
        &self,
        node_id: ObjectId,
        site_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(site_id) = site_id {
                if data.site(site_id).is_none() {
                    return Err(RepoError::new("SITE-404", "Géographie introuvable."));
                }
            }
            let node = data
                .nodes
                .iter_mut()
                .find(|node| node.id == node_id)
                .ok_or_else(|| RepoError::new("PRD-022", "Nœud introuvable."))?;
            if node.site_id != site_id {
                node.site_id = site_id;
                node.revision += 1;
                data.revision += 1;
            }
            Ok(())
        })
    }

    pub fn map_deploy_application(
        &self,
        application_id: ObjectId,
        node_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.node(node_id).is_none() {
                return Err(RepoError::new("PRD-022", "Nœud introuvable."));
            }
            let application = data
                .applications
                .iter_mut()
                .find(|application| application.id == application_id)
                .ok_or_else(|| RepoError::new("APP-404", "Application introuvable."))?;
            if !application.node_ids.contains(&node_id) {
                application.node_ids.push(node_id);
                application.revision += 1;
            }
            if let Some(node) = data.nodes.iter_mut().find(|node| node.id == node_id) {
                if !node.application_ids.contains(&application_id) {
                    node.application_ids.push(application_id);
                    node.revision += 1;
                }
            }
            data.revision += 1;
            Ok(())
        })
    }

    /// Crée une interface réelle entre deux objets de la carte, avec sa
    /// première version brouillon et la consommation du côté cible.
    ///
    /// C'est le geste « relier » : une route n'est jamais une flèche anonyme.
    pub fn map_create_interface_between(
        &self,
        provider_object_id: ObjectId,
        consumer_object_id: ObjectId,
        level: InterfaceLevel,
    ) -> RepoResult<ObjectId> {
        let id = self.new_id();
        let version_id = self.new_id();
        let consumption_id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let (_, provider_label) = data.object_label(provider_object_id).ok_or_else(|| {
                RepoError::new("PRD-024", "Le fournisseur de l'interface doit exister.")
            })?;
            let (_, consumer_label) = data.object_label(consumer_object_id).ok_or_else(|| {
                RepoError::new("PRD-026", "Le consommateur de l'interface doit exister.")
            })?;
            let provider_is_product = data.product(provider_object_id).is_some();
            let interface = MapInterface {
                id,
                name: format!("{provider_label} → {consumer_label}"),
                level,
                category: match level {
                    InterfaceLevel::Business => InterfaceCategory::Business,
                    InterfaceLevel::Application => InterfaceCategory::Application,
                    InterfaceLevel::Infrastructure => InterfaceCategory::Technical,
                },
                kind: InterfaceKind::Api,
                provider_object_id,
                provider_product_id: provider_is_product.then_some(provider_object_id),
                exposure: InterfaceExposure::Internal,
                criticality: Criticality::Medium,
                data_classification: None,
                revision: 1,
            };
            validate_interface(data, &interface, false).map_err(issue_error)?;
            data.interfaces.push(interface);
            data.versions.push(MapInterfaceVersion {
                id: version_id,
                interface_id: id,
                semantic_version: "0.1.0".into(),
                publication_status: PublicationState::Draft,
                available_from: None,
                available_until: None,
                breaking_change: false,
                contract_type: None,
                revision: 1,
            });
            data.consumptions.push(InterfaceConsumption {
                id: consumption_id,
                interface_version_id: version_id,
                consumer_object_id,
                criticality: Criticality::Medium,
                since: None,
                until: None,
                revision: 1,
            });
            data.revision += 1;
            Ok(id)
        })
    }

    /// Renomme un objet natif de la carte sans changer son identité.
    ///
    /// Le renommage est volontairement polymorphe : la carte peut éditer un
    /// produit, une équipe, une application, une capacité, un nœud ou une
    /// interface depuis le même panneau.
    pub fn map_rename_object(&self, object_id: ObjectId, name: &str) -> RepoResult<()> {
        let name = require_name(name)?;
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let mut renamed = false;

            macro_rules! try_rename {
                ($items:expr) => {
                    if !renamed {
                        if let Some(item) = $items.iter_mut().find(|item| item.id == object_id) {
                            item.name = name.clone();
                            item.revision += 1;
                            renamed = true;
                        }
                    }
                };
            }

            try_rename!(data.products);
            try_rename!(data.teams);
            try_rename!(data.value_streams);
            try_rename!(data.stages);
            try_rename!(data.capabilities);
            try_rename!(data.applications);
            try_rename!(data.components);
            try_rename!(data.interfaces);
            try_rename!(data.nodes);
            try_rename!(data.business_units);
            try_rename!(data.portfolios);
            try_rename!(data.initiatives);

            if !renamed {
                return Err(RepoError::new("MAP-404", "Objet de carte introuvable."));
            }
            data.revision += 1;
            Ok(())
        })
    }

    /// Déplace un objet sur la carte : crée ou met à jour une ancre
    /// `pinned=true` (`MAP-022`). Le layout authored n'est jamais touché.
    pub fn map_set_anchor(
        &self,
        object_id: ObjectId,
        level: MapLevel,
        x: f64,
        y: f64,
    ) -> RepoResult<()> {
        let updated_at = self
            .now()
            .format(&Rfc3339)
            .unwrap_or_else(|_| String::new());
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.object_label(object_id).is_none() {
                return Err(RepoError::new("MAP-404", "Objet de carte introuvable."));
            }
            if let Some(anchor) = data
                .anchors
                .iter_mut()
                .find(|anchor| anchor.object_id == object_id && anchor.level == level)
            {
                anchor.x = x;
                anchor.y = y;
                anchor.pinned = true;
                anchor.updated_at = updated_at;
                anchor.revision += 1;
            } else {
                data.anchors.push(MapAnchor {
                    object_id,
                    level,
                    district_id: None,
                    x,
                    y,
                    pinned: true,
                    updated_at,
                    revision: 1,
                });
            }
            data.revision += 1;
            Ok(())
        })
    }

    pub fn map_clear_anchor(&self, object_id: ObjectId, level: MapLevel) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            data.anchors
                .retain(|anchor| !(anchor.object_id == object_id && anchor.level == level));
            data.revision += 1;
            Ok(())
        })
    }

    /// Crée un groupe visuel authored (`Grouper`). Les objets ne sont pas
    /// déplacés : la projection calcule une boîte englobante.
    pub fn map_create_group(
        &self,
        name: &str,
        level: MapLevel,
        object_ids: &[ObjectId],
    ) -> RepoResult<ObjectId> {
        let name = require_name(name)?;
        let unique: BTreeSet<ObjectId> = object_ids.iter().copied().collect();
        if unique.is_empty() {
            return Err(RepoError::new(
                "MAP-405",
                "Un groupe doit contenir au moins un objet.",
            ));
        }
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            for object_id in &unique {
                if data.object_label(*object_id).is_none() {
                    return Err(RepoError::new("MAP-404", "Objet de carte introuvable."));
                }
            }
            data.groups.push(MapGroup {
                id,
                name,
                level,
                object_ids: unique.into_iter().collect(),
                bounds: None,
                show_child_links: false,
                revision: 1,
            });
            data.revision += 1;
            Ok(())
        })?;
        Ok(id)
    }

    pub fn map_delete_group(&self, id: ObjectId) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let before = data.groups.len();
            data.groups.retain(|group| group.id != id);
            if data.groups.len() == before {
                return Err(RepoError::new("MAP-406", "Groupe introuvable."));
            }
            data.revision += 1;
            Ok(())
        })
    }

    pub fn map_rename_group(&self, id: ObjectId, name: &str) -> RepoResult<()> {
        let name = require_name(name)?;
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let Some(group) = data.groups.iter_mut().find(|group| group.id == id) else {
                return Err(RepoError::new("MAP-406", "Groupe introuvable."));
            };
            group.name = name;
            group.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    pub fn map_set_group_bounds(&self, id: ObjectId, bounds: MapGroupBounds) -> RepoResult<()> {
        if bounds.w < 80.0 || bounds.h < 48.0 {
            return Err(RepoError::new(
                "MAP-407",
                "Le cadre d'un groupe doit mesurer au moins 80 × 48.",
            ));
        }
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let Some(group) = data.groups.iter_mut().find(|group| group.id == id) else {
                return Err(RepoError::new("MAP-406", "Groupe introuvable."));
            };
            group.bounds = Some(bounds);
            group.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    pub fn map_clear_group_bounds(&self, id: ObjectId) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let Some(group) = data.groups.iter_mut().find(|group| group.id == id) else {
                return Err(RepoError::new("MAP-406", "Groupe introuvable."));
            };
            group.bounds = None;
            group.revision += 1;
            data.revision += 1;
            Ok(())
        })
    }

    /// Choisit qui porte les liaisons du groupe : le cadre (`false`, défaut)
    /// ou les objets enfants (`true`).
    pub fn map_set_group_child_links(&self, id: ObjectId, show: bool) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            let Some(group) = data.groups.iter_mut().find(|group| group.id == id) else {
                return Err(RepoError::new("MAP-406", "Groupe introuvable."));
            };
            if group.show_child_links != show {
                group.show_child_links = show;
                group.revision += 1;
                data.revision += 1;
            }
            Ok(())
        })
    }

    /// Charge un référentiel de démonstration lisible. Sans effet si la carte
    /// contient déjà des objets : aucune donnée utilisateur n'est écrasée.
    pub fn load_demo_map(&self) -> RepoResult<bool> {
        if !self.map_is_empty() {
            return Ok(false);
        }
        for (id, email, name) in [
            ("u1", "claire.martin@example.org", "Claire Martin"),
            ("u2", "samir.benali@example.org", "Samir Benali"),
            ("u3", "julia.rossi@example.org", "Julia Rossi"),
        ] {
            if !self.users().iter().any(|user| user.id == id) {
                self.add_user(id, email, name)?;
            }
        }
        if self.users().iter().any(|user| user.id == "u1") {
            self.set_current_user("u1");
        }
        self.set_quality_role("u1", archifier_core::QualityRole::Admin)?;
        self.set_quality_role("u2", archifier_core::QualityRole::Approver)?;
        self.set_quality_role("u3", archifier_core::QualityRole::Contributor)?;
        let dataset = self.demo_dataset();
        self.mutate(|inner| {
            inner.data.map = dataset;
            inner.data.map.revision += 1;
            Ok(true)
        })?;
        Ok(true)
    }

    /// Quitte le référentiel d'exemple et revient à une carte vierge.
    ///
    /// Sans effet si la carte courante n'est pas l'exemple : les données
    /// utilisateur ne sont jamais effacées par cette commande.
    pub fn exit_demo_map(&self) -> RepoResult<bool> {
        if !self.map_is_demo() {
            return Ok(false);
        }
        self.mutate(|inner| {
            let revision = inner.data.map.revision;
            inner.data.map = MapDataset::default();
            inner.data.map.revision = revision + 1;
            Ok(true)
        })
    }

    /// Référentiel d'exemple : un manufacturier de pneumatiques, de la matière
    /// au pneu industrialisé. Il couvre la formulation des mélanges, la
    /// conception et la simulation du pneu, les essais matériaux et pneus,
    /// l'industrialisation des gammes, la qualification fournisseurs,
    /// l'homologation et les données techniques qui traversent cette chaîne.
    /// La chaîne data on-prem (ingestion, transformation, orchestration,
    /// catalogue, politiques, lineage), la BI et l'IA sont des produits
    /// plateformes distincts ; les données techniques sont un produit de
    /// données qui consomme la plateforme et publie ses contrats aux produits
    /// métier. Sa capability map est volontairement à trois niveaux : un
    /// domaine R&D, des familles de capacités et les aptitudes opérationnelles
    /// réalisées par les produits, pour montrer la décomposition et les écarts.
    fn demo_dataset(&self) -> MapDataset {
        let mut data = MapDataset::default();
        let id = || self.new_id();

        // Identités de toutes les briques du référentiel. Les liens sont
        // déclarés plus bas pour garder une lecture métier du jeu d'exemple.
        let team_design = id();
        let team_material = id();
        let team_test = id();
        let team_industrial = id();
        let team_data = id();
        let team_quality = id();
        let team_research = id();
        let team_sustain = id();
        let team_bi = id();
        let team_ai = id();
        let team_data_products = id();

        let vs_develop = id();
        let vs_qualify = id();
        let vs_industrialize = id();
        let vs_research = id();
        let vs_sustain = id();

        let stage_market = id();
        let stage_formulate = id();
        let stage_architect = id();
        let stage_test = id();
        let stage_industrialize = id();
        let stage_launch = id();
        let stage_need = id();
        let stage_select = id();
        let stage_characterize = id();
        let stage_supplier = id();
        let stage_process = id();
        let stage_pilot = id();
        let stage_ramp = id();
        let stage_series = id();
        let stage_scan = id();
        let stage_explore = id();
        let stage_prototype = id();
        let stage_prove = id();
        let stage_mature = id();
        let stage_monitor = id();
        let stage_diagnose = id();
        let stage_change = id();
        let stage_deploy = id();

        let cap_rd = id();
        let cap_innovation_family = id();
        let cap_materials_family = id();
        let cap_product_family = id();
        let cap_validation_family = id();
        let cap_industrialization_family = id();
        let cap_compliance_family = id();
        let cap_data_family = id();
        let cap_sustain_family = id();

        let cap_design = id();
        let cap_formulation = id();
        let cap_material = id();
        let cap_architecture = id();
        let cap_simulation = id();
        let cap_test_material = id();
        let cap_test_tire = id();
        let cap_industrial = id();
        let cap_quality = id();
        let cap_supplier = id();

        let cap_watch = id();
        let cap_exploratory = id();
        let cap_ip = id();
        let cap_partnerships = id();
        let cap_characterization = id();
        let cap_eco_material = id();
        let cap_optimization = id();
        let cap_track_test = id();
        let cap_correlation = id();
        let cap_tooling = id();
        let cap_transfer = id();
        let cap_regulation = id();
        let cap_traceability = id();
        let cap_plm = id();
        let cap_technical_data = id();
        let cap_hpc = id();
        let cap_lims = id();
        let cap_sustain_performance = id();
        let cap_change_management = id();
        let cap_data_platform_family = id();
        let cap_ingestion = id();
        let cap_transformation = id();
        let cap_catalog = id();
        let cap_data_access = id();
        let cap_analytics = id();
        let cap_data_science = id();
        let cap_mlops = id();

        let app_plm = id();
        let app_cao = id();
        let app_formulation = id();
        let app_lims = id();
        let app_bench = id();
        let app_mes = id();
        let app_qms = id();
        let app_data = id();
        let app_ged = id();
        let app_ingestion = id();
        let app_dbt = id();
        let app_orchestrator = id();
        let app_trino = id();
        let app_polaris = id();
        let app_opa = id();
        let app_openmetadata = id();
        let app_superset = id();
        let app_powerbi = id();
        let app_dataiku = id();
        let app_jupyter = id();

        let prod_design = id();
        let prod_material = id();
        let prod_test = id();
        let prod_industrial = id();
        let prod_data = id();
        let prod_quality = id();
        let prod_research = id();
        let prod_sustain = id();
        let prod_platform = id();
        let prod_bi = id();
        let prod_ai = id();

        let node_hpc = id();
        let node_plm = id();
        let node_lab = id();
        let node_lake = id();
        let node_ot = id();
        let node_data_platform = id();
        let node_bi = id();
        let node_ds = id();

        let int_material = id();
        let int_design = id();
        let int_test = id();
        let int_industrial = id();
        let int_compliance = id();
        let int_data = id();
        let int_simulation = id();
        let int_mes = id();
        let int_ot = id();
        let int_sql = id();
        let int_catalog = id();
        let int_policy = id();
        let int_lineage = id();
        let int_bi = id();
        let int_ai = id();

        let v_material = id();
        let v_design = id();
        let v_test = id();
        let v_industrial = id();
        let v_compliance = id();
        let v_data = id();
        let v_simulation = id();
        let v_mes = id();
        let v_ot = id();
        let v_sql = id();
        let v_catalog = id();
        let v_policy = id();
        let v_lineage = id();
        let v_bi = id();
        let v_ai = id();

        let comp_bom = id();
        let comp_solver = id();
        let comp_sim_api = id();
        let comp_fab_orders = id();
        let comp_catalog = id();
        let comp_dlt = id();
        let comp_dbt = id();
        let comp_orchestration = id();
        let comp_trino = id();
        let comp_polaris = id();
        let comp_opa = id();
        let comp_openmetadata = id();
        let comp_superset = id();
        let comp_jupyter = id();

        let bu_rd = id();
        let bu_rd_innovation = id();
        let bu_rd_material = id();
        let bu_rd_design = id();
        let bu_rd_simulation = id();
        let bu_rd_validation = id();
        let bu_rd_sustain = id();
        let bu_rd_industrialization = id();
        let bu_quality = id();

        // Équipes : deux équipes alignées sur les value streams, trois
        // plateformes qui outillent la chaîne, une équipe enabling.
        for (team_id, name, topology, mission) in [
            (
                team_design,
                "Équipe Conception Pneu",
                TeamTopology::StreamAligned,
                "Concevoir l'architecture, le profil et la performance du pneu.",
            ),
            (
                team_material,
                "Équipe Matériaux & Mélanges",
                TeamTopology::Platform,
                "Connaître, formuler et qualifier les matériaux qui composent le pneu.",
            ),
            (
                team_test,
                "Équipe Essais & Validation",
                TeamTopology::Platform,
                "Mesurer et prouver la performance des matériaux et des pneus.",
            ),
            (
                team_industrial,
                "Équipe Industrialisation",
                TeamTopology::StreamAligned,
                "Rendre un pneu conçu fabricable, stable et rentable en série.",
            ),
            (
                team_data,
                "Équipe Données & Simulation",
                TeamTopology::Platform,
                "Construire et opérer la plateforme data R&D : ingestion, transformation, catalogage, accès et calcul partagé.",
            ),
            (
                team_quality,
                "Équipe Qualité & Homologation",
                TeamTopology::Enabling,
                "Garantir la conformité produit et outiller les preuves réglementaires.",
            ),
            (
                team_research,
                "Équipe Recherche & Technologies",
                TeamTopology::StreamAligned,
                "Explorer les technologies et les concepts qui prépareront les prochains pneus.",
            ),
            (
                team_sustain,
                "Équipe Ingénierie Vie Série",
                TeamTopology::StreamAligned,
                "Maintenir la performance des pneus en série et instruire leurs évolutions.",
            ),
            (
                team_bi,
                "Équipe BI & Analytics",
                TeamTopology::Platform,
                "Transformer les données R&D en analyses et tableaux de bord utiles à la décision.",
            ),
            (
                team_ai,
                "Équipe IA & Data Science",
                TeamTopology::Platform,
                "Industrialiser les modèles et les analyses avancées au service de la conception et de la performance.",
            ),
            (
                team_data_products,
                "Équipe Produits de Données",
                TeamTopology::StreamAligned,
                "Publier des produits de données techniques fiables et contractualisés pour la R&D et l'usine.",
            ),
        ] {
            data.teams.push(Team {
                id: team_id,
                name: name.into(),
                topology,
                mission: mission.into(),
                interaction_modes: vec![TeamInteractionMode::XAsAService],
                member_user_ids: vec![],
                revision: 1,
            });
        }

        // Membres de démonstration (Option B) : chaque utilisateur de l'exemple
        // porte une équipe, pour que « Mes responsabilités » soit lisible dès le
        // premier chargement.
        for (team_id, user_id) in [
            (team_design, "u1"),
            (team_industrial, "u2"),
            (team_data, "u3"),
        ] {
            if let Some(team) = data.teams.iter_mut().find(|team| team.id == team_id) {
                team.member_user_ids = vec![user_id.to_string()];
            }
        }

        // Value streams : développer un pneu, qualifier un matériau et
        // industrialiser une gamme. Le matériau entre dans le pneu, le pneu
        // entre en série : trois flux coopèrent sans se dupliquer. Deux flux
        // supplémentaires couvrent l'amont et l'aval de la R&D : mûrir une
        // technologie avant le développement, puis maintenir le pneu en série
        // après son lancement.
        data.value_streams.push(ValueStream {
            id: vs_develop,
            name: "Développer un nouveau pneu".into(),
            value_proposition:
                "Un pneu conçu, testé et industrialisé qui tient sa promesse de performance."
                    .into(),
            stage_ids: vec![
                stage_market,
                stage_formulate,
                stage_architect,
                stage_test,
                stage_industrialize,
                stage_launch,
            ],
            owner_team_id: Some(team_design),
            revision: 1,
        });
        data.value_streams.push(ValueStream {
            id: vs_qualify,
            name: "Qualifier un matériau".into(),
            value_proposition: "Un matériau référencé, traçable et apte à entrer dans une formule."
                .into(),
            stage_ids: vec![stage_need, stage_select, stage_characterize, stage_supplier],
            owner_team_id: Some(team_material),
            revision: 1,
        });
        data.value_streams.push(ValueStream {
            id: vs_industrialize,
            name: "Industrialiser une gamme".into(),
            value_proposition: "Une gamme fabriquable, stable et conforme en série.".into(),
            stage_ids: vec![stage_process, stage_pilot, stage_ramp, stage_series],
            owner_team_id: Some(team_industrial),
            revision: 1,
        });
        data.value_streams.push(ValueStream {
            id: vs_research,
            name: "Explorer et mûrir une technologie".into(),
            value_proposition:
                "Une technologie prouvée, prête à entrer dans un développement pneu.".into(),
            stage_ids: vec![
                stage_scan,
                stage_explore,
                stage_prototype,
                stage_prove,
                stage_mature,
            ],
            owner_team_id: Some(team_research),
            revision: 1,
        });
        data.value_streams.push(ValueStream {
            id: vs_sustain,
            name: "Maintenir la performance en série".into(),
            value_proposition:
                "Un pneu en série qui reste conforme, compétitif et amélioré en continu.".into(),
            stage_ids: vec![stage_monitor, stage_diagnose, stage_change, stage_deploy],
            owner_team_id: Some(team_sustain),
            revision: 1,
        });

        // Étapes : chaque étape produit une valeur concrète et peut être
        // servie par plusieurs produits et capacités.
        for (stage_id, vs, name, order, value_item, product_ids, capability_ids) in [
            (
                stage_market,
                vs_develop,
                "Cadrer le besoin marché",
                1,
                "Un cahier des charges pneu",
                vec![prod_design],
                vec![cap_design, cap_watch],
            ),
            (
                stage_formulate,
                vs_develop,
                "Formuler le mélange",
                2,
                "Une formule de gomme candidate",
                vec![prod_material, prod_research],
                vec![
                    cap_formulation,
                    cap_material,
                    cap_characterization,
                    cap_eco_material,
                ],
            ),
            (
                stage_architect,
                vs_develop,
                "Concevoir l'architecture",
                3,
                "Un profil et une architecture validés",
                vec![prod_design, prod_research],
                vec![cap_architecture, cap_simulation, cap_optimization],
            ),
            (
                stage_test,
                vs_develop,
                "Tester matériaux et pneus",
                4,
                "Des preuves de performance",
                vec![prod_test, prod_material, prod_design],
                vec![
                    cap_test_material,
                    cap_test_tire,
                    cap_track_test,
                    cap_correlation,
                ],
            ),
            (
                stage_industrialize,
                vs_develop,
                "Industrialiser la gamme",
                5,
                "Un procédé de série qualifié",
                vec![prod_industrial],
                vec![cap_industrial, cap_tooling, cap_transfer],
            ),
            (
                stage_launch,
                vs_develop,
                "Homologuer et lancer",
                6,
                "Un pneu homologué et lancé",
                vec![prod_quality, prod_industrial, prod_sustain],
                vec![cap_quality, cap_regulation, cap_traceability],
            ),
            (
                stage_need,
                vs_qualify,
                "Exprimer le besoin matériau",
                1,
                "Un cahier des charges matière",
                vec![prod_material],
                vec![cap_material, cap_characterization],
            ),
            (
                stage_select,
                vs_qualify,
                "Sélectionner et formuler",
                2,
                "Une formule candidate",
                vec![prod_material],
                vec![
                    cap_formulation,
                    cap_characterization,
                    cap_eco_material,
                    cap_supplier,
                ],
            ),
            (
                stage_characterize,
                vs_qualify,
                "Caractériser en laboratoire",
                3,
                "Des résultats d'essais matériaux",
                vec![prod_test],
                vec![cap_test_material, cap_characterization, cap_lims],
            ),
            (
                stage_supplier,
                vs_qualify,
                "Qualifier le fournisseur",
                4,
                "Un matériau référencé et qualifié",
                vec![prod_quality, prod_material],
                vec![cap_supplier, cap_quality, cap_traceability],
            ),
            (
                stage_process,
                vs_industrialize,
                "Concevoir le process",
                1,
                "Une gamme de fabrication",
                vec![prod_industrial],
                vec![cap_industrial, cap_tooling],
            ),
            (
                stage_pilot,
                vs_industrialize,
                "Valider la ligne pilote",
                2,
                "Une ligne pilote qualifiée",
                vec![prod_industrial, prod_test],
                vec![cap_industrial, cap_test_tire, cap_transfer, cap_correlation],
            ),
            (
                stage_ramp,
                vs_industrialize,
                "Monter en cadence",
                3,
                "Une production série stable",
                vec![prod_industrial],
                vec![cap_industrial, cap_transfer],
            ),
            (
                stage_series,
                vs_industrialize,
                "Homologuer la série",
                4,
                "Un certificat de conformité",
                vec![prod_quality, prod_sustain],
                vec![cap_quality, cap_regulation, cap_traceability],
            ),
            (
                stage_scan,
                vs_research,
                "Veiller et cadrer l'opportunité",
                1,
                "Un horizon technologique priorisé",
                vec![prod_research, prod_material, prod_data],
                vec![cap_material, cap_simulation, cap_watch, cap_exploratory],
            ),
            (
                stage_explore,
                vs_research,
                "Explorer les concepts",
                2,
                "Des concepts techniques comparés",
                vec![prod_research, prod_material],
                vec![
                    cap_formulation,
                    cap_architecture,
                    cap_exploratory,
                    cap_eco_material,
                ],
            ),
            (
                stage_prototype,
                vs_research,
                "Prototyper et simuler",
                3,
                "Un prototype virtuel ou physique",
                vec![prod_research, prod_design, prod_test],
                vec![cap_simulation, cap_test_material, cap_optimization, cap_hpc],
            ),
            (
                stage_prove,
                vs_research,
                "Prouver la faisabilité",
                4,
                "Une preuve de faisabilité en laboratoire",
                vec![prod_research, prod_test, prod_material],
                vec![
                    cap_test_material,
                    cap_test_tire,
                    cap_track_test,
                    cap_correlation,
                ],
            ),
            (
                stage_mature,
                vs_research,
                "Décider la maturation",
                5,
                "Une technologie qualifiée pour le développement",
                vec![prod_research, prod_quality],
                vec![cap_design, cap_quality, cap_ip, cap_partnerships],
            ),
            (
                stage_monitor,
                vs_sustain,
                "Observer la performance en service",
                1,
                "Un tableau de bord des retours terrain",
                vec![prod_sustain, prod_test, prod_data],
                vec![
                    cap_test_tire,
                    cap_simulation,
                    cap_sustain_performance,
                    cap_correlation,
                ],
            ),
            (
                stage_diagnose,
                vs_sustain,
                "Analyser les écarts et les coûts",
                2,
                "Un diagnostic de dérive ou d'opportunité",
                vec![prod_sustain, prod_design, prod_material],
                vec![
                    cap_design,
                    cap_material,
                    cap_industrial,
                    cap_sustain_performance,
                    cap_change_management,
                ],
            ),
            (
                stage_change,
                vs_sustain,
                "Instruire et qualifier le changement",
                3,
                "Un dossier de modification qualifié",
                vec![prod_sustain, prod_design, prod_test, prod_quality],
                vec![
                    cap_architecture,
                    cap_test_tire,
                    cap_quality,
                    cap_change_management,
                    cap_regulation,
                ],
            ),
            (
                stage_deploy,
                vs_sustain,
                "Déployer et mettre à jour le référentiel",
                4,
                "Une gamme mise à jour et traçable",
                vec![prod_sustain, prod_industrial, prod_quality],
                vec![cap_industrial, cap_quality, cap_traceability, cap_plm],
            ),
        ] {
            data.stages.push(ValueStreamStage {
                id: stage_id,
                value_stream_id: vs,
                name: name.into(),
                order,
                value_item: value_item.into(),
                capability_ids,
                product_ids,
                process_ids: vec![],
                revision: 1,
            });
        }

        // Capacités : une carte R&D à trois niveaux. Le niveau 1 porte le
        // domaine, le niveau 2 les familles de capacités, le niveau 3 les
        // aptitudes opérationnelles réalisées par les produits. La hiérarchie
        // suit la chaîne de valeur R&D, de l'exploration amont au maintien en
        // performance, sans suivre l'organigramme : une capacité reste stable
        // quand les équipes changent.
        for (cap_id, name, parent_id, level, criticality, maturity) in [
            (
                cap_rd,
                "Recherche & Développement",
                None,
                1,
                Criticality::Critical,
                None,
            ),
            (
                cap_innovation_family,
                "Innovation & recherche avancée",
                Some(cap_rd),
                2,
                Criticality::High,
                None,
            ),
            (
                cap_materials_family,
                "Ingénierie matériaux",
                Some(cap_rd),
                2,
                Criticality::Critical,
                None,
            ),
            (
                cap_product_family,
                "Ingénierie produit",
                Some(cap_rd),
                2,
                Criticality::Critical,
                None,
            ),
            (
                cap_validation_family,
                "Essais & validation",
                Some(cap_rd),
                2,
                Criticality::Critical,
                None,
            ),
            (
                cap_industrialization_family,
                "Industrialisation & transfert",
                Some(cap_rd),
                2,
                Criticality::Critical,
                None,
            ),
            (
                cap_compliance_family,
                "Conformité & homologation",
                Some(cap_rd),
                2,
                Criticality::Critical,
                None,
            ),
            (
                cap_data_family,
                "Données, simulation & outils",
                Some(cap_rd),
                2,
                Criticality::High,
                None,
            ),
            (
                cap_data_platform_family,
                "Plateforme de données & analytique",
                Some(cap_rd),
                2,
                Criticality::High,
                None,
            ),
            (
                cap_sustain_family,
                "Ingénierie vie série",
                Some(cap_rd),
                2,
                Criticality::High,
                None,
            ),
            (
                cap_watch,
                "Veille scientifique & technologique",
                Some(cap_innovation_family),
                3,
                Criticality::Medium,
                Some(2),
            ),
            (
                cap_exploratory,
                "Recherche exploratoire matériaux",
                Some(cap_innovation_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_ip,
                "Propriété intellectuelle & brevets",
                Some(cap_innovation_family),
                3,
                Criticality::High,
                Some(2),
            ),
            (
                cap_partnerships,
                "Partenariats de recherche",
                Some(cap_innovation_family),
                3,
                Criticality::Medium,
                Some(2),
            ),
            (
                cap_material,
                "Connaissance matériaux",
                Some(cap_materials_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_formulation,
                "Formulation des mélanges",
                Some(cap_materials_family),
                3,
                Criticality::Critical,
                Some(4),
            ),
            (
                cap_characterization,
                "Caractérisation physico-chimique",
                Some(cap_materials_family),
                3,
                Criticality::High,
                Some(4),
            ),
            (
                cap_supplier,
                "Qualification fournisseurs",
                Some(cap_materials_family),
                3,
                Criticality::High,
                Some(2),
            ),
            (
                cap_eco_material,
                "Éco-conception des matériaux",
                Some(cap_materials_family),
                3,
                Criticality::High,
                Some(2),
            ),
            (
                cap_design,
                "Ingénierie produit",
                Some(cap_product_family),
                3,
                Criticality::High,
                Some(4),
            ),
            (
                cap_architecture,
                "Architecture pneu",
                Some(cap_product_family),
                3,
                Criticality::Critical,
                Some(4),
            ),
            (
                cap_simulation,
                "Simulation & modélisation",
                Some(cap_product_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_optimization,
                "Optimisation performance & sécurité",
                Some(cap_product_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_test_material,
                "Essais matériaux",
                Some(cap_validation_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_test_tire,
                "Essais pneus",
                Some(cap_validation_family),
                3,
                Criticality::Critical,
                Some(4),
            ),
            (
                cap_track_test,
                "Essais piste & endurance",
                Some(cap_validation_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_correlation,
                "Corrélation essais / simulation",
                Some(cap_validation_family),
                3,
                Criticality::High,
                Some(2),
            ),
            (
                cap_industrial,
                "Industrialisation process",
                Some(cap_industrialization_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_tooling,
                "Conception outillage & moules",
                Some(cap_industrialization_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_transfer,
                "Transfert usine & montée en cadence",
                Some(cap_industrialization_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_quality,
                "Homologation & conformité",
                Some(cap_compliance_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_regulation,
                "Veille réglementaire & normalisation",
                Some(cap_compliance_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_traceability,
                "Traçabilité technique & documentation",
                Some(cap_compliance_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_plm,
                "Gestion du cycle de vie produit (PLM)",
                Some(cap_data_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_technical_data,
                "Référentiels de données techniques",
                Some(cap_data_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_hpc,
                "Calcul haute performance (HPC)",
                Some(cap_data_family),
                3,
                Criticality::High,
                Some(4),
            ),
            (
                cap_lims,
                "Gestion de laboratoire (LIMS)",
                Some(cap_data_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_ingestion,
                "Ingestion de données",
                Some(cap_data_platform_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_transformation,
                "Transformation & modélisation",
                Some(cap_data_platform_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_catalog,
                "Catalogage & gouvernance",
                Some(cap_data_platform_family),
                3,
                Criticality::High,
                Some(2),
            ),
            (
                cap_data_access,
                "Accès & sécurité des données",
                Some(cap_data_platform_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_analytics,
                "Analytique & visualisation",
                Some(cap_data_platform_family),
                3,
                Criticality::High,
                Some(3),
            ),
            (
                cap_data_science,
                "Science des données & IA",
                Some(cap_data_platform_family),
                3,
                Criticality::High,
                Some(2),
            ),
            (
                cap_mlops,
                "Industrialisation des modèles",
                Some(cap_data_platform_family),
                3,
                Criticality::High,
                Some(2),
            ),
            (
                cap_sustain_performance,
                "Maintien en performance en série",
                Some(cap_sustain_family),
                3,
                Criticality::Critical,
                Some(3),
            ),
            (
                cap_change_management,
                "Gestion des évolutions produit",
                Some(cap_sustain_family),
                3,
                Criticality::High,
                Some(3),
            ),
        ] {
            data.capabilities.push(Capability {
                id: cap_id,
                name: name.into(),
                parent_id,
                level,
                maturity,
                criticality,
                revision: 1,
            });
        }

        // Applications : les systèmes métier, la chaîne data on-prem
        // (ingestion, transformation, orchestration, catalogue, politiques,
        // lineage), les outils BI/IA et les produits de données. Une GED
        // d'essais héritée reste en service avant son retrait.
        for (app_id, name, kind, lifecycle, criticality, team, component_ids) in [
            (
                app_plm,
                "PLM Pneu",
                ApplicationKind::Internal,
                LifecycleState::Run,
                Criticality::Critical,
                team_design,
                vec![comp_bom],
            ),
            (
                app_cao,
                "CAO & Simulation Pneu",
                ApplicationKind::Cots,
                LifecycleState::Run,
                Criticality::Critical,
                team_design,
                vec![comp_solver, comp_sim_api],
            ),
            (
                app_formulation,
                "Formulation Studio",
                ApplicationKind::Internal,
                LifecycleState::Run,
                Criticality::High,
                team_material,
                vec![],
            ),
            (
                app_lims,
                "LIMS Matériaux",
                ApplicationKind::Cots,
                LifecycleState::Run,
                Criticality::High,
                team_test,
                vec![],
            ),
            (
                app_bench,
                "Bancs d'essais connectés",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::High,
                team_test,
                vec![],
            ),
            (
                app_mes,
                "MES Usine",
                ApplicationKind::Internal,
                LifecycleState::Run,
                Criticality::Critical,
                team_industrial,
                vec![comp_fab_orders],
            ),
            (
                app_qms,
                "QMS Conformité",
                ApplicationKind::Saas,
                LifecycleState::Run,
                Criticality::High,
                team_quality,
                vec![],
            ),
            (
                app_ingestion,
                "Ingestion DLT",
                ApplicationKind::Internal,
                LifecycleState::Run,
                Criticality::High,
                team_data,
                vec![comp_dlt],
            ),
            (
                app_dbt,
                "Transformation DBT",
                ApplicationKind::Internal,
                LifecycleState::Run,
                Criticality::High,
                team_data,
                vec![comp_dbt],
            ),
            (
                app_orchestrator,
                "Orchestrateur Data R&D",
                ApplicationKind::Internal,
                LifecycleState::Run,
                Criticality::Critical,
                team_data,
                vec![comp_orchestration],
            ),
            (
                app_trino,
                "Moteur SQL Trino",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::Critical,
                team_data,
                vec![comp_trino],
            ),
            (
                app_polaris,
                "Catalogue Polaris",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::Critical,
                team_data,
                vec![comp_polaris],
            ),
            (
                app_opa,
                "Politiques OPA",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::High,
                team_data,
                vec![comp_opa],
            ),
            (
                app_openmetadata,
                "OpenMetadata",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::High,
                team_data,
                vec![comp_openmetadata],
            ),
            (
                app_superset,
                "BI Superset",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::High,
                team_bi,
                vec![comp_superset],
            ),
            (
                app_powerbi,
                "Power BI Report Server (on-prem)",
                ApplicationKind::Cots,
                LifecycleState::Run,
                Criticality::High,
                team_bi,
                vec![],
            ),
            (
                app_dataiku,
                "Dataiku DSS (on-prem)",
                ApplicationKind::Cots,
                LifecycleState::Run,
                Criticality::High,
                team_ai,
                vec![],
            ),
            (
                app_jupyter,
                "JupyterHub R&D (on-prem)",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::High,
                team_ai,
                vec![comp_jupyter],
            ),
            (
                app_data,
                "Data Products R&D",
                ApplicationKind::Internal,
                LifecycleState::Build,
                Criticality::High,
                team_data_products,
                vec![comp_catalog],
            ),
            (
                app_ged,
                "GED Essais (héritage)",
                ApplicationKind::Legacy,
                LifecycleState::Sunset,
                Criticality::Low,
                team_test,
                vec![],
            ),
        ] {
            data.applications.push(Application {
                id: app_id,
                name: name.into(),
                kind,
                lifecycle,
                criticality,
                operating_team_id: Some(team),
                component_ids,
                data_object_ids: vec![],
                node_ids: vec![],
                revision: 1,
            });
        }

        // Produits : le pneu est le produit stream-aligned ; les matériaux,
        // les essais, la conformité, la plateforme data, la BI et l'IA sont
        // des plateformes internes ; les données techniques sont un produit
        // de données distinct, qui consomme la plateforme et publie ses
        // contrats aux produits métier.
        data.products.push(Product {
            id: prod_design,
            name: "Conception Pneu".into(),
            kind: ProductKind::Customer,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_design),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_design),
            contributing_team_ids: vec![team_material, team_test, team_data],
            primary_value_stream_id: Some(vs_develop),
            primary_portfolio_id: None,
            value_proposition:
                "Concevoir un pneu qui concilie performance, sécurité, usure et coût industriel."
                    .into(),
            capability_ids: vec![
                cap_design,
                cap_architecture,
                cap_simulation,
                cap_optimization,
                cap_plm,
            ],
            application_ids: vec![app_plm, app_cao, app_data, app_superset, app_dataiku],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_material,
            name: "Ingénierie Matériaux".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_material),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_material),
            contributing_team_ids: vec![team_test, team_data],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            value_proposition:
                "Fournir des formules et des connaissances matière fiables à tous les projets pneu."
                    .into(),
            capability_ids: vec![
                cap_material,
                cap_formulation,
                cap_characterization,
                cap_supplier,
                cap_eco_material,
                cap_exploratory,
                cap_watch,
            ],
            application_ids: vec![
                app_formulation,
                app_lims,
                app_data,
                app_superset,
                app_dataiku,
            ],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_test,
            name: "Essais & Validation".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_validation),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_test),
            contributing_team_ids: vec![team_material, team_design, team_data],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            value_proposition:
                "Apporter la preuve expérimentale de la performance, de la sécurité et de la durabilité."
                    .into(),
            capability_ids: vec![
                cap_test_material,
                cap_test_tire,
                cap_track_test,
                cap_correlation,
                cap_lims,
                cap_characterization,
            ],
            application_ids: vec![app_bench, app_lims, app_data, app_ged, app_superset, app_jupyter],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_industrial,
            name: "Industrialisation Gamme".into(),
            kind: ProductKind::Internal,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_industrialization),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_industrial),
            contributing_team_ids: vec![team_design, team_test, team_quality],
            primary_value_stream_id: Some(vs_industrialize),
            primary_portfolio_id: None,
            value_proposition:
                "Transformer un pneu conçu en une gamme fabricable, stable et rentable en série."
                    .into(),
            capability_ids: vec![cap_industrial, cap_tooling, cap_transfer],
            application_ids: vec![app_mes, app_plm, app_data, app_superset, app_powerbi],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_platform,
            name: "Plateforme de Données R&D".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Build,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_simulation),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_data),
            contributing_team_ids: vec![team_bi, team_ai, team_data_products],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            value_proposition:
                "Fournir une chaîne data R&D self-service, fiable et gouvernée : ingérer, transformer, cataloguer, sécuriser et exposer les données."
                    .into(),
            capability_ids: vec![
                cap_ingestion,
                cap_transformation,
                cap_catalog,
                cap_data_access,
            ],
            application_ids: vec![
                app_ingestion,
                app_dbt,
                app_orchestrator,
                app_trino,
                app_polaris,
                app_opa,
                app_openmetadata,
            ],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_bi,
            name: "BI & Analytics R&D".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_simulation),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_bi),
            contributing_team_ids: vec![team_data, team_data_products],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            value_proposition:
                "Transformer les données R&D en tableaux de bord et analyses partagés pour piloter la performance, la qualité et les coûts."
                    .into(),
            capability_ids: vec![cap_analytics],
            application_ids: vec![app_superset, app_powerbi],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_ai,
            name: "IA & Data Science R&D".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Build,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_simulation),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_ai),
            contributing_team_ids: vec![
                team_data,
                team_data_products,
                team_design,
                team_material,
                team_test,
            ],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            value_proposition:
                "Industrialiser les modèles et les analyses avancées qui optimisent la conception, les essais et la performance en série."
                    .into(),
            capability_ids: vec![cap_data_science, cap_mlops],
            application_ids: vec![app_dataiku, app_jupyter],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_data,
            name: "Données Techniques & Simulation".into(),
            kind: ProductKind::Data,
            lifecycle: LifecycleState::Build,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_simulation),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_data_products),
            contributing_team_ids: vec![
                team_material,
                team_design,
                team_test,
                team_industrial,
                team_data,
                team_bi,
                team_ai,
            ],
            primary_value_stream_id: Some(vs_develop),
            primary_portfolio_id: None,
            value_proposition:
                "Une donnée technique unique, traçable et exploitable par la conception, les essais et l'usine."
                    .into(),
            capability_ids: vec![
                cap_simulation,
                cap_technical_data,
                cap_hpc,
                cap_plm,
                cap_correlation,
            ],
            application_ids: vec![app_data, app_cao],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_quality,
            name: "Conformité Produit".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_quality),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_quality),
            contributing_team_ids: vec![team_industrial, team_test],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            value_proposition:
                "Prouver la conformité réglementaire et produit du matériau jusqu'à la série."
                    .into(),
            capability_ids: vec![cap_quality, cap_supplier, cap_regulation, cap_traceability],
            application_ids: vec![app_qms, app_plm, app_superset],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_research,
            name: "Recherche & Technologies".into(),
            kind: ProductKind::Internal,
            lifecycle: LifecycleState::Discovery,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_innovation),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_research),
            contributing_team_ids: vec![team_material, team_test, team_data],
            primary_value_stream_id: Some(vs_research),
            primary_portfolio_id: None,
            value_proposition:
                "Mûrir les technologies de matériaux, de structure et de simulation qui alimenteront les futurs pneus."
                    .into(),
            capability_ids: vec![
                cap_material,
                cap_formulation,
                cap_simulation,
                cap_watch,
                cap_exploratory,
                cap_ip,
                cap_partnerships,
                cap_characterization,
                cap_eco_material,
                cap_optimization,
            ],
            application_ids: vec![app_formulation, app_cao, app_data, app_dataiku, app_jupyter],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_sustain,
            name: "Ingénierie Vie Série".into(),
            kind: ProductKind::Internal,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: Some(bu_rd_sustain),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_sustain),
            contributing_team_ids: vec![team_design, team_test, team_industrial, team_quality],
            primary_value_stream_id: Some(vs_sustain),
            primary_portfolio_id: None,
            value_proposition:
                "Garder un pneu en série conforme et compétitif, et déployer ses évolutions sans rupture."
                    .into(),
            capability_ids: vec![
                cap_design,
                cap_quality,
                cap_industrial,
                cap_traceability,
                cap_correlation,
                cap_regulation,
                cap_sustain_performance,
                cap_change_management,
            ],
            application_ids: vec![app_plm, app_qms, app_data, app_superset, app_powerbi],
            revision: 1,
        });

        // Interfaces : les échanges métier entre produits, les contrats de
        // la plateforme data (SQL, catalogue, politiques, lineage), les
        // interfaces BI/IA, les API applicatives et le réseau industriel.
        let add_interface =
            |data: &mut MapDataset, interface: MapInterface, version: MapInterfaceVersion| {
                data.interfaces.push(interface);
                data.versions.push(version);
            };
        add_interface(
            &mut data,
            MapInterface {
                id: int_material,
                name: "Formulation API".into(),
                level: InterfaceLevel::Business,
                category: InterfaceCategory::Business,
                kind: InterfaceKind::Api,
                provider_object_id: prod_material,
                provider_product_id: Some(prod_material),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::Critical,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_material,
                interface_id: int_material,
                semantic_version: "2.1.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2025-09-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_design,
                name: "Conception Pneu API".into(),
                level: InterfaceLevel::Business,
                category: InterfaceCategory::Business,
                kind: InterfaceKind::Api,
                provider_object_id: prod_design,
                provider_product_id: Some(prod_design),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::Critical,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_design,
                interface_id: int_design,
                semantic_version: "3.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-01-15".into()),
                available_until: None,
                breaking_change: true,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_test,
                name: "Essais API".into(),
                level: InterfaceLevel::Business,
                category: InterfaceCategory::Business,
                kind: InterfaceKind::Api,
                provider_object_id: prod_test,
                provider_product_id: Some(prod_test),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_test,
                interface_id: int_test,
                semantic_version: "1.4.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2025-03-15".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_industrial,
                name: "Industrialisation API".into(),
                level: InterfaceLevel::Business,
                category: InterfaceCategory::Business,
                kind: InterfaceKind::Api,
                provider_object_id: prod_industrial,
                provider_product_id: Some(prod_industrial),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::Critical,
                data_classification: Some(DataClassification::Internal),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_industrial,
                interface_id: int_industrial,
                semantic_version: "1.2.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2025-11-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_compliance,
                name: "Conformité API".into(),
                level: InterfaceLevel::Business,
                category: InterfaceCategory::Business,
                kind: InterfaceKind::Api,
                provider_object_id: prod_quality,
                provider_product_id: Some(prod_quality),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::Critical,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_compliance,
                interface_id: int_compliance,
                semantic_version: "1.1.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2025-06-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_sql,
                name: "SQL Analytics API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Database,
                provider_object_id: prod_platform,
                provider_product_id: Some(prod_platform),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::Critical,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_sql,
                interface_id: int_sql,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-02-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::Other),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_catalog,
                name: "Catalog & Metadata API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: prod_platform,
                provider_product_id: Some(prod_platform),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Internal),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_catalog,
                interface_id: int_catalog,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-02-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_policy,
                name: "Policy Decision API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: prod_platform,
                provider_product_id: Some(prod_platform),
                exposure: InterfaceExposure::Internal,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_policy,
                interface_id: int_policy,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-02-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_lineage,
                name: "Lineage & Governance API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: prod_platform,
                provider_product_id: Some(prod_platform),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Internal),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_lineage,
                interface_id: int_lineage,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-02-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_data,
                name: "Données Techniques API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: app_data,
                provider_product_id: Some(prod_data),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_data,
                interface_id: int_data,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-02-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_bi,
                name: "Rapports & Tableaux de Bord".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Ui,
                provider_object_id: prod_bi,
                provider_product_id: Some(prod_bi),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Internal),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_bi,
                interface_id: int_bi,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-02-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::Other),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_ai,
                name: "Modèles & Prédictions API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: prod_ai,
                provider_product_id: Some(prod_ai),
                exposure: InterfaceExposure::Product,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_ai,
                interface_id: int_ai,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-02-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_simulation,
                name: "Simulation API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: app_cao,
                provider_product_id: Some(prod_design),
                exposure: InterfaceExposure::Internal,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_simulation,
                interface_id: int_simulation,
                semantic_version: "2.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2026-01-15".into()),
                available_until: None,
                breaking_change: true,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_mes,
                name: "MES API".into(),
                level: InterfaceLevel::Application,
                category: InterfaceCategory::Application,
                kind: InterfaceKind::Api,
                provider_object_id: app_mes,
                provider_product_id: Some(prod_industrial),
                exposure: InterfaceExposure::Internal,
                criticality: Criticality::Critical,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_mes,
                interface_id: int_mes,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2025-10-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::OpenApi),
                revision: 1,
            },
        );
        add_interface(
            &mut data,
            MapInterface {
                id: int_ot,
                name: "Réseau OT Usines".into(),
                level: InterfaceLevel::Infrastructure,
                category: InterfaceCategory::Technical,
                kind: InterfaceKind::Network,
                provider_object_id: node_ot,
                provider_product_id: None,
                exposure: InterfaceExposure::Internal,
                criticality: Criticality::High,
                data_classification: Some(DataClassification::Confidential),
                revision: 1,
            },
            MapInterfaceVersion {
                id: v_ot,
                interface_id: int_ot,
                semantic_version: "1.0.0".into(),
                publication_status: PublicationState::Published,
                available_from: Some("2025-01-01".into()),
                available_until: None,
                breaking_change: false,
                contract_type: Some(ContractType::Other),
                revision: 1,
            },
        );

        // Consommations : elles dessinent les routes de la carte. La
        // plateforme ingère les sources ; les produits de données, la BI et
        // l'IA consomment ses contrats ; la conception consomme la matière,
        // les essais, les rapports et les modèles ; l'usine consomme la
        // conception, la simulation et les données ; la qualité contrôle la
        // série.
        for (version_id, consumer, criticality, since) in [
            (v_material, app_cao, Criticality::Critical, "2026-03-01"),
            (v_test, app_cao, Criticality::High, "2026-03-01"),
            (v_test, prod_design, Criticality::High, "2026-03-01"),
            (v_design, app_mes, Criticality::Critical, "2026-03-01"),
            (v_simulation, app_mes, Criticality::High, "2026-03-01"),
            (v_data, app_mes, Criticality::High, "2026-03-01"),
            (v_data, app_plm, Criticality::High, "2026-03-01"),
            (v_industrial, app_qms, Criticality::High, "2026-03-01"),
            (v_compliance, app_mes, Criticality::High, "2026-03-01"),
            (v_ot, node_plm, Criticality::High, "2025-01-01"),
            (v_design, app_ingestion, Criticality::High, "2026-01-15"),
            (v_material, app_ingestion, Criticality::High, "2026-01-15"),
            (v_test, app_ingestion, Criticality::High, "2026-01-15"),
            (v_data, app_ingestion, Criticality::High, "2026-02-01"),
            (v_mes, app_ingestion, Criticality::High, "2026-01-15"),
            (v_sql, app_data, Criticality::Critical, "2026-02-01"),
            (v_catalog, app_data, Criticality::High, "2026-02-01"),
            (v_lineage, app_data, Criticality::High, "2026-02-01"),
            (v_policy, app_data, Criticality::High, "2026-02-01"),
            (v_sql, app_superset, Criticality::Critical, "2026-02-01"),
            (v_sql, app_powerbi, Criticality::High, "2026-02-01"),
            (v_sql, app_dataiku, Criticality::High, "2026-02-01"),
            (v_sql, app_jupyter, Criticality::High, "2026-02-01"),
            (v_policy, app_trino, Criticality::Critical, "2026-02-01"),
            (v_policy, app_superset, Criticality::High, "2026-02-01"),
            (v_policy, app_powerbi, Criticality::High, "2026-02-01"),
            (v_policy, app_dataiku, Criticality::High, "2026-02-01"),
            (v_policy, app_jupyter, Criticality::High, "2026-02-01"),
            (v_catalog, app_trino, Criticality::High, "2026-02-01"),
            (v_catalog, app_openmetadata, Criticality::High, "2026-02-01"),
            (v_lineage, app_superset, Criticality::Medium, "2026-02-01"),
            (v_lineage, app_dataiku, Criticality::Medium, "2026-02-01"),
            (v_bi, prod_design, Criticality::High, "2026-02-01"),
            (v_bi, prod_material, Criticality::High, "2026-02-01"),
            (v_bi, prod_test, Criticality::High, "2026-02-01"),
            (v_bi, prod_industrial, Criticality::High, "2026-02-01"),
            (v_bi, prod_sustain, Criticality::High, "2026-02-01"),
            (v_ai, prod_design, Criticality::High, "2026-02-01"),
            (v_ai, prod_material, Criticality::High, "2026-02-01"),
            (v_ai, prod_test, Criticality::High, "2026-02-01"),
            (v_ai, prod_research, Criticality::High, "2026-02-01"),
            (v_ai, prod_sustain, Criticality::High, "2026-02-01"),
        ] {
            data.consumptions.push(InterfaceConsumption {
                id: id(),
                interface_version_id: version_id,
                consumer_object_id: consumer,
                criticality,
                since: Some(since.into()),
                until: None,
                revision: 1,
            });
        }

        // Infrastructure : calcul haute performance, PLM, laboratoire,
        // lakehouse, réseau industriel et les trois socles on-prem de la
        // plateforme data, de la BI et de la data science.
        for (node_id, name, kind, environment, provider_team) in [
            (
                node_hpc,
                "Cluster HPC Simulation",
                TechnologyNodeKind::Cluster,
                Environment::Prod,
                team_data,
            ),
            (
                node_plm,
                "Datacenter PLM R&D",
                TechnologyNodeKind::Server,
                Environment::Prod,
                team_design,
            ),
            (
                node_lab,
                "SaaS Laboratoire & Qualité",
                TechnologyNodeKind::Platform,
                Environment::Prod,
                team_test,
            ),
            (
                node_lake,
                "Lakehouse R&D",
                TechnologyNodeKind::Cluster,
                Environment::Prod,
                team_data,
            ),
            (
                node_ot,
                "Réseau OT Usines",
                TechnologyNodeKind::Network,
                Environment::Prod,
                team_industrial,
            ),
            (
                node_data_platform,
                "Cluster Data Platform On-Prem",
                TechnologyNodeKind::Cluster,
                Environment::Prod,
                team_data,
            ),
            (
                node_bi,
                "Serveur BI On-Prem",
                TechnologyNodeKind::Server,
                Environment::Prod,
                team_bi,
            ),
            (
                node_ds,
                "Cluster Data Science On-Prem",
                TechnologyNodeKind::Cluster,
                Environment::Prod,
                team_ai,
            ),
        ] {
            data.nodes.push(TechnologyNode {
                id: node_id,
                name: name.into(),
                kind,
                environment: Some(environment),
                provider_team_id: Some(provider_team),
                parent_node_id: None,
                site_id: None,
                application_ids: vec![],
                lifecycle: LifecycleState::Run,
                revision: 1,
            });
        }
        for (app_id, node_id) in [
            (app_plm, node_plm),
            (app_cao, node_hpc),
            (app_formulation, node_plm),
            (app_lims, node_lab),
            (app_bench, node_lab),
            (app_mes, node_ot),
            (app_qms, node_lab),
            (app_data, node_data_platform),
            (app_ged, node_plm),
            (app_ingestion, node_data_platform),
            (app_dbt, node_data_platform),
            (app_orchestrator, node_data_platform),
            (app_trino, node_data_platform),
            (app_polaris, node_data_platform),
            (app_opa, node_data_platform),
            (app_openmetadata, node_data_platform),
            (app_superset, node_bi),
            (app_powerbi, node_bi),
            (app_dataiku, node_ds),
            (app_jupyter, node_ds),
        ] {
            if let Some(application) = data.applications.iter_mut().find(|a| a.id == app_id) {
                application.node_ids.push(node_id);
            }
            if let Some(node) = data.nodes.iter_mut().find(|n| n.id == node_id) {
                node.application_ids.push(app_id);
            }
        }

        // Composants : le détail utile au zoom applicatif.
        data.components.push(ApplicationComponent {
            id: comp_bom,
            application_id: app_plm,
            name: "Objets techniques pneu".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_solver,
            application_id: app_cao,
            name: "Solveur structure pneu".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_sim_api,
            application_id: app_cao,
            name: "API Simulation".into(),
            kind: ComponentKind::Adapter,
            interface_ids: vec![int_simulation],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_fab_orders,
            application_id: app_mes,
            name: "Ordres de fabrication".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![int_mes],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_catalog,
            application_id: app_data,
            name: "API Données Techniques".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![int_data],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_dlt,
            application_id: app_ingestion,
            name: "Connecteurs DLT".into(),
            kind: ComponentKind::Adapter,
            interface_ids: vec![],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_dbt,
            application_id: app_dbt,
            name: "Modèles DBT".into(),
            kind: ComponentKind::Batch,
            interface_ids: vec![],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_orchestration,
            application_id: app_orchestrator,
            name: "DAGs & planification".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_trino,
            application_id: app_trino,
            name: "Moteur de requête SQL".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![int_sql],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_polaris,
            application_id: app_polaris,
            name: "Catalogue Iceberg".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![int_catalog],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_opa,
            application_id: app_opa,
            name: "Policy decision point".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![int_policy],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_openmetadata,
            application_id: app_openmetadata,
            name: "Lineage & gouvernance".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![int_lineage],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_superset,
            application_id: app_superset,
            name: "Dashboards & explorations".into(),
            kind: ComponentKind::Ui,
            interface_ids: vec![int_bi],
            data_object_ids: vec![],
            revision: 1,
        });
        data.components.push(ApplicationComponent {
            id: comp_jupyter,
            application_id: app_jupyter,
            name: "Notebooks".into(),
            kind: ComponentKind::Ui,
            interface_ids: vec![],
            data_object_ids: vec![],
            revision: 1,
        });

        // Business units : l'axe organisationnel du portefeuille. La RDI
        // (recherche, développement et industrialisation) est découpée par
        // discipline, pas par ligne de produit : un produit appartient à une
        // seule unité, tandis que les segments (tourisme, poids lourd, génie
        // civil) traversent toutes les disciplines et se représentent comme
        // produits ou portefeuilles.
        for (unit_id, name, description, parent_id) in [
            (
                bu_rd,
                "RDI",
                "Recherche, développement et industrialisation : recherche avancée, matériaux, conception, simulation, essais, vie série et industrialisation.",
                None,
            ),
            (
                bu_rd_innovation,
                "RDI Innovation & Recherche Avancée",
                "Recherche de rupture, matériaux durables, pneu connecté et partenariats académiques.",
                Some(bu_rd),
            ),
            (
                bu_rd_material,
                "RDI Matériaux & Mélanges",
                "Matières, mélanges, renforts, fournisseurs et propriétés physiques.",
                Some(bu_rd),
            ),
            (
                bu_rd_design,
                "RDI Conception Pneu",
                "Architecture, sculpture, profil et performance du pneu.",
                Some(bu_rd),
            ),
            (
                bu_rd_simulation,
                "RDI Simulation & Données",
                "Calcul, prototypage virtuel, donnée technique et jumeau numérique du pneu.",
                Some(bu_rd),
            ),
            (
                bu_rd_validation,
                "RDI Essais & Validation",
                "Essais laboratoire, banc et piste, validation et preuves de performance.",
                Some(bu_rd),
            ),
            (
                bu_rd_sustain,
                "RDI Ingénierie Vie Série",
                "Maintien en performance, évolutions et conformité continue des pneus en série.",
                Some(bu_rd),
            ),
            (
                bu_rd_industrialization,
                "RDI Industrialisation",
                "Procédés, outillages, lignes pilotes et transfert des gammes vers les usines.",
                Some(bu_rd),
            ),
            (
                bu_quality,
                "Qualité & Conformité",
                "Homologation, exigences réglementaires et preuves produit.",
                None,
            ),
        ] {
            data.business_units.push(BusinessUnit {
                id: unit_id,
                name: name.into(),
                description: description.into(),
                parent_id,
                revision: 1,
            });
        }

        data.demo = true;
        data.revision = 1;
        data
    }
}

fn valid_semver(value: &str) -> bool {
    let mut parts = value.split('.');
    let (Some(major), Some(minor), Some(patch)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    [major, minor, patch]
        .iter()
        .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

fn version_after_existing(data: &MapDataset, interface_id: ObjectId, candidate: &str) -> bool {
    data.versions
        .iter()
        .filter(|version| version.interface_id == interface_id)
        .all(|version| compare_semver(candidate, &version.semantic_version).is_gt())
}

fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |value: &str| -> (u64, u64, u64) {
        let mut parts = value.split('.');
        (
            parts.next().and_then(|p| p.parse().ok()).unwrap_or(0),
            parts.next().and_then(|p| p.parse().ok()).unwrap_or(0),
            parts.next().and_then(|p| p.parse().ok()).unwrap_or(0),
        )
    };
    parse(a).cmp(&parse(b))
}
