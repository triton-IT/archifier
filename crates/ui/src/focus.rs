//! Gabarit commun des fiches : contexte système visuel pleine largeur.
//!
//! Toute fiche d'objet construit un `FocusGraph` et obtient le même rendu :
//! l'objet au centre, ses objets liés autour, les panneaux de lecture répartis
//! en bandes au-dessus et en dessous du schéma.

use crate::components::glyph_icon;
use crate::design::commands::interface_type_key;
use crate::diagram_filter::{group_type_options, DiagramTypeFilter};
use crate::i18n::t;
use crate::state::repo;
use archifier_core::map::MapDataset;
use archifier_core::ObjectId;
use archifier_repo::Repository;
use leptos::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ContextSide {
    Inside,
    Left,
    Right,
}

#[derive(Clone, Debug)]
struct ContextNode {
    id: ObjectId,
    label: String,
    sublabel: String,
    color_key: String,
    route: String,
    type_key: String,
    type_label: String,
    side: ContextSide,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Clone, Debug)]
struct ContextEdge {
    from: ObjectId,
    to: ObjectId,
    path: String,
    title: String,
}

#[derive(Clone, Debug)]
pub(crate) struct ContextVisual {
    width: f64,
    height: f64,
    center_id: ObjectId,
    center_x: f64,
    center_y: f64,
    center_w: f64,
    center_h: f64,
    center_label: String,
    center_meta: String,
    center_badge: Option<String>,
    center_type_key: String,
    center_type_label: String,
    empty_label: Option<String>,
    left_label: Option<String>,
    right_label: Option<String>,
    left_zone_y: Option<f64>,
    right_zone_y: Option<f64>,
    inside: Vec<ContextNode>,
    around: Vec<ContextNode>,
    edges: Vec<ContextEdge>,
    center_legend: String,
    inside_legend: Option<String>,
    around_legend: Option<String>,
}

impl ContextVisual {
    pub(crate) fn inside_count(&self) -> usize {
        self.inside.len()
    }

    pub(crate) fn around_count(&self) -> usize {
        self.around.len()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct FocusNode {
    pub(crate) id: ObjectId,
    pub(crate) label: String,
    pub(crate) sublabel: String,
    pub(crate) color_key: String,
    pub(crate) route: String,
}

#[derive(Clone, Debug)]
pub(crate) struct FocusLink {
    pub(crate) from: ObjectId,
    pub(crate) to: ObjectId,
    pub(crate) label: String,
}

pub(crate) struct FocusGraph {
    pub(crate) center_id: ObjectId,
    pub(crate) center_label: String,
    pub(crate) center_meta: String,
    pub(crate) center_badge: Option<String>,
    pub(crate) empty_label: Option<String>,
    pub(crate) inside: Vec<FocusNode>,
    pub(crate) left_label: Option<String>,
    pub(crate) left: Vec<FocusNode>,
    pub(crate) right_label: Option<String>,
    pub(crate) right: Vec<FocusNode>,
    pub(crate) links: Vec<FocusLink>,
    pub(crate) center_legend: String,
    pub(crate) inside_legend: Option<String>,
    pub(crate) around_legend: Option<String>,
}

fn navigate_hash(route: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_hash(route);
    }
}

fn shorten(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_string();
    }
    let mut out: String = value.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn context_anchor(
    id: ObjectId,
    toward: ObjectId,
    center_id: ObjectId,
    center_box: (f64, f64, f64, f64),
    nodes: &BTreeMap<ObjectId, ContextNode>,
) -> (f64, f64) {
    let (x, y, w, h) = center_box;
    let target_x = nodes
        .get(&toward)
        .map(|node| node.x + node.w / 2.0)
        .unwrap_or(x + w / 2.0);
    if id == center_id {
        return (if target_x < x + w / 2.0 { x } else { x + w }, y + h / 2.0);
    }
    let Some(node) = nodes.get(&id) else {
        return (x + w / 2.0, y + h / 2.0);
    };
    let anchor_x = match node.side {
        ContextSide::Left => node.x + node.w,
        ContextSide::Right => node.x,
        ContextSide::Inside => {
            if target_x > node.x + node.w / 2.0 {
                node.x + node.w
            } else {
                node.x
            }
        }
    };
    (anchor_x, node.y + node.h / 2.0)
}

/// Type d'objet affiché par un nœud de contexte.
///
/// Les objets natifs de la carte (produit, application, capacité…) sont
/// prioritaires ; les objets authored (élément, interface, vue) servent de
/// repli pour les fiches d'objet du référentiel.
/// Icône du sprite pour un type d'objet du contexte système.
///
/// Les clés sont celles de `object_type` : objet natif de la carte, interface,
/// vue ou élément du référentiel. Le repli reste une icône de boîte, jamais un
/// glyphe brut.
fn context_icon(type_key: &str) -> &'static str {
    if let Some(key) = type_key.strip_prefix("map:") {
        return match key {
            "product" => glyph_icon("product"),
            "application" | "component" => glyph_icon("component"),
            "value_stream" | "stage" => glyph_icon("stage"),
            "capability" => glyph_icon("capability"),
            "team" => glyph_icon("team"),
            "node" => glyph_icon("node"),
            "interface" => glyph_icon("interface"),
            "business_unit" => glyph_icon("business_unit"),
            _ => glyph_icon("rect"),
        };
    }
    if type_key.starts_with("interface:") {
        return glyph_icon("interface");
    }
    if type_key == "diagram" {
        return glyph_icon("diagram");
    }
    if let Some(rest) = type_key.strip_prefix("element:") {
        let key = rest.to_ascii_lowercase();
        return if key.contains("actor") || key.contains("role") || key.contains("stakeholder") {
            glyph_icon("actor")
        } else if key.contains("interface") || key.contains("port") {
            glyph_icon("interface")
        } else if key.contains("process") || key.contains("function") || key.contains("task") {
            glyph_icon("process")
        } else if key.contains("service") {
            glyph_icon("service")
        } else if key.contains("event") {
            glyph_icon("event")
        } else if key.contains("node") || key.contains("device") || key.contains("network") {
            glyph_icon("node")
        } else if key.contains("component") || key.contains("application") || key.contains("class")
        {
            glyph_icon("component")
        } else if key.contains("object") || key.contains("data") || key.contains("artifact") {
            glyph_icon("object")
        } else if key.contains("product") {
            glyph_icon("product")
        } else {
            glyph_icon("rect")
        };
    }
    glyph_icon("rect")
}

