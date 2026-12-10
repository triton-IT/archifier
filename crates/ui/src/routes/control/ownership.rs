//! Rattachement d'un objet à sa business unit et à son équipe propriétaire.

use archifier_core::map::MapDataset;
use archifier_core::ObjectId;

pub(crate) fn decision_team_id(data: &MapDataset, id: ObjectId) -> Option<ObjectId> {
    if let Some(product) = data.product(id) {
        return product.accountable_team_id;
    }
    if let Some(application) = data.application(id) {
        return application.operating_team_id;
    }
    if let Some(interface) = data.interface(id) {
        if let Some(provider_id) = interface.provider_product_id {
            return decision_team_id(data, provider_id);
        }
        if data.application(interface.provider_object_id).is_some() {
            return decision_team_id(data, interface.provider_object_id);
        }
    }
    if let Some(stage) = data.stage(id) {
        return data
            .value_stream(stage.value_stream_id)
            .and_then(|stream| stream.owner_team_id);
    }
    if let Some(team) = data.team(id) {
        return Some(team.id);
    }
    if let Some(node) = data.node(id) {
        return node.provider_team_id;
    }
    None
}

pub(crate) fn decision_ownership(data: &MapDataset, id: ObjectId) -> (String, String) {
    if let Some(product) = data.product(id) {
        let business_unit = product
            .business_unit_id
            .and_then(|unit_id| data.business_unit(unit_id))
            .map(|unit| unit.name.clone())
            .unwrap_or_else(|| "Sans business unit".into());
        let team = product
            .accountable_team_id
            .and_then(|team_id| data.team(team_id))
            .map(|team| team.name.clone())
            .unwrap_or_else(|| "Sans équipe".into());
        return (business_unit, team);
    }
    if let Some(application) = data.application(id) {
        let team = application
            .operating_team_id
            .and_then(|team_id| data.team(team_id))
            .map(|team| team.name.clone())
            .unwrap_or_else(|| "Sans équipe".into());
        return ("Applications".into(), team);
    }
    if let Some(interface) = data.interface(id) {
        if let Some(provider_id) = interface.provider_product_id {
            return decision_ownership(data, provider_id);
        }
        if data.application(interface.provider_object_id).is_some() {
            return decision_ownership(data, interface.provider_object_id);
        }
    }
    if let Some(stage) = data.stage(id) {
        if let Some(stream) = data.value_stream(stage.value_stream_id) {
            let team = stream
                .owner_team_id
                .and_then(|team_id| data.team(team_id))
                .map(|team| team.name.clone())
                .unwrap_or_else(|| "Sans équipe".into());
            return ("Value streams".into(), team);
        }
    }
    if let Some(team) = data.team(id) {
        return ("Équipes".into(), team.name.clone());
    }
    if let Some(node) = data.node(id) {
        let team = node
            .provider_team_id
            .and_then(|team_id| data.team(team_id))
            .map(|team| team.name.clone())
            .unwrap_or_else(|| "Sans équipe".into());
        return ("Infrastructure".into(), team);
    }
    if let Some(unit) = data.business_unit(id) {
        return (unit.name.clone(), "—".into());
    }
    ("Autres".into(), "—".into())
}
