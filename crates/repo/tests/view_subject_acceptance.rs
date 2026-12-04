//! D-026 — la vue a un sujet facultatif, jamais un périmètre obligatoire.

use archifier_core::{ArchitectureState, DiagramNotation, ObjectId};
use archifier_repo::map::{NewProduct, NewTeam};
use archifier_repo::{MemoryStore, Repository, FREE_VIEW_DOMAIN_NAME, FREE_VIEW_DOMAIN_SLUG};
use std::rc::Rc;

const NOW: u64 = 1_765_000_000_000;

fn repo() -> Repository {
    Repository::new(Rc::new(MemoryStore::new()), NOW, 42)
}

fn make_product(repo: &Repository, name: &str) -> ObjectId {
    let team = repo
        .map_create_team(NewTeam {
            name: format!("Équipe {name}"),
            ..Default::default()
        })
        .unwrap();
    repo.map_create_product(NewProduct {
        name: name.into(),
        accountable_team_id: Some(team),
        ..Default::default()
    })
    .unwrap()
}

#[test]
fn free_view_creates_one_internal_workspace_without_asking() {
    let repo = repo();
    assert!(repo.domains().is_empty(), "aucun domaine au départ");

    let first = repo.ensure_free_view_domain().unwrap();
    let second = repo.ensure_free_view_domain().unwrap();

    assert_eq!(first, second, "l'espace Vues libres est réutilisé");
    let domains = repo.domains();
    assert_eq!(domains.len(), 1);
    assert_eq!(domains[0].name, FREE_VIEW_DOMAIN_NAME);
    assert_eq!(domains[0].slug, FREE_VIEW_DOMAIN_SLUG);
}

#[test]
fn view_without_subject_is_a_free_view() {
    let repo = repo();
    let domain = repo.ensure_free_view_domain().unwrap();
    let view = repo
        .create_diagram_with_subject(
            domain,
            "Contexte — Vue libre",
            DiagramNotation::Archimate,
            None,
        )
        .unwrap();

    let detail = repo.diagram_detail(view).unwrap();
    assert_eq!(detail.diagram.subject_id, None);
    assert_eq!(detail.domain_name, FREE_VIEW_DOMAIN_NAME);
}

#[test]
fn view_subject_is_persisted_and_can_be_changed() {
    let repo = repo();
    let product = make_product(&repo, "Paiements");
    let domain = repo.ensure_free_view_domain().unwrap();
    let view = repo
        .create_diagram_with_subject(
            domain,
            "Applicatif — Produit · Paiements",
            DiagramNotation::Archimate,
            Some(product),
        )
        .unwrap();

    let detail = repo.diagram_detail(view).unwrap();
    assert_eq!(detail.diagram.subject_id, Some(product));
    assert_eq!(
        repo.map_data().object_label(product).unwrap().1,
        "Paiements"
    );

    repo.set_diagram_subject(view, None).unwrap();
    assert_eq!(repo.diagram_detail(view).unwrap().diagram.subject_id, None);
}

#[test]
fn architecture_state_is_persisted_on_the_view_not_on_products() {
    let repo = repo();
    let product = make_product(&repo, "Paiements");
    let domain = repo.ensure_free_view_domain().unwrap();
    let view = repo
        .create_diagram_with_subject(
            domain,
            "Cible — Paiements",
            DiagramNotation::Archimate,
            Some(product),
        )
        .unwrap();
    assert_eq!(
        repo.diagram_detail(view)
            .unwrap()
            .diagram
            .architecture_state,
        ArchitectureState::AsIs
    );

    repo.set_diagram_architecture_state(view, ArchitectureState::ToBe)
        .unwrap();
    assert_eq!(
        repo.diagram_detail(view)
            .unwrap()
            .diagram
            .architecture_state,
        ArchitectureState::ToBe
    );
    assert_eq!(
        repo.map_data().product(product).unwrap().revision,
        1,
        "l'état d'architecture ne touche pas le produit"
    );
}

#[test]
fn unknown_subject_is_rejected() {
    let repo = repo();
    let domain = repo.ensure_free_view_domain().unwrap();
    let error = repo
        .create_diagram_with_subject(
            domain,
            "Vue orpheline",
            DiagramNotation::Archimate,
            Some(ObjectId::from_parts(9, 9)),
        )
        .unwrap_err();
    assert_eq!(error.code, "OBJ-004");
}

#[test]
fn view_card_exposes_the_subject_not_the_internal_workspace() {
    let repo = repo();
    let product = make_product(&repo, "Sinistre");
    let domain = repo.ensure_free_view_domain().unwrap();
    let view = repo
        .create_diagram_with_subject(
            domain,
            "Applicatif — Produit · Sinistre",
            DiagramNotation::Archimate,
            Some(product),
        )
        .unwrap();

    let cards = repo.view_cards(&Default::default());
    let card = cards.iter().find(|card| card.id == view).unwrap();
    assert_eq!(card.subject_id, Some(product));
    assert_eq!(card.subject_name.as_deref(), Some("Sinistre"));
    assert_eq!(card.domain_name, FREE_VIEW_DOMAIN_NAME);
}

#[test]
fn authored_views_are_listed_for_their_subject() {
    let repo = repo();
    let product = make_product(&repo, "Paiements");
    let other = make_product(&repo, "Facturation");
    let domain = repo.ensure_free_view_domain().unwrap();
    let view = repo
        .create_diagram_with_subject(
            domain,
            "Paysage applicatif — Produit · Paiements",
            DiagramNotation::Archimate,
            Some(product),
        )
        .unwrap();
    repo.create_diagram_with_subject(
        domain,
        "Contexte — Vue libre",
        DiagramNotation::Archimate,
        None,
    )
    .unwrap();

    let views = repo.views_for_subject(product);
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, view);
    assert!(repo.views_for_subject(other).is_empty());
}