fn object_type(repository: &Repository, data: &MapDataset, id: ObjectId) -> (String, String) {
    if data.application(id).is_some() {
        return ("map:application".into(), "Application".into());
    }
    if data.product(id).is_some() {
        return ("map:product".into(), "Produit".into());
    }
    if data.value_stream(id).is_some() {
        return ("map:value_stream".into(), "Value stream".into());
    }
    if data.stage(id).is_some() {
        return ("map:stage".into(), "Étape".into());
    }
    if data.capability(id).is_some() {
        return ("map:capability".into(), "Capacité".into());
    }
    if data.team(id).is_some() {
        return ("map:team".into(), "Équipe".into());
    }
    if data.component(id).is_some() {
        return ("map:component".into(), "Composant".into());
    }
    if data.interface(id).is_some() {
        return ("map:interface".into(), "Interface".into());
    }
    if data.node(id).is_some() {
        return ("map:node".into(), "Nœud".into());
    }
    if data.domain(id).is_some() {
        return ("map:business_unit".into(), "Business unit".into());
    }

    if let Some(element) = repository.element(id) {
        let label = repository
            .metamodel()
            .profile_for(element.notation)
            .and_then(|profile| profile.element_by_metaclass(&element.metaclass))
            .map(|definition| definition.label.clone())
            .unwrap_or_else(|| element.metaclass.clone());
        return (
            format!(
                "element:{}:{}",
                element.notation.as_str(),
                element.metaclass
            ),
            label,
        );
    }
    if let Some(interface) = repository.interface_detail(id) {
        return (
            interface_type_key(interface.interface.category),
            format!("Interface {}", interface.interface.category.label()),
        );
    }
    if repository.diagram_detail(id).is_some() {
        return ("diagram".into(), "Vue".into());
    }
    if let Some(reference) = repository.object_ref(id) {
        return (
            format!("object:{}", reference.object_type.as_str()),
            reference.object_type.label().into(),
        );
    }
    ("unknown".into(), "Objet".into())
}

