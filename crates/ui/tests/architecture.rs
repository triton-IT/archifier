//! Tests d'architecture de la frontière UI ↔ dépôt ↔ stockage.
//!
//! Ils sont volontairement basés sur une lecture des sources : le compilateur ne
//! peut pas distinguer un accès IndexedDB caché dans une vue d'un appel normal.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(rust_files(&path));
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    out
}

fn source(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn ui_views_do_not_touch_storage() {
    let views = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/views");
    let forbidden = [
        "indexed_db",
        "local_storage",
        "IdbStore",
        "SnapshotStore",
        "CollabStore",
        "MemoryStore",
        "Repository::new",
        "archifier_repo::Repository",
    ];
    for file in rust_files(&views) {
        let text = source(&file);
        for needle in forbidden {
            assert!(
                !text.contains(needle),
                "{} contient un accès au stockage interdit : {needle}",
                file.display()
            );
        }
    }
}

#[test]
fn idb_store_is_only_known_by_boot() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in rust_files(&src) {
        let text = source(&file);
        if text.contains("IdbStore") {
            assert!(
                file.ends_with("boot.rs"),
                "IdbStore ne doit apparaître que dans boot.rs, trouvé dans {}",
                file.display()
            );
        }
    }
}

#[test]
fn memory_fallback_is_documented_exception() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in rust_files(&src) {
        let text = source(&file);
        if text.contains("MemoryStore") {
            let allowed = file.ends_with("boot.rs") || file.ends_with("state.rs");
            assert!(
                allowed,
                "MemoryStore n'est autorisé que dans boot.rs (racine de composition) \
                 et state.rs (repli anti-panic documenté), trouvé dans {}",
                file.display()
            );
        }
    }
}

#[test]
fn canvas_never_writes_layout_directly() {
    let canvas = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/canvas");
    let forbidden = [
        "save_layout",
        "create_element",
        "create_relationship",
        "repo()",
    ];
    for file in rust_files(&canvas) {
        let text = source(&file);
        for needle in forbidden {
            assert!(
                !text.contains(needle),
                "{} : le canvas ne doit jamais ?crire le layout ni lire le d?p?t ({needle})",
                file.display()
            );
        }
    }
}

#[test]
fn authored_schemas_share_one_presentation_and_drag_path() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let canvas = source(&root.join("src/canvas/mod.rs"));
    for needle in [
        "fn render_nodes(",
        "ViewCommandBody::MoveNode",
        "on:pointerdown",
    ] {
        assert!(
            canvas.contains(needle),
            "le canvas doit porter le rendu et le glissement des nœuds : {needle}"
        );
    }

    // Les deux postures (conception et lecture) réutilisent le même Canvas.
    let design = source(&root.join("src/routes/design.rs"));
    assert_eq!(
        design.matches("<Canvas ").count(),
        1,
        "conception et lecture doivent réutiliser un seul composant de schéma"
    );

    // Aucun autre écran ne doit réimplémenter le commit d'un déplacement.
    for file in rust_files(&root.join("src")) {
        if file.ends_with("canvas/mod.rs") {
            continue;
        }
        assert!(
            !source(&file).contains("ViewCommandBody::MoveNode"),
            "{} duplique le déplacement d'un nœud hors du canvas",
            file.display()
        );
    }
}

#[test]
fn schema_surfaces_share_pointer_drag_logic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let shared = source(&root.join("src/diagram_drag.rs"));
    for needle in [
        "pub fn capture_pointer",
        "pub fn release_pointer",
        "pub fn scale_from_view",
    ] {
        assert!(
            shared.contains(needle),
            "la gestuelle des schémas doit rester dans diagram_drag.rs : {needle}"
        );
    }

    for relative in ["src/canvas/mod.rs", "src/focus.rs"] {
        let text = source(&root.join(relative));
        for needle in ["crate::diagram_drag", "on:pointerdown", "capture_pointer"] {
            assert!(
                text.contains(needle),
                "{relative} doit réutiliser la gestuelle partagée : {needle}"
            );
        }
    }

    // Aucune surface ne réimplémente la capture du pointeur.
    for file in rust_files(&root.join("src")) {
        if file.ends_with("diagram_drag.rs") {
            continue;
        }
        assert!(
            !source(&file).contains("fn capture_pointer("),
            "{} duplique la capture du pointeur hors de diagram_drag.rs",
            file.display()
        );
    }
}

