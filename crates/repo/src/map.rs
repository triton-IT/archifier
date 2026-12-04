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
    pub business_domain_ids: Vec<ObjectId>,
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
pub struct NewDomain {
    pub name: String,
    pub description: String,
    pub parent_id: Option<ObjectId>,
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
}

#[derive(Debug, Clone, Default)]
pub struct UpdateSite {
    pub name: String,
    pub kind: SiteKind,
    pub description: String,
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
        dataset_anomalies(&self.inner.borrow().data.map)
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
                revision: 1,
            });
            inner.data.map.revision += 1;
            Ok(id)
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

    /// Crée un domaine métier, éventuellement enfant d'un domaine existant.
    pub fn map_create_business_domain(&self, input: NewDomain) -> RepoResult<ObjectId> {
        let name = require_name(&input.name)?;
        let id = self.new_id();
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if let Some(parent_id) = input.parent_id {
                if data.domain(parent_id).is_none() {
                    return Err(RepoError::new("DOM-404", "Domaine parent introuvable."));
                }
            }
            data.domains.push(BusinessDomain {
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

    /// Crée une business unit, éventuellement enfant d'une business unit existante.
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
            data.sites.push(Site {
                id,
                name,
                kind: input.kind,
                description: input.description,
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
            let site = data
                .sites
                .iter_mut()
                .find(|site| site.id == id)
                .ok_or_else(|| RepoError::new("SITE-404", "Géographie introuvable."))?;
            if site.name != name || site.kind != input.kind || site.description != input.description
            {
                site.name = name;
                site.kind = input.kind;
                site.description = input.description;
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

    /// Supprime une business unit.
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

    /// Classe un produit dans un domaine métier. Le domaine ne possède jamais
    /// le produit : il ne fait que le classer.
    pub fn map_add_product_to_domain(
        &self,
        product_id: ObjectId,
        domain_id: ObjectId,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            let data = &mut inner.data.map;
            if data.domain(domain_id).is_none() {
                return Err(RepoError::new("DOM-404", "Domaine métier introuvable."));
            }
            let product = data
                .products
                .iter_mut()
                .find(|product| product.id == product_id)
                .ok_or_else(|| RepoError::new("PRD-404", "Produit introuvable."))?;
            if !product.business_domain_ids.contains(&domain_id) {
                product.business_domain_ids.push(domain_id);
                product.revision += 1;
            }
            data.revision += 1;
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
                business_domain_ids: input.business_domain_ids,
                value_proposition: input.value_proposition,
                capability_ids: input.capability_ids,
                application_ids: input.application_ids,
                revision: 1,
            };
            validate_product(data, &product).map_err(issue_error)?;
            data.products.push(product);
            data.revision += 1;
            Ok(id)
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
            validate_application(data, &application).map_err(issue_error)?;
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
            try_rename!(data.domains);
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

    /// Charge un référentiel de démonstration lisible. Sans effet si la carte
    /// contient déjà des objets : aucune donnée utilisateur n'est écrasée.
    pub fn load_demo_map(&self) -> RepoResult<bool> {
        if !self.map_is_empty() {
            return Ok(false);
        }
        let dataset = self.demo_dataset();
        self.mutate(|inner| {
            inner.data.map = dataset;
            inner.data.map.revision += 1;
            Ok(true)
        })?;
        Ok(true)
    }

    /// Référentiel d'exemple : un manufacturier de pneumatiques, de la matière
    /// au pneu industrialisé. Il couvre la formulation des mélanges, la
    /// conception et la simulation du pneu, les essais matériaux et pneus,
    /// l'industrialisation des gammes, la qualification fournisseurs,
    /// l'homologation et les données techniques qui traversent cette chaîne.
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

        let vs_develop = id();
        let vs_qualify = id();
        let vs_industrialize = id();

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

        let app_plm = id();
        let app_cao = id();
        let app_formulation = id();
        let app_lims = id();
        let app_bench = id();
        let app_mes = id();
        let app_qms = id();
        let app_data = id();
        let app_ged = id();

        let prod_design = id();
        let prod_material = id();
        let prod_test = id();
        let prod_industrial = id();
        let prod_data = id();
        let prod_quality = id();

        let node_hpc = id();
        let node_plm = id();
        let node_lab = id();
        let node_lake = id();
        let node_ot = id();

        let int_material = id();
        let int_design = id();
        let int_test = id();
        let int_industrial = id();
        let int_compliance = id();
        let int_data = id();
        let int_simulation = id();
        let int_mes = id();
        let int_ot = id();

        let v_material = id();
        let v_design = id();
        let v_test = id();
        let v_industrial = id();
        let v_compliance = id();
        let v_data = id();
        let v_simulation = id();
        let v_mes = id();
        let v_ot = id();

        let comp_bom = id();
        let comp_solver = id();
        let comp_sim_api = id();
        let comp_fab_orders = id();
        let comp_catalog = id();

        let domain_material = id();
        let domain_design = id();
        let domain_test = id();
        let domain_industrial = id();
        let domain_quality = id();

        let bu_rd = id();
        let bu_industrial = id();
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
                "Fournir les données techniques et les moyens de calcul partagés.",
            ),
            (
                team_quality,
                "Équipe Qualité & Homologation",
                TeamTopology::Enabling,
                "Garantir la conformité produit et outiller les preuves réglementaires.",
            ),
        ] {
            data.teams.push(Team {
                id: team_id,
                name: name.into(),
                topology,
                mission: mission.into(),
                interaction_modes: vec![TeamInteractionMode::XAsAService],
                revision: 1,
            });
        }

        // Value streams : développer un pneu, qualifier un matériau et
        // industrialiser une gamme. Le matériau entre dans le pneu, le pneu
        // entre en série : trois flux coopèrent sans se dupliquer.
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
                vec![cap_design],
            ),
            (
                stage_formulate,
                vs_develop,
                "Formuler le mélange",
                2,
                "Une formule de gomme candidate",
                vec![prod_material],
                vec![cap_formulation, cap_material],
            ),
            (
                stage_architect,
                vs_develop,
                "Concevoir l'architecture",
                3,
                "Un profil et une architecture validés",
                vec![prod_design],
                vec![cap_architecture, cap_simulation],
            ),
            (
                stage_test,
                vs_develop,
                "Tester matériaux et pneus",
                4,
                "Des preuves de performance",
                vec![prod_test, prod_material, prod_design],
                vec![cap_test_material, cap_test_tire],
            ),
            (
                stage_industrialize,
                vs_develop,
                "Industrialiser la gamme",
                5,
                "Un procédé de série qualifié",
                vec![prod_industrial],
                vec![cap_industrial],
            ),
            (
                stage_launch,
                vs_develop,
                "Homologuer et lancer",
                6,
                "Un pneu homologué et lancé",
                vec![prod_quality, prod_industrial],
                vec![cap_quality],
            ),
            (
                stage_need,
                vs_qualify,
                "Exprimer le besoin matériau",
                1,
                "Un cahier des charges matière",
                vec![prod_material],
                vec![cap_material],
            ),
            (
                stage_select,
                vs_qualify,
                "Sélectionner et formuler",
                2,
                "Une formule candidate",
                vec![prod_material],
                vec![cap_formulation],
            ),
            (
                stage_characterize,
                vs_qualify,
                "Caractériser en laboratoire",
                3,
                "Des résultats d'essais matériaux",
                vec![prod_test],
                vec![cap_test_material],
            ),
            (
                stage_supplier,
                vs_qualify,
                "Qualifier le fournisseur",
                4,
                "Un matériau référencé et qualifié",
                vec![prod_quality, prod_material],
                vec![cap_supplier, cap_quality],
            ),
            (
                stage_process,
                vs_industrialize,
                "Concevoir le process",
                1,
                "Une gamme de fabrication",
                vec![prod_industrial],
                vec![cap_industrial],
            ),
            (
                stage_pilot,
                vs_industrialize,
                "Valider la ligne pilote",
                2,
                "Une ligne pilote qualifiée",
                vec![prod_industrial, prod_test],
                vec![cap_industrial, cap_test_tire],
            ),
            (
                stage_ramp,
                vs_industrialize,
                "Monter en cadence",
                3,
                "Une production série stable",
                vec![prod_industrial],
                vec![cap_industrial],
            ),
            (
                stage_series,
                vs_industrialize,
                "Homologuer la série",
                4,
                "Un certificat de conformité",
                vec![prod_quality],
                vec![cap_quality],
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

        // Capacités : de la connaissance matière au pilotage industriel.
        for (cap_id, name, criticality, maturity) in [
            (cap_design, "Ingénierie produit", Criticality::High, 4),
            (
                cap_formulation,
                "Formulation des mélanges",
                Criticality::Critical,
                4,
            ),
            (cap_material, "Connaissance matériaux", Criticality::High, 3),
            (
                cap_architecture,
                "Architecture pneu",
                Criticality::Critical,
                4,
            ),
            (
                cap_simulation,
                "Simulation & modélisation",
                Criticality::High,
                3,
            ),
            (cap_test_material, "Essais matériaux", Criticality::High, 3),
            (cap_test_tire, "Essais pneus", Criticality::Critical, 4),
            (
                cap_industrial,
                "Industrialisation process",
                Criticality::Critical,
                3,
            ),
            (
                cap_quality,
                "Homologation & conformité",
                Criticality::Critical,
                3,
            ),
            (
                cap_supplier,
                "Qualification fournisseurs",
                Criticality::High,
                2,
            ),
        ] {
            data.capabilities.push(Capability {
                id: cap_id,
                name: name.into(),
                parent_id: None,
                level: 1,
                maturity: Some(maturity),
                criticality,
                revision: 1,
            });
        }

        // Applications : PLM, formulation, laboratoire, bancs d'essais,
        // simulation, MES, qualité et socle de données. Une GED d'essais
        // héritée reste en service avant son retrait.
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
                app_data,
                "Data Lake R&D",
                ApplicationKind::Platform,
                LifecycleState::Run,
                Criticality::High,
                team_data,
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
        // les essais, les données et la conformité sont des plateformes.
        data.products.push(Product {
            id: prod_design,
            name: "Conception Pneu".into(),
            kind: ProductKind::Customer,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_design),
            contributing_team_ids: vec![team_material, team_test, team_data],
            primary_value_stream_id: Some(vs_develop),
            primary_portfolio_id: None,
            business_domain_ids: vec![domain_design],
            value_proposition:
                "Concevoir un pneu qui concilie performance, sécurité, usure et coût industriel."
                    .into(),
            capability_ids: vec![cap_design, cap_architecture, cap_simulation],
            application_ids: vec![app_plm, app_cao, app_data],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_material,
            name: "Ingénierie Matériaux".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_material),
            contributing_team_ids: vec![team_test, team_data],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            business_domain_ids: vec![domain_material],
            value_proposition:
                "Fournir des formules et des connaissances matière fiables à tous les projets pneu."
                    .into(),
            capability_ids: vec![cap_material, cap_formulation],
            application_ids: vec![app_formulation, app_lims, app_data],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_test,
            name: "Essais & Validation".into(),
            kind: ProductKind::Platform,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_rd),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_test),
            contributing_team_ids: vec![team_material, team_design, team_data],
            primary_value_stream_id: None,
            primary_portfolio_id: None,
            business_domain_ids: vec![domain_test],
            value_proposition:
                "Apporter la preuve expérimentale de la performance, de la sécurité et de la durabilité."
                    .into(),
            capability_ids: vec![cap_test_material, cap_test_tire],
            application_ids: vec![app_bench, app_lims, app_data, app_ged],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_industrial,
            name: "Industrialisation Gamme".into(),
            kind: ProductKind::Internal,
            lifecycle: LifecycleState::Run,
            criticality: Criticality::Critical,
            parent_product_id: None,
            business_unit_id: Some(bu_industrial),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_industrial),
            contributing_team_ids: vec![team_design, team_test, team_quality],
            primary_value_stream_id: Some(vs_industrialize),
            primary_portfolio_id: None,
            business_domain_ids: vec![domain_industrial],
            value_proposition:
                "Transformer un pneu conçu en une gamme fabricable, stable et rentable en série."
                    .into(),
            capability_ids: vec![cap_industrial],
            application_ids: vec![app_mes, app_plm, app_data],
            revision: 1,
        });
        data.products.push(Product {
            id: prod_data,
            name: "Données Techniques & Simulation".into(),
            kind: ProductKind::Data,
            lifecycle: LifecycleState::Build,
            criticality: Criticality::High,
            parent_product_id: None,
            business_unit_id: Some(bu_rd),
            portfolio_ids: vec![],
            accountable_team_id: Some(team_data),
            contributing_team_ids: vec![team_material, team_design, team_test, team_industrial],
            primary_value_stream_id: Some(vs_develop),
            primary_portfolio_id: None,
            business_domain_ids: vec![domain_design, domain_test],
            value_proposition:
                "Une donnée technique unique, traçable et exploitable par la conception, les essais et l'usine."
                    .into(),
            capability_ids: vec![cap_simulation],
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
            business_domain_ids: vec![domain_quality, domain_industrial],
            value_proposition:
                "Prouver la conformité réglementaire et produit du matériau jusqu'à la série."
                    .into(),
            capability_ids: vec![cap_quality, cap_supplier],
            application_ids: vec![app_qms, app_plm],
            revision: 1,
        });

        // Interfaces : les échanges métier entre produits, les API
        // applicatives, et le réseau industriel qui relie l'usine.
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
        // conception consomme la matière et les essais ; l'usine consomme la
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
        // lakehouse et réseau industriel.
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
            (app_data, node_lake),
            (app_ged, node_plm),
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
            name: "Catalogue données techniques".into(),
            kind: ComponentKind::Service,
            interface_ids: vec![int_data],
            data_object_ids: vec![],
            revision: 1,
        });

        // Domaines métier : classification seule, jamais propriété.
        for (domain_id, name, description) in [
            (
                domain_material,
                "Matériaux",
                "Matières, mélanges, fournisseurs et propriétés physiques.",
            ),
            (
                domain_design,
                "Conception Pneu",
                "Architecture, profil, performance et simulation du pneu.",
            ),
            (
                domain_test,
                "Essais & Validation",
                "Essais laboratoire, banc et piste sur matériaux et pneus.",
            ),
            (
                domain_industrial,
                "Industrialisation",
                "Procédés, outillages, lignes pilotes et cadencement.",
            ),
            (
                domain_quality,
                "Qualité & Homologation",
                "Exigences réglementaires, conformité et preuves produit.",
            ),
        ] {
            data.domains.push(BusinessDomain {
                id: domain_id,
                name: name.into(),
                description: description.into(),
                parent_id: None,
                revision: 1,
            });
        }

        for (unit_id, name, description) in [
            (
                bu_rd,
                "R&D Pneu",
                "Conception, matériaux, essais et données techniques du pneu.",
            ),
            (
                bu_industrial,
                "Industrialisation",
                "Procédés, outillages et mise en série des gammes.",
            ),
            (
                bu_quality,
                "Qualité & Conformité",
                "Homologation, exigences réglementaires et preuves produit.",
            ),
        ] {
            data.business_units.push(BusinessUnit {
                id: unit_id,
                name: name.into(),
                description: description.into(),
                parent_id: None,
                revision: 1,
            });
        }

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