pub(crate) fn build_focus_context(graph: FocusGraph) -> ContextVisual {
    let FocusGraph {
        center_id,
        center_label,
        center_meta,
        center_badge,
        empty_label,
        inside,
        left_label,
        left,
        right_label,
        right,
        links,
        center_legend,
        inside_legend,
        around_legend,
    } = graph;

    let repository = repo();
    let map_data = repository.map_data();
    let type_of = |id: ObjectId| object_type(&repository, &map_data, id);
    let (center_type_key, center_type_label) = type_of(center_id);

    // Le schéma occupe toute la largeur de la fiche. Les objets liés passent sur
    // deux colonnes de chaque côté dès qu'ils sont nombreux : la hauteur reste
    // lisible et la largeur disponible est réellement utilisée.
    let width = 1480.0;
    let margin_x = 24.0;
    let section_gap = 24.0;
    let center_y = 44.0;
    let header_h = 84.0;
    let padding = 24.0;
    let node_w = 208.0;
    let node_h = 68.0;
    let node_gap = 16.0;
    let around_w = 190.0;
    let around_h = 62.0;
    let around_gap_x = 12.0;
    let around_gap_y = 10.0;
    let row_step = around_h + around_gap_y;

    let left_count = left.len();
    let right_count = right.len();
    let left_cols = if left_count <= 6 { 1 } else { 2 };
    let right_cols = if right_count <= 6 { 1 } else { 2 };
    let side_width =
        |cols: usize| cols as f64 * around_w + cols.saturating_sub(1) as f64 * around_gap_x;
    let left_width = if left_count == 0 {
        0.0
    } else {
        side_width(left_cols)
    };
    let right_width = if right_count == 0 {
        0.0
    } else {
        side_width(right_cols)
    };
    let center_x = margin_x + left_width + if left_count == 0 { 0.0 } else { section_gap };
    let center_w = width
        - margin_x
        - right_width
        - if right_count == 0 { 0.0 } else { section_gap }
        - center_x;

    let columns = (((center_w - 2.0 * padding + node_gap) / (node_w + node_gap)).floor() as usize)
        .clamp(1, 3);
    let rows = inside.len().max(1).div_ceil(columns);
    let grid_h = if inside.is_empty() {
        52.0
    } else {
        rows as f64 * node_h + rows.saturating_sub(1) as f64 * node_gap
    };
    let center_h = header_h + padding + grid_h + padding;
    let grid_w = columns as f64 * node_w + columns.saturating_sub(1) as f64 * node_gap;
    let grid_x = center_x + (center_w - grid_w) / 2.0;

    let mut inside_nodes = Vec::new();
    for (index, node) in inside.into_iter().enumerate() {
        let column = index % columns;
        let row = index / columns;
        let (type_key, type_label) = type_of(node.id);
        inside_nodes.push(ContextNode {
            id: node.id,
            label: node.label,
            sublabel: node.sublabel,
            color_key: node.color_key,
            route: node.route,
            type_key,
            type_label,
            side: ContextSide::Inside,
            x: grid_x + column as f64 * (node_w + node_gap),
            y: center_y + header_h + row as f64 * (node_h + node_gap),
            w: node_w,
            h: node_h,
        });
    }

    let around_rows = |count: usize, cols: usize| if count == 0 { 0 } else { count.div_ceil(cols) };
    let side_height = |count: usize, cols: usize| {
        let rows = around_rows(count, cols);
        if rows == 0 {
            0.0
        } else {
            rows as f64 * around_h
                + rows.saturating_sub(1) as f64 * around_gap_y
                + if cols > 1 { row_step / 2.0 } else { 0.0 }
        }
    };
    let left_height = side_height(left_count, left_cols);
    let right_height = side_height(right_count, right_cols);
    let left_top = center_y + ((center_h - left_height) / 2.0).max(0.0);
    let right_top = center_y + ((center_h - right_height) / 2.0).max(0.0);
    let along_left = left_count > 0;
    let along_right = right_count > 0;
    let left_rows_count = around_rows(left_count, left_cols);
    let right_rows_count = around_rows(right_count, right_cols);
    let inner_left_x = center_x - section_gap - around_w;
    let inner_right_x = center_x + center_w + section_gap;

    let mut around = Vec::new();
    for (index, node) in left.into_iter().enumerate() {
        let column = index / left_rows_count.max(1);
        let row = index % left_rows_count.max(1);
        let (type_key, type_label) = type_of(node.id);
        around.push(ContextNode {
            id: node.id,
            label: node.label,
            sublabel: node.sublabel,
            color_key: node.color_key,
            route: node.route,
            type_key,
            type_label,
            side: ContextSide::Left,
            x: inner_left_x - column as f64 * (around_w + around_gap_x),
            y: left_top + row as f64 * row_step + if column > 0 { row_step / 2.0 } else { 0.0 },
            w: around_w,
            h: around_h,
        });
    }
    for (index, node) in right.into_iter().enumerate() {
        let column = index / right_rows_count.max(1);
        let row = index % right_rows_count.max(1);
        let (type_key, type_label) = type_of(node.id);
        around.push(ContextNode {
            id: node.id,
            label: node.label,
            sublabel: node.sublabel,
            color_key: node.color_key,
            route: node.route,
            type_key,
            type_label,
            side: ContextSide::Right,
            x: inner_right_x + column as f64 * (around_w + around_gap_x),
            y: right_top + row as f64 * row_step + if column > 0 { row_step / 2.0 } else { 0.0 },
            w: around_w,
            h: around_h,
        });
    }

    let mut positions: BTreeMap<ObjectId, ContextNode> = BTreeMap::new();
    for node in inside_nodes.iter().chain(around.iter()) {
        positions.insert(node.id, node.clone());
    }

    let center_box = (center_x, center_y, center_w, center_h);
    let mut edges = Vec::new();
    for link in links {
        if link.from == link.to {
            continue;
        }
        let from_known = link.from == center_id || positions.contains_key(&link.from);
        let to_known = link.to == center_id || positions.contains_key(&link.to);
        if !from_known || !to_known {
            continue;
        }
        let (sx, sy) = context_anchor(link.from, link.to, center_id, center_box, &positions);
        let (tx, ty) = context_anchor(link.to, link.from, center_id, center_box, &positions);
        let mid = (sx + tx) / 2.0;
        let from_label = if link.from == center_id {
            center_label.clone()
        } else {
            positions
                .get(&link.from)
                .map(|node| node.label.clone())
                .unwrap_or_else(|| "?".into())
        };
        let to_label = if link.to == center_id {
            center_label.clone()
        } else {
            positions
                .get(&link.to)
                .map(|node| node.label.clone())
                .unwrap_or_else(|| "?".into())
        };
        edges.push(ContextEdge {
            from: link.from,
            to: link.to,
            path: format!(
                "M {sx:.1} {sy:.1} C {mid:.1} {sy:.1}, {mid:.1} {ty:.1}, {tx:.1} {ty:.1}"
            ),
            title: format!("{} — {} → {}", link.label, from_label, to_label),
        });
    }

    let content_bottom = (center_y + center_h)
        .max(left_top + left_height)
        .max(right_top + right_height);
    ContextVisual {
        width,
        height: content_bottom + 28.0,
        center_id,
        center_x,
        center_y,
        center_w,
        center_h,
        center_label,
        center_meta,
        center_badge,
        center_type_key,
        center_type_label,
        empty_label,
        left_label: along_left.then_some(left_label).flatten(),
        right_label: along_right.then_some(right_label).flatten(),
        left_zone_y: along_left.then_some(left_top - 10.0),
        right_zone_y: along_right.then_some(right_top - 10.0),
        inside: inside_nodes,
        around,
        edges,
        center_legend,
        inside_legend,
        around_legend,
    }
}