#[test]
fn inspector_never_writes_repository() {
    let inspector = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/inspector");
    let forbidden = [
        "save_layout",
        "create_element",
        "create_relationship",
        "create_interface",
        "set_diagram_publication",
        "update_element(",
        "update_domain(",
        "rename_interface(",
    ];
    for file in rust_files(&inspector) {
        let text = source(&file);
        for needle in forbidden {
            assert!(
                !text.contains(needle),
                "{} : l'inspecteur doit passer par le bus, pas par le d?p?t ({needle})",
                file.display()
            );
        }
    }
}

#[test]
fn every_layout_write_goes_through_commands() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in rust_files(&src) {
        if file.ends_with("design/commands.rs") {
            continue;
        }
        let text = source(&file);
        assert!(
            !text.contains(".save_layout(") && !text.contains(".save_layout_expect("),
            "{} ?crit le layout hors de design/commands.rs",
            file.display()
        );
    }
}

#[test]
fn repository_surface_is_frozen() {
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../repo/src/lib.rs");
    let text = source(&lib);
    for method in [
        "pub fn save_layout_expect",
        "pub fn view_cards",
        "pub fn rename_interface",
        "pub fn set_diagram_publication",
        "pub fn interface_of_version",
        "pub fn update_relationship_endpoints",
        "pub fn create_diagram_with_subject",
        "pub fn set_diagram_subject",
        "pub fn ensure_free_view_domain",
        "pub fn views_for_subject",
    ] {
        assert!(text.contains(method), "m?thode additive absente : {method}");
    }
}

#[test]
fn atelier_does_not_require_a_perimeter() {
    let atelier = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes/atelier.rs");
    let text = source(&atelier);
    assert!(
        !text.contains("create_domain") && !text.contains("atelier.first_domain"),
        "l'Atelier ne doit plus demander de créer un périmètre"
    );
    assert!(
        text.contains("atelier.subject") && text.contains("SubjectPicker"),
        "l'Atelier doit proposer un sujet facultatif et une vue libre"
    );
    assert!(
        text.contains("atelier-create-bar"),
        "l'action de création doit rester visible dans une barre collante"
    );
    assert!(
        text.contains("onboarding_seen"),
        "le guide ne doit s'afficher qu'au premier lancement"
    );
}

#[test]
fn view_subject_is_editable_from_the_design_header() {
    let design = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes/design.rs");
    let text = source(&design);
    assert!(
        text.contains("set_diagram_subject") && text.contains("SubjectPicker"),
        "le sujet doit être modifiable depuis l'en-tête de la vue"
    );
}

#[test]
fn subject_picker_is_searchable_and_grouped() {
    let picker = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/design/subject_picker.rs");
    let text = source(&picker);
    for needle in ["role=\"combobox\"", "subject-group", "to_lowercase"] {
        assert!(
            text.contains(needle),
            "le sélecteur de sujet doit être recherchable et groupé : {needle}"
        );
    }
}

#[test]
fn object_pages_list_authored_views() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/pages.rs");
    let text = source(&pages);
    assert!(
        text.contains("views_for_subject") && text.contains("map.views.title"),
        "les fiches produit, capacité et value stream doivent lister leurs vues authored"
    );
}

#[test]
fn home_groups_by_business_unit() {
    let catalog = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/catalog.rs");
    let text = source(&catalog);
    assert!(
        text.contains("catalog-group") && text.contains("business_units"),
        "l'accueil doit grouper les produits par business unit"
    );
    assert!(
        text.contains("bu=") || text.contains("business_unit_ids"),
        "le filtre business unit doit être exposé"
    );
}

#[test]
fn home_has_a_permanent_create_entry_and_group_actions() {
    let catalog = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/catalog.rs");
    let text = source(&catalog);
    for needle in [
        "quick-create",
        "CreateKind::BusinessUnit",
        "catalog-group-actions",
        "Route::BusinessUnits",
        "business_unit=create_bu",
    ] {
        assert!(
            text.contains(needle),
            "l'accueil doit garder une création de business unit visible : {needle}"
        );
    }
}

#[test]
fn business_units_page_manages_the_full_lifecycle() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/business_units.rs");
    let text = source(&page);
    for needle in [
        "map_create_business_unit",
        "map_update_business_unit",
        "map_delete_business_unit",
        "map_merge_business_units",
        "map_set_product_business_unit",
        "field-error",
        "Business unit parente",
    ] {
        assert!(
            text.contains(needle),
            "la page business units doit couvrir le cycle de vie : {needle}"
        );
    }
}

#[test]
fn product_page_creates_and_detaches_business_unit() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/pages.rs");
    let text = source(&pages);
    for needle in [
        "BusinessUnitCreate",
        "Sans business unit",
        "map_set_product_business_unit",
    ] {
        assert!(
            text.contains(needle),
            "la fiche produit doit créer et détacher une business unit : {needle}"
        );
    }
}

