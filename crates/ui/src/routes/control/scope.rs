//! Périmètre de lecture partagé par les onglets du Contrôle.

use crate::state::business_unit_scope;
use archifier_core::map::MapDataset;
use archifier_core::ObjectId;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub(crate) struct ContextSets {
    pub(crate) products: BTreeSet<ObjectId>,
    pub(crate) teams: BTreeSet<ObjectId>,
    pub(crate) capabilities: BTreeSet<ObjectId>,
    pub(crate) applications: BTreeSet<ObjectId>,
    pub(crate) interfaces: BTreeSet<ObjectId>,
    pub(crate) components: BTreeSet<ObjectId>,
    pub(crate) nodes: BTreeSet<ObjectId>,
    pub(crate) stages: BTreeSet<ObjectId>,
    pub(crate) business_units: BTreeSet<ObjectId>,
}

impl ContextSets {
    pub(crate) fn contains(&self, id: ObjectId) -> bool {
        self.products.contains(&id)
            || self.teams.contains(&id)
            || self.capabilities.contains(&id)
            || self.applications.contains(&id)
            || self.interfaces.contains(&id)
            || self.components.contains(&id)
            || self.nodes.contains(&id)
            || self.stages.contains(&id)
            || self.business_units.contains(&id)
    }
}

pub(crate) fn context_sets(
    data: &MapDataset,
    business_unit: Option<ObjectId>,
    site: Option<ObjectId>,
    value_stream: Option<ObjectId>,
    reference: &str,
) -> Option<ContextSets> {
    if business_unit.is_none() && site.is_none() && value_stream.is_none() {
        return None;
    }
    let scope = business_unit.map(|id| {
        business_unit_scope(data, &[id])
            .into_iter()
            .collect::<BTreeSet<_>>()
    });
    let stream_products: BTreeSet<ObjectId> = value_stream
        .map(|stream_id| {
            data.stages
                .iter()
                .filter(|stage| stage.value_stream_id == stream_id)
                .flat_map(|stage| stage.product_ids.iter().copied())
                .collect()
        })
        .unwrap_or_default();
    let products: Vec<&archifier_core::map::Product> = data
        .products
        .iter()
        .filter(|product| {
            scope.as_ref().is_none_or(|scope| {
                product
                    .business_unit_id
                    .is_some_and(|id| scope.contains(&id))
            })
        })
        .filter(|product| site.is_none_or(|id| data.product_has_site(product, id)))
        .filter(|product| {
            value_stream.is_none_or(|stream_id| {
                product.primary_value_stream_id == Some(stream_id)
                    || stream_products.contains(&product.id)
            })
        })
        .collect();

    let mut sets = ContextSets {
        business_units: business_unit
            .map(|id| {
                business_unit_scope(data, &[id])
                    .into_iter()
                    .collect::<BTreeSet<_>>()
            })
            .unwrap_or_default(),
        ..ContextSets::default()
    };
    for product in &products {
        sets.products.insert(product.id);
        sets.teams.extend(product.accountable_team_id);
        sets.teams
            .extend(product.contributing_team_ids.iter().copied());
        sets.capabilities
            .extend(product.capability_ids.iter().copied());
        sets.applications
            .extend(product.application_ids.iter().copied());
        if let Some(stream) = product.primary_value_stream_id {
            for stage in data
                .stages
                .iter()
                .filter(|stage| stage.value_stream_id == stream)
            {
                sets.stages.insert(stage.id);
            }
        }
    }
    if let Some(stream_id) = value_stream {
        sets.stages.extend(
            data.stages
                .iter()
                .filter(|stage| stage.value_stream_id == stream_id)
                .map(|stage| stage.id),
        );
    }
    // Une capacité habilitante portée par une étape reste dans le périmètre,
    // même si aucun produit du périmètre ne la réalise encore.
    for stage_id in sets.stages.clone() {
        if let Some(stage) = data.stage(stage_id) {
            sets.capabilities
                .extend(stage.capability_ids.iter().copied());
        }
    }
    for application_id in &sets.applications {
        if let Some(application) = data.application(*application_id) {
            sets.components
                .extend(application.component_ids.iter().copied());
            sets.nodes.extend(application.node_ids.iter().copied());
        }
    }
    for interface in &data.interfaces {
        if interface
            .provider_product_id
            .is_some_and(|id| sets.products.contains(&id))
            || sets.applications.contains(&interface.provider_object_id)
        {
            sets.interfaces.insert(interface.id);
        }
    }
    for consumption in &data.consumptions {
        if sets.products.contains(&consumption.consumer_object_id)
            || sets.applications.contains(&consumption.consumer_object_id)
        {
            if let Some(version) = data
                .versions
                .iter()
                .find(|version| version.id == consumption.interface_version_id)
            {
                sets.interfaces.insert(version.interface_id);
            }
        }
    }
    sets.interfaces
        .retain(|id| interface_active_on(data, *id, reference));
    Some(sets)
}

fn interface_active_on(data: &MapDataset, interface_id: ObjectId, date: &str) -> bool {
    let versions: Vec<&archifier_core::map::MapInterfaceVersion> = data
        .versions
        .iter()
        .filter(|version| version.interface_id == interface_id)
        .collect();
    versions.is_empty()
        || versions.iter().any(|version| {
            version
                .available_from
                .as_deref()
                .is_none_or(|from| from <= date)
                && version
                    .available_until
                    .as_deref()
                    .is_none_or(|until| until >= date)
        })
}