pub(crate) fn focus_context_card(
    summary: String,
    visual: ContextVisual,
    action: Option<(String, String)>,
) -> AnyView {
    let ContextVisual {
        width,
        height,
        center_id,
        center_x,
        center_y,
        center_w,
        center_h,
        center_label,
        center_meta,
        center_badge,
        center_type_key,
        center_type_label,
        empty_label,
        left_label,
        right_label,
        left_zone_y,
        right_zone_y,
        inside,
        around,
        edges,
        center_legend,
        inside_legend,
        around_legend,
    } = visual;
    let center_icon = context_icon(&center_type_key);
    // Une étape de value stream a une icône dédiée : le mot « Étape » serait
    // redondant dans la boîte centrale. Le type reste nommé dans l'en-tête de
    // fiche, la légende et l'infobulle de l'icône.
    let center_type_caption = (center_type_key != "map:stage").then(|| center_type_label.clone());
    let center_type_tooltip = if center_type_key == "map:stage" {
        "Étape de value stream".to_string()
    } else {
        center_type_label.clone()
    };
    let inside_swatch = inside
        .first()
        .map(|node| node.color_key.clone())
        .unwrap_or_else(|| "run".into());

    let mut type_entries = Vec::new();
    let mut type_by_id = HashMap::new();
    for node in inside.iter().chain(around.iter()) {
        type_entries.push((node.type_key.clone(), node.type_label.clone()));
        type_by_id.insert(node.id, node.type_key.clone());
    }
    type_entries.push((center_type_key.clone(), center_type_label.clone()));
    type_by_id.insert(center_id, center_type_key.clone());
    let options = group_type_options(type_entries, Some(&center_type_key));
    let options_signal = Signal::derive(move || options.clone());
    let hidden_types = RwSignal::new(HashSet::<String>::new());
    let action_view = action.map(|(href, label)| {
        view! { <a class="btn ghost small" href=href>{label}</a> }
    });

    view! {
        <section class="card entity-context" aria-labelledby="entity-context-title">
            <header class="card-head entity-context-head">
                <div>
                    <h2 id="entity-context-title">"Système · contexte visuel"</h2>
                    <p class="muted small">{summary}</p>
                </div>
                <div class="entity-context-tools">
                    <DiagramTypeFilter
                        class="inline"
                        options=options_signal
                        hidden=hidden_types
                    />
                    {action_view}
                </div>
            </header>
            {move || {
                let hidden = hidden_types.get();
                let visible_inside: Vec<ContextNode> = inside
                    .iter()
                    .filter(|node| !hidden.contains(&node.type_key))
                    .cloned()
                    .collect();
                let visible_around: Vec<ContextNode> = around
                    .iter()
                    .filter(|node| !hidden.contains(&node.type_key))
                    .cloned()
                    .collect();
                let endpoint_visible = |id: &ObjectId| {
                    *id == center_id
                        || type_by_id
                            .get(id)
                            .map(|type_key| !hidden.contains(type_key))
                            .unwrap_or(true)
                };
                let visible_edges: Vec<ContextEdge> = edges
                    .iter()
                    .filter(|edge| {
                        endpoint_visible(&edge.from) && endpoint_visible(&edge.to)
                    })
                    .cloned()
                    .collect();
                let has_inside = !visible_inside.is_empty();
                let has_around = !visible_around.is_empty();
                let has_edges = !visible_edges.is_empty();
                let has_left = visible_around
                    .iter()
                    .any(|node| node.side == ContextSide::Left);
                let has_right = visible_around
                    .iter()
                    .any(|node| node.side == ContextSide::Right);
                let empty_text = if !hidden.is_empty() && !has_inside && !has_around {
                    Some(t("diagram.filters.empty"))
                } else if hidden.is_empty() {
                    empty_label.clone().filter(|_| !has_inside)
                } else {
                    None
                };
                let inside_legend = inside_legend.clone().filter(|_| has_inside);
                let around_legend = around_legend.clone().filter(|_| has_around);

                view! {
                    <>
                        <div class="entity-context-canvas">
                            <svg
                                class="entity-context-svg"
                                role="group"
                                aria-label=format!("Contexte système : {center_label}")
                                viewBox=format!("0 0 {width} {height}")
                                preserveAspectRatio="xMidYMid meet"
                            >
                                <defs>
                                    <marker
                                        id="entity-context-arrow"
                                        viewBox="0 0 10 10"
                                        refX="9"
                                        refY="5"
                                        markerWidth="7"
                                        markerHeight="7"
                                        orient="auto-start-reverse"
                                    >
                                        <path d="M 0 0 L 10 5 L 0 10 z" class="map-arrow-head"></path>
                                    </marker>
                                </defs>
                                // Le fond de la boîte centrale est une couche de fond :
                                // il doit passer sous les arêtes, sinon les liaisons vers
                                // les objets englobés (étapes d'un value stream) sont
                                // masquées, pointes de flèche comprises.
                                <g class="context-center">
                                    <rect
                                        x=center_x
                                        y=center_y
                                        width=center_w
                                        height=center_h
                                        rx="16"
                                    ></rect>
                                </g>
                                {visible_edges.into_iter().map(|edge| view! {
                                    <g class="map-edge context-edge">
                                        <path
                                            class="map-edge-line"
                                            d=edge.path
                                            marker-end="url(#entity-context-arrow)"
                                        ></path>
                                        <title>{edge.title}</title>
                                    </g>
                                }).collect_view()}
                                <g class="context-center">
                                    <g class="context-icon context-center-icon">
                                        <use
                                            href=center_icon
                                            x=center_x + 18.0
                                            y=center_y + 8.0
                                            width="16"
                                            height="16"
                                        ></use>
                                        <title>{center_type_tooltip.clone()}</title>
                                    </g>
                                    {center_type_caption.clone().map(|label| view! {
                                        <text
                                            x=center_x + 40.0
                                            y=center_y + 17.0
                                            class="context-center-kind"
                                        >
                                            {label}
                                        </text>
                                    })}
                                    <text
                                        x=center_x + 18.0
                                        y=center_y + 38.0
                                        class="context-center-title"
                                    >
                                        {shorten(&center_label, 46)}
                                    </text>
                                    <text
                                        x=center_x + 18.0
                                        y=center_y + 57.0
                                        class="context-center-sub"
                                    >
                                        {center_meta.clone()}
                                    </text>
                                    {center_badge.clone().map(|badge| view! {
                                        <text
                                            x=center_x + center_w - 16.0
                                            y=center_y + 38.0
                                            text-anchor="end"
                                            class="context-center-badge"
                                        >
                                            {badge}
                                        </text>
                                    })}
                                </g>
                                {left_label.clone().filter(|_| has_left).map(|label| view! {
                                    <text
                                        x=24.0
                                        y=left_zone_y.unwrap_or(center_y)
                                        class="context-zone-label"
                                    >
                                        {label}
                                    </text>
                                })}
                                {right_label.clone().filter(|_| has_right).map(|label| view! {
                                    <text
                                        x=center_x + center_w + 28.0
                                        y=right_zone_y.unwrap_or(center_y)
                                        class="context-zone-label"
                                    >
                                        {label}
                                    </text>
                                })}
                                {empty_text.map(|label| view! {
                                    <text
                                        x=center_x + center_w / 2.0
                                        y=center_y + 110.0
                                        text-anchor="middle"
                                        class="context-empty"
                                    >
                                        {label}
                                    </text>
                                })}
                                {visible_inside.into_iter().map(context_node_view).collect_view()}
                                {visible_around.into_iter().map(context_node_view).collect_view()}
                            </svg>
                        </div>
                        <footer class="entity-context-legend">
                            <span>
                                <i class="swatch context-swatch-center"></i>{center_legend.clone()}
                            </span>
                            {inside_legend.map(|label| view! {
                                <span><i class=format!("swatch c-{inside_swatch}")></i>{label}</span>
                            })}
                            {around_legend.map(|label| view! {
                                <span><i class="swatch c-external"></i>{label}</span>
                            })}
                            {(has_inside || has_around || has_edges).then(|| view! {
                                <span><i class="context-line-swatch"></i>"Relation"</span>
                            })}
                            {(!has_around && hidden.is_empty()).then(|| view! {
                                <span class="muted">"Aucun objet lié visible"</span>
                            })}
                        </footer>
                    </>
                }.into_any()
            }}
        </section>
    }
    .into_any()
}