#[test]
fn map_palette_opens_the_business_unit_form() {
    let palette = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/palette.rs");
    let text = source(&palette);
    assert!(
        text.contains("CreateKind::BusinessUnit") && text.contains("open.set(true)"),
        "la palette de la carte doit ouvrir le formulaire business unit"
    );
}

#[test]
fn home_route_is_overview_and_products_is_catalog() {
    let router = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/router.rs");
    let text = source(&router);
    assert!(
        text.contains("Route::Landscape"),
        "la route d'accueil doit exister pour le portail Vue d'ensemble (D-028/D-043)"
    );
    assert!(
        text.contains("Route::Products(ProductQuery::home())"),
        "la vue Produits doit rester servie sur #/products (alias Option B)"
    );
    assert!(
        text.contains("Route::Explore(ExplorerQuery::home())"),
        "l'Explorer doit être servi sur #/explore (Option B)"
    );
    assert!(
        text.contains("Route::Atelier"),
        "la route Atelier doit exister"
    );
}

#[test]
fn explorer_personal_views_are_local() {
    let prefs = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/prefs.rs");
    let text = source(&prefs);
    for needle in [
        "local_storage()",
        "archifier:explorer:favorites",
        "archifier:explorer:recents",
        "archifier:explorer:saved-views",
    ] {
        assert!(
            text.contains(needle),
            "les préférences de l'Explorer doivent rester locales : {needle}"
        );
    }
    assert!(
        !text.contains("Dataset"),
        "les préférences de l'Explorer ne doivent pas entrer dans le Dataset"
    );
}

#[test]
fn explorer_favorites_are_per_user() {
    let prefs = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/prefs.rs");
    let text = source(&prefs);
    assert!(
        text.contains("repo().current_user()"),
        "les favoris sont indexés par l'utilisateur courant"
    );
}

#[test]
fn shell_has_three_reading_destinations_and_distinct_scope_and_date() {
    let components = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components.rs");
    let text = source(&components);
    for needle in [
        "t(\"nav.overview\")",
        "t(\"nav.explorer\")",
        "t(\"nav.map\")",
        "t(\"nav.organization\")",
        "ScopeMenu app=app",
        "DateMenu app=app",
    ] {
        assert!(
            text.contains(needle),
            "la coquille doit exposer trois destinations et deux contrôles distincts : {needle}"
        );
    }
    assert!(
        !text.contains("class=\"top-link\""),
        "le doublon « Business units » du bandeau doit rester supprimé (D-043)"
    );
}

#[test]
fn map_nodes_can_be_moved_with_the_keyboard() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/page.rs");
    let text = source(&page);
    for needle in ["\"ArrowLeft\"", "move_anchor_quiet", "Maj + flèches"] {
        assert!(
            text.contains(needle),
            "la carte doit permettre le déplacement clavier persistant : {needle}"
        );
    }
    let commands = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/commands.rs");
    assert!(
        source(&commands).contains("pub fn move_anchor_quiet"),
        "le déplacement clavier doit passer par une commande de carte"
    );
}

#[test]
fn library_filters_and_shows_architecture_state() {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes/library.rs");
    let text = source(&library);
    for needle in [
        "architecture_state",
        "État d'architecture",
        "card.architecture_state.label()",
    ] {
        assert!(
            text.contains(needle),
            "la Bibliothèque doit filtrer et afficher l'état d'architecture : {needle}"
        );
    }
}

#[test]
fn geography_is_a_first_class_entity() {
    let sites = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/sites.rs");
    let text = source(&sites);
    for needle in [
        "map_create_site",
        "map_assign_business_unit_site",
        "Rattachement des business units",
        "Géographies",
    ] {
        assert!(
            text.contains(needle),
            "la géographie doit être une entité gérée : {needle}"
        );
    }
    let components = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components.rs");
    assert!(source(&components).contains("context_site"));
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/pages.rs");
    let pages = source(&pages);
    assert!(pages.contains("map_set_node_site"));
    assert!(pages.contains("Géographie du nœud"));
}

#[test]
fn every_authored_diagram_surface_exposes_type_filters() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for relative in ["src/canvas/mod.rs", "src/views/story.rs", "src/focus.rs"] {
        let text = source(&root.join(relative));
        for needle in ["DiagramTypeFilter", "hidden_types"] {
            assert!(
                text.contains(needle),
                "{relative} doit exposer les filtres de type des schémas : {needle}"
            );
        }
    }
}

