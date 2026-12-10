//! Préférences locales de l'Explorer (Option B).
//!
//! Favoris, récents et vues sauvegardées sont des préférences d'utilisateur,
//! pas des faits d'architecture : elles vivent dans le `localStorage`, sont
//! indexées par utilisateur courant et ne partent jamais dans le snapshot.

use crate::state::repo;
use archifier_core::catalog::ExplorerQuery;
use archifier_core::ObjectId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const FAVORITES: &str = "archifier:explorer:favorites";
const RECENTS: &str = "archifier:explorer:recents";
const SAVED_VIEWS: &str = "archifier:explorer:saved-views";
const QUALITY_EXPORTS: &str = "archifier:quality:exports";
const RECENT_LIMIT: usize = 20;
const EXPORT_LIMIT: usize = 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExportRecord {
    pub at: String,
    pub kind: String,
    pub file: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedView {
    pub id: String,
    pub name: String,
    pub query: ExplorerQuery,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn user_key(prefix: &str) -> String {
    format!("{prefix}:{}", repo().current_user())
}

fn read<T: for<'de> Deserialize<'de> + Default>(key: &str) -> T {
    let Some(storage) = storage() else {
        return T::default();
    };
    storage
        .get_item(key)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn write<T: Serialize>(key: &str, value: &T) {
    let Some(storage) = storage() else {
        return;
    };
    if let Ok(raw) = serde_json::to_string(value) {
        let _ = storage.set_item(key, &raw);
    }
}

pub fn favorites() -> BTreeSet<ObjectId> {
    read::<Vec<String>>(&user_key(FAVORITES))
        .into_iter()
        .filter_map(|id| id.parse().ok())
        .collect()
}

pub fn is_favorite(id: ObjectId) -> bool {
    favorites().contains(&id)
}

/// Bascule un favori et retourne son nouvel état.
pub fn toggle_favorite(id: ObjectId) -> bool {
    let mut ids: Vec<String> = read(&user_key(FAVORITES));
    let needle = id.to_string();
    if let Some(position) = ids.iter().position(|candidate| candidate == &needle) {
        ids.remove(position);
        write(&user_key(FAVORITES), &ids);
        false
    } else {
        ids.insert(0, needle);
        write(&user_key(FAVORITES), &ids);
        true
    }
}

pub fn recents() -> Vec<ObjectId> {
    read::<Vec<String>>(&user_key(RECENTS))
        .into_iter()
        .filter_map(|id| id.parse().ok())
        .collect()
}

pub fn record_recent(id: ObjectId) {
    let mut ids: Vec<String> = read(&user_key(RECENTS));
    let needle = id.to_string();
    ids.retain(|candidate| candidate != &needle);
    ids.insert(0, needle);
    ids.truncate(RECENT_LIMIT);
    write(&user_key(RECENTS), &ids);
}

pub fn saved_views() -> Vec<SavedView> {
    read::<Vec<SavedView>>(&user_key(SAVED_VIEWS))
}

pub fn save_view(name: &str, query: &ExplorerQuery) -> Option<SavedView> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let mut views = saved_views();
    let id = format!("sv-{}-{}", js_sys::Date::now(), views.len());
    let view = SavedView {
        id: id.clone(),
        name: name.to_string(),
        query: query.clone(),
    };
    views.insert(0, view.clone());
    write(&user_key(SAVED_VIEWS), &views);
    Some(view)
}

pub fn delete_view(id: &str) {
    let mut views = saved_views();
    views.retain(|view| view.id != id);
    write(&user_key(SAVED_VIEWS), &views);
}

/// Historique local des exports qualité (diagnostic, pas un fait d'architecture).
pub fn quality_exports() -> Vec<ExportRecord> {
    read::<Vec<ExportRecord>>(&user_key(QUALITY_EXPORTS))
}

pub fn clear_quality_exports() {
    write(&user_key(QUALITY_EXPORTS), &Vec::<ExportRecord>::new());
}

pub fn record_quality_export(kind: &str, file: &str) {
    let at = js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_default();
    let mut records = quality_exports();
    records.insert(
        0,
        ExportRecord {
            at,
            kind: kind.to_string(),
            file: file.to_string(),
        },
    );
    records.truncate(EXPORT_LIMIT);
    write(&user_key(QUALITY_EXPORTS), &records);
}