fn context_node_view(node: ContextNode) -> AnyView {
    let icon = context_icon(&node.type_key);
    let label = shorten(&node.label, 26);
    let sublabel = shorten(&node.sublabel, 30);
    let aria = format!("{} — {} — ouvrir la fiche", node.label, node.sublabel);
    let route = node.route.clone();
    let key_route = node.route.clone();
    view! {
        <g
            class=format!("map-node context-node c-{}", node.color_key)
            role="link"
            tabindex="0"
            aria-label=aria
            on:click=move |_| navigate_hash(&route)
            on:keydown=move |ev: web_sys::KeyboardEvent| {
                if ev.key() == "Enter" || ev.key() == " " {
                    ev.prevent_default();
                    navigate_hash(&key_route);
                }
            }
        >
            <rect x=node.x y=node.y width=node.w height=node.h rx="9"></rect>
            <use
                href=icon
                x=node.x + 8.0
                y=node.y + 8.0
                width="14"
                height="14"
                class="context-icon"
            ></use>
            <text x=node.x + 30.0 y=node.y + 26.0 class="map-node-label">{label}</text>
            <text x=node.x + 30.0 y=node.y + 46.0 class="map-node-sub">{sublabel}</text>
            <title>{node.label.clone()}</title>
        </g>
    }
    .into_any()
}

pub(crate) fn panel(title: &str, body: AnyView) -> AnyView {
    view! {
        <section class="card">
            <header class="card-head"><h2>{title.to_string()}</h2></header>
            <div class="card-body">{body}</div>
        </section>
    }
    .into_any()
}

pub(crate) fn focus_layout(left: Vec<AnyView>, center: AnyView, right: Vec<AnyView>) -> AnyView {
    view! {
        <div class="entity-focus">
            <aside class="entity-rail entity-rail-left">{left.into_iter().collect_view()}</aside>
            {center}
            <aside class="entity-rail entity-rail-right">{right.into_iter().collect_view()}</aside>
        </div>
    }
    .into_any()
}