#[test]
fn authored_view_carries_its_architecture_state() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes/design.rs");
    let text = source(&page);
    for needle in [
        "ArchitectureState",
        "design-state",
        "set_diagram_architecture_state",
        "design.architecture_state",
    ] {
        assert!(
            text.contains(needle),
            "l'Atelier doit porter l'état d'architecture sur la vue : {needle}"
        );
    }
}

#[test]
fn analysis_page_exposes_the_capability_heatmap() {
    let analysis = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes/analysis.rs");
    let text = source(&analysis);
    for needle in [
        "capability_heatmap(",
        "capability_heatmap_section",
        "Couverture capacitaire",
        "Value stream de lecture",
        "analysis-capability-map",
    ] {
        assert!(
            text.contains(needle),
            "l'espace Analyse doit exposer la heatmap : {needle}"
        );
    }

    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/pages.rs");
    let pages_text = source(&pages);
    for needle in [
        "Analyser la couverture",
        "Analyser la capability map",
        "capability-heatmap-compact",
    ] {
        assert!(
            pages_text.contains(needle),
            "les fiches de lecture doivent renvoyer vers l'analyse : {needle}"
        );
    }
}

#[test]
fn overview_opens_on_value_streams() {
    let landscape = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/landscape.rs");
    let text = source(&landscape);
    assert!(
        text.contains("RwSignal::new(LandscapeView::ValueStreams)"),
        "le portail Vue d'ensemble doit s'ouvrir sur les value streams (D-045)"
    );
    assert!(
        text.contains("Le value stream est l'entrée métier"),
        "le portail doit expliquer la priorité métier du value stream (D-045)"
    );
}

#[test]
fn map_aggregates_crowded_levels_with_drilldown() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/page.rs");
    let text = source(&page);
    for needle in ["aggregate_count", "Agrégat de", "Ouvrir le périmètre"] {
        assert!(
            text.contains(needle),
            "la carte doit rendre les agrégats MAP-011 : {needle}"
        );
    }
}

#[test]
fn map_finishes_interface_and_group_controls() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/page.rs");
    let text = source(&page);
    for needle in [
        "\"Niveau d'interface\"",
        "\"Type d'interface\"",
        "\"Exposition\"",
        "Inclure les objets externes",
        "Risque : critique et élevé",
        "map-group-list",
        "map-group-resize",
        "resize_group",
        "reset_group_size",
        "rename_group",
        "delete_group",
    ] {
        assert!(
            text.contains(needle),
            "la carte doit exposer le contrôle : {needle}"
        );
    }
}

#[test]
fn map_supports_lasso_grouping() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/page.rs");
    let text = source(&page);
    for needle in ["map-lasso", "map-group-panel", "create_group", "Lasso"] {
        assert!(
            text.contains(needle),
            "la carte doit permettre le lasso et le groupement : {needle}"
        );
    }
    let commands = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/commands.rs");
    assert!(
        source(&commands).contains("pub fn create_group"),
        "le groupement doit passer par une commande de carte"
    );
}

#[test]
fn map_superposes_lenses() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/page.rs");
    let text = source(&page);
    for needle in [
        "map-lens-toggles",
        "overlay_marks",
        "overlay_legends",
        "\"principale\"",
        "unavailable_reason",
    ] {
        assert!(
            text.contains(needle),
            "la carte doit superposer les lentilles : {needle}"
        );
    }
}

#[test]
fn map_surfaces_the_crowded_level_warning() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/page.rs");
    let text = source(&page);
    for needle in ["MAP-ERR-003", "map-crowded", "Trop de nœuds visibles"] {
        assert!(
            text.contains(needle),
            "la carte doit demander un filtre au-delà du seuil : {needle}"
        );
    }
}

#[test]
fn map_inspector_exposes_impact_analysis() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/map/page.rs");
    let text = source(&page);
    for needle in [
        "impact_of(",
        "\"Analyse d'impact\"",
        "Impact au",
        "map-impact-path",
        "path_labels",
    ] {
        assert!(
            text.contains(needle),
            "l'inspecteur de carte doit exposer l'analyse d'impact : {needle}"
        );
    }
}

#[test]
fn map_layout_writes_go_through_map_commands() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in rust_files(&src) {
        if file.ends_with("map/commands.rs") {
            continue;
        }
        let text = source(&file);
        assert!(
            !text.contains(".map_set_anchor(") && !text.contains(".map_clear_anchor("),
            "{} writes a map anchor outside map/commands.rs",
            file.display()
        );
    }
}
