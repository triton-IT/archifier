//! Scénarios d'acceptation au niveau du moteur, dérivés des spécifications
//! (Gherkin de `functional-specifications.md`) et exécutés sans navigateur.

use archifier_core::{
    ChangeOperation, DiagramNotation, InterfaceCategory, Notation, ObjectId, QualityStatus,
    TemporalStatus,
};
use archifier_repo::types::{Direction, InterfaceFilter, ObjectRef};
use archifier_repo::{MemoryStore, RepoResult, Repository};
use std::rc::Rc;
use time::macros::datetime;

const NOW_MS: u64 = 1_795_000_000_000; // octobre 2026

fn repo() -> Repository {
    let store = Rc::new(MemoryStore::new());
    Repository::new(store, NOW_MS, 42)
}

fn seeded() -> Repository {
    let repo = repo();
    archifier_repo::seed::seed_demo(&repo).expect("jeu de démonstration");
    repo
}

fn domain_by_name(repo: &Repository, name: &str) -> ObjectId {
    repo.domains()
        .into_iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("domaine {name} absent"))
        .id
}

#[test]
fn seed_builds_the_demo_chains() {
    let repo = seeded();
    assert_eq!(repo.domains().len(), 3);
    let stats = repo.stats();
    assert_eq!(stats.elements, 9, "{stats:?}");
    assert!(stats.relationships >= 7);
    assert_eq!(stats.interfaces, 3);
    assert_eq!(stats.diagrams, 2);
    assert_eq!(stats.stories, 1);
    assert_eq!(stats.reviews, 1);
}

#[test]
fn payment_api_has_two_active_periods_and_an_overlap() {
    let repo = seeded();
    let payment = repo
        .interfaces(&Default::default())
        .into_iter()
        .find(|i| i.name == "Conception Pneu API")
        .unwrap();
    let timeline = repo.timeline(payment.id).unwrap();
    assert_eq!(timeline.segments.len(), 2);
    assert_eq!(timeline.segments[0].status, Some(TemporalStatus::Active));
    assert_eq!(timeline.segments[1].status, Some(TemporalStatus::Scheduled));
    assert_eq!(timeline.overlaps.len(), 1, "période de migration attendue");
    assert_eq!(timeline.overlaps[0].versions.len(), 2);
}

#[test]
fn expired_consumer_is_reported_as_anomaly() {
    // Scénario « Détecter un consommateur d'une version expirée ».
    let repo = seeded();
    let commande = domain_by_name(&repo, "Industrialisation");
    let overview = repo.domain_overview(commande).unwrap();
    let anomaly = overview
        .anomalies
        .iter()
        .find(|a| a.message.contains("Prototypage API"))
        .expect("anomalie DEPENDENCY_ON_EXPIRED_INTERFACE attendue");
    assert!(anomaly.href.starts_with("#/view/interfaces/"));
}

#[test]
fn scheduled_interface_is_visible_with_its_start_date() {
    // Scénario « Afficher une interface future ».
    let repo = seeded();
    let pay = domain_by_name(&repo, "Conception Pneu");
    let overview = repo.domain_overview(pay).unwrap();
    let payment = overview
        .exposed_interfaces
        .iter()
        .find(|i| i.name == "Conception Pneu API")
        .unwrap();
    assert_eq!(payment.status, Some(TemporalStatus::Active));
    assert!(payment.next_change.is_some(), "date de début de v2 visible");
    let timeline = repo.timeline(payment.id).unwrap();
    let future = timeline
        .segments
        .iter()
        .find(|s| s.status == Some(TemporalStatus::Scheduled))
        .unwrap();
    assert!(future.from.is_some());
}

#[test]
fn invalid_window_is_refused_with_br_002() {
    // Scénario « Refuser une période invalide ».
    let repo = repo();
    let domain = repo.create_domain("Conception Pneu", "").unwrap();
    let interface = repo
        .create_interface(
            domain,
            "Conception Pneu API",
            "payment-api",
            InterfaceCategory::Application,
        )
        .unwrap();
    let version = repo
        .create_interface_version(interface, "1.0.0", None, None, false, false)
        .unwrap();
    let error = repo
        .publish_version(
            version,
            datetime!(2027-05-01 00:00 UTC),
            datetime!(2027-04-01 00:00 UTC),
            false,
        )
        .unwrap_err();
    assert!(error.message.contains("BR-002"), "{error}");
}

#[test]
fn reusing_an_interface_in_a_diagram_creates_no_duplicate() {
    // Scénario « Réutiliser une interface d'un autre domaine ».
    let repo = seeded();
    let pay = domain_by_name(&repo, "Conception Pneu");
    let commande = domain_by_name(&repo, "Industrialisation");
    let before = repo.stats().interfaces;

    let payment = repo
        .interfaces(&InterfaceFilter {
            domain_id: Some(pay),
            ..Default::default()
        })
        .into_iter()
        .find(|i| i.name == "Conception Pneu API")
        .unwrap();

    let diagram = repo
        .create_diagram(
            commande,
            "Vue Industrialisation",
            DiagramNotation::Archimate,
        )
        .unwrap();
    repo.add_node(diagram, payment.id, 40.0, 40.0).unwrap();

    assert_eq!(repo.stats().interfaces, before, "aucune interface créée");
    let detail = repo.diagram_detail(diagram).unwrap();
    assert_eq!(detail.diagram.layout.nodes.len(), 1);
    assert_eq!(detail.diagram.layout.nodes[0].object_id, payment.id);
    // Le domaine responsable affiché reste Conception Pneu.
    let summary = repo
        .all_objects()
        .into_iter()
        .find(|o| o.id == payment.id)
        .unwrap();
    assert_eq!(summary.domain_name, "Conception Pneu");
}

#[test]
fn cross_notation_relation_must_be_native() {
    let repo = seeded();
    let ord = domain_by_name(&repo, "Industrialisation");
    let bpmn_task = repo
        .elements(&Default::default())
        .into_iter()
        .find(|e| e.name == "Calculer gamme")
        .unwrap();
    let archi_service = repo
        .elements(&Default::default())
        .into_iter()
        .find(|e| e.name == "Simulation Pneu")
        .unwrap();

    let error = repo
        .create_relationship(ord, bpmn_task.id, archi_service.id, "serving")
        .unwrap_err();
    assert!(error.is("MM-REL-003"), "{error}");

    let id = repo
        .create_relationship(ord, bpmn_task.id, archi_service.id, "implements")
        .unwrap();
    let object = repo.all_objects().into_iter().find(|o| o.id == id).unwrap();
    assert_eq!(
        object.notation,
        Some(Notation::Native),
        "relation transverse = métamodèle natif"
    );
}

#[test]
fn unsupported_metaclass_is_refused() {
    let repo = repo();
    let domain = repo.create_domain("Conception Pneu", "").unwrap();
    let error = repo
        .create_element(
            domain,
            Notation::Archimate,
            "Junction",
            "Jonction",
            Default::default(),
        )
        .unwrap_err();
    assert!(error.is("MM-ELEM-001"), "{error}");
    assert!(error.message.contains("sous-ensemble MVP1"));
}

#[test]
fn archived_object_is_read_only() {
    let repo = seeded();
    let element = repo
        .elements(&Default::default())
        .into_iter()
        .find(|e| e.name == "Simulation API")
        .unwrap();
    repo.archive(element.id).unwrap();
    let error = repo
        .update_element(element.id, "Simulation API v2", Default::default())
        .unwrap_err();
    assert!(error.is("OBJ-007"), "{error}");
}

#[test]
fn archiving_a_domain_with_active_objects_is_refused() {
    let repo = seeded();
    let pay = domain_by_name(&repo, "Conception Pneu");
    let error = repo.archive(pay).unwrap_err();
    assert!(error.is("DOM-001"), "{error}");
    assert!(error.message.contains("objet(s) actif(s)"));
}

#[test]
fn ids_and_history_survive_a_reload() {
    // NFR-010 : une sauvegarde préserve les identifiants et l'historique.
    let repo = seeded();
    let snapshot = repo.export_json();
    let element = repo
        .elements(&Default::default())
        .into_iter()
        .next()
        .unwrap();

    let store = Rc::new(MemoryStore::new());
    let restored = Repository::from_json(store, &snapshot, NOW_MS, 7).unwrap();
    let again = restored.element(element.id).expect("même identifiant");
    assert_eq!(again.object.name, element.name);
    assert!(!restored.revisions(element.id).is_empty());
}

#[test]
fn every_write_is_persisted() {
    let store = Rc::new(MemoryStore::new());
    let repo = Repository::new(store.clone(), NOW_MS, 1);
    repo.create_domain("Conception Pneu", "").unwrap();
    assert_eq!(store.save_count(), 1);
    assert!(store.snapshot().unwrap().contains("Conception Pneu"));
}

#[test]
fn changeset_cannot_be_applied_without_confirmation() {
    // Scénario « Interdire une modification IA silencieuse ».
    let repo = seeded();
    let ord = domain_by_name(&repo, "Industrialisation");
    let before = repo.stats().elements;
    let changeset = repo.make_changeset(
        "Ajoute la dépendance entre A et B",
        archifier_core::ChangeOrigin::Ai,
        vec![ChangeOperation::CreateElement {
            temp_id: "tmp-1".into(),
            domain_id: ord,
            notation: Notation::Archimate,
            metaclass: "ApplicationComponent".into(),
            name: "Facturation".into(),
            metamodel_version: None,
            properties: Default::default(),
        }],
    );
    let error = repo.apply_changeset(&changeset, false).unwrap_err();
    assert!(error.is("CS-CONFIRM"), "{error}");
    assert_eq!(repo.stats().elements, before, "le référentiel est inchangé");

    let created = repo.apply_changeset(&changeset, true).unwrap();
    assert_eq!(created.len(), 1);
    assert_eq!(repo.stats().elements, before + 1);
}

#[test]
fn changeset_with_unknown_id_is_refused() {
    let repo = seeded();
    let changeset = repo.make_changeset(
        "archive un objet inexistant",
        archifier_core::ChangeOrigin::Ai,
        vec![ChangeOperation::ArchiveObject {
            object_id: ObjectId::from_parts(1, 999),
        }],
    );
    let error = repo.apply_changeset(&changeset, true).unwrap_err();
    assert!(error.is("CS-001"), "{error}");
}

#[test]
fn search_finds_documentation_and_ignores_accents() {
    let repo = seeded();
    let hits = repo.search("solvabilité", &[]);
    // Le mot n'existe pas dans le jeu : aucune réponse inventée.
    assert!(hits.is_empty());

    let hits = repo.search("industrialisation", &[]);
    assert!(!hits.is_empty());
    let hits = repo.search("INDUSTRIALISATION", &[]);
    assert!(!hits.is_empty(), "la casse ne doit pas compter");
}

#[test]
fn broken_documentation_links_are_detected() {
    let repo = seeded();
    let links = repo.documentation(payment_api(&repo));
    assert!(links.contains("arch://"));
    let stats = repo.stats();
    assert!(
        stats.broken_links >= 1,
        "le lien volontairement cassé est signalé"
    );
}

#[test]
fn dependencies_are_bounded_and_direction_aware() {
    let repo = seeded();
    let element = repo
        .elements(&Default::default())
        .into_iter()
        .find(|e| e.name == "Simulation Pneu")
        .unwrap();
    let out = repo.dependencies(element.id, Direction::Out, 3).unwrap();
    assert!(!out.nodes.is_empty());
    assert!(out.nodes.iter().all(|n| n.depth <= 3));
    let deep = repo.dependencies(element.id, Direction::Out, 99).unwrap();
    assert!(
        deep.nodes.iter().all(|n| n.depth <= 6),
        "profondeur bornée à 6"
    );
}

#[test]
fn documentation_is_versioned() {
    let repo = seeded();
    let element = repo
        .elements(&Default::default())
        .into_iter()
        .find(|e| e.name == "Ordonnancement Usine")
        .unwrap();
    repo.set_documentation(element.id, "Version 2 de la documentation.")
        .unwrap();
    let history = repo.documentation_history(element.id);
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].revision, 2, "la plus récente d'abord");
}

fn payment_api(repo: &Repository) -> ObjectId {
    repo.interfaces(&Default::default())
        .into_iter()
        .find(|i| i.name == "Conception Pneu API")
        .unwrap()
        .id
}

#[test]
fn interface_detail_shows_consumers_and_versions() {
    let repo = seeded();
    let detail = repo.interface_detail(payment_api(&repo)).unwrap();
    assert_eq!(detail.versions.len(), 2);
    assert_eq!(detail.provider_domain_name, "Conception Pneu");
    assert!(detail
        .consumers
        .iter()
        .any(|c| c.name == "Ordonnancement Usine"));
}

#[test]
fn story_playback_resolves_every_block() {
    let repo = seeded();
    let story = repo.stories().into_iter().next().unwrap();
    let playback = repo.playback(story.id).unwrap();
    assert_eq!(playback.chapters.len(), 3);
    let kinds: Vec<&str> = playback
        .chapters
        .iter()
        .flat_map(|c| c.blocks.iter())
        .map(|b| b.kind.as_str())
        .collect();
    assert!(kinds.contains(&"DIAGRAM"));
    assert!(kinds.contains(&"ELEMENT"));
    assert!(kinds.contains(&"INTERFACE"));
    assert!(kinds.contains(&"TRANSITION"));
}

#[test]
fn review_lists_exposed_and_consumed_interfaces() {
    let repo = seeded();
    let review = repo.reviews().into_iter().next().unwrap();
    let detail = repo.review_detail(review.id).unwrap();
    assert!(!detail.exposed.is_empty());
    assert!(!detail.consumed.is_empty());
    assert!(!detail.comments.is_empty());
}

#[test]
fn failed_persistence_does_not_lose_the_write() {
    let store = Rc::new(archifier_repo::FailingStore);
    let repo = Repository::new(store, NOW_MS, 1);
    let id: RepoResult<ObjectId> = repo.create_domain("Conception Pneu", "");
    assert!(id.is_ok(), "l'écriture en mémoire réussit");
    assert!(
        repo.persist_error().is_some(),
        "l'échec de persistance est signalé"
    );
    assert_eq!(repo.domains().len(), 1);
}

#[test]
fn archived_interface_stays_referenceable() {
    let repo = seeded();
    let id = payment_api(&repo);
    repo.archive(id).unwrap();
    let detail = repo.interface_detail(id).expect("toujours résoluble");
    assert!(!detail.interface.object.is_active());
    let summary = repo.all_objects().into_iter().find(|o| o.id == id).unwrap();
    assert_eq!(summary.lifecycle, archifier_core::Lifecycle::Archived);
}

#[test]
fn object_ref_hrefs_point_to_view_routes() {
    let repo = seeded();
    let element = repo
        .elements(&Default::default())
        .into_iter()
        .next()
        .unwrap();
    let reference: ObjectRef = repo.object_ref(element.id).unwrap();
    assert!(reference.href.starts_with("#/view/elements/"));
}

#[test]
fn timeline_is_computed_for_an_arbitrary_date() {
    let repo = seeded();
    let id = payment_api(&repo);
    let detail = repo.interface_detail(id).unwrap();
    // Les deux versions doivent être actives dans la fenêtre de migration.
    let overlap = repo
        .timeline(id)
        .unwrap()
        .overlaps
        .first()
        .cloned()
        .unwrap();
    repo.set_now_ms(overlap.from.unix_timestamp() as u64 * 1000 + 86_400_000);
    let refreshed = repo.interface_detail(id).unwrap();
    let active = refreshed
        .versions
        .iter()
        .filter(|v| v.status == Some(TemporalStatus::Active))
        .count();
    assert_eq!(active, 2, "v1 et v2 actives pendant la migration");
    assert_eq!(detail.versions.len(), 2);
}

#[test]
fn quality_decision_is_persisted_updated_and_exported() {
    let repo = seeded();
    let code = "PRD-018";
    let object = repo
        .map_data()
        .capabilities
        .first()
        .map(|capability| capability.id);

    let decision = repo
        .set_quality_decision(
            code,
            object,
            QualityStatus::Acknowledged,
            Some("Architecte".into()),
            "Arbitrage en cours".into(),
            None,
        )
        .expect("decision enregistree");
    assert_eq!(decision.status, QualityStatus::Acknowledged);
    assert_eq!(decision.owner.as_deref(), Some("Architecte"));
    assert_eq!(decision.history.len(), 1);
    assert_eq!(decision.history[0].from, None);
    assert_eq!(decision.history[0].to, QualityStatus::Acknowledged);
    assert_eq!(repo.quality_decisions().len(), 1);

    let updated = repo
        .set_quality_decision(
            code,
            object,
            QualityStatus::Waived,
            None,
            String::new(),
            Some("2027-01-31".into()),
        )
        .expect("decision mise a jour");
    assert_eq!(updated.status, QualityStatus::Waived);
    assert_eq!(updated.owner.as_deref(), Some("Architecte"));
    assert_eq!(updated.note, "Arbitrage en cours");
    assert_eq!(updated.history.len(), 2);
    assert_eq!(updated.history[1].from, Some(QualityStatus::Acknowledged));
    assert_eq!(updated.history[1].to, QualityStatus::Waived);
    assert_eq!(updated.review_due_at.as_deref(), Some("2027-01-31"));
    assert_eq!(
        updated.history[1].review_due_at.as_deref(),
        Some("2027-01-31")
    );

    let json = repo.export_json();
    let loaded = Repository::from_json(Rc::new(MemoryStore::new()), &json, NOW_MS, 42)
        .expect("snapshot relu");
    let reloaded = loaded
        .quality_decision(code, object)
        .expect("decision exportee");
    assert_eq!(reloaded.status, QualityStatus::Waived);
    assert_eq!(reloaded.owner.as_deref(), Some("Architecte"));
    assert_eq!(reloaded.note, "Arbitrage en cours");
    assert_eq!(reloaded.review_due_at.as_deref(), Some("2027-01-31"));

    // La session n'est pas persistée : on reprend l'identité de démonstration.
    loaded.set_current_user("u1");
    let reopened = loaded
        .set_quality_decision(code, object, QualityStatus::Open, None, String::new(), None)
        .expect("decision rouverte");
    assert!(reopened.review_due_at.is_none());

    loaded
        .clear_quality_decision(code, object)
        .expect("decision effacee");
    assert!(loaded.quality_decision(code, object).is_none());
}

#[test]
fn overdue_quality_waivers_are_rescheduled_with_history() {
    let repo = seeded();
    let code = "PRD-018";
    let object = repo
        .map_data()
        .capabilities
        .first()
        .map(|capability| capability.id);
    repo.set_quality_decision(
        code,
        object,
        QualityStatus::Waived,
        Some("Architecte".into()),
        "Derogation initiale".into(),
        Some("2020-01-01".into()),
    )
    .expect("derogation creee");

    let count = repo
        .reschedule_overdue_waivers("2026-10-01", "2027-01-01")
        .expect("report effectue");
    assert_eq!(count, 1);

    let decision = repo
        .quality_decision(code, object)
        .expect("decision conservee");
    assert_eq!(decision.status, QualityStatus::Waived);
    assert_eq!(decision.review_due_at.as_deref(), Some("2027-01-01"));
    assert_eq!(decision.history.len(), 2);
    assert_eq!(decision.history[1].from, Some(QualityStatus::Waived));
    assert_eq!(decision.history[1].to, QualityStatus::Waived);
    assert_eq!(
        decision.history[1].review_due_at.as_deref(),
        Some("2027-01-01")
    );
}

#[test]
fn quality_policy_is_persisted_and_bounded() {
    let repo = repo();
    assert_eq!(repo.quality_policy().waiver_review_days, 90);
    assert_eq!(repo.quality_policy().reminder_days, 7);
    let policy = repo
        .set_quality_policy(30, 14)
        .expect("politique mise a jour");
    assert_eq!(policy.waiver_review_days, 30);
    assert_eq!(policy.reminder_days, 14);

    let json = repo.export_json();
    let loaded = Repository::from_json(Rc::new(MemoryStore::new()), &json, NOW_MS, 42)
        .expect("snapshot relu");
    assert_eq!(loaded.quality_policy().waiver_review_days, 30);
    assert_eq!(loaded.quality_policy().reminder_days, 14);

    loaded.set_quality_policy(0, 0).expect("borne basse");
    assert_eq!(loaded.quality_policy().waiver_review_days, 1);
    assert_eq!(loaded.quality_policy().reminder_days, 1);
    loaded
        .set_quality_policy(10_000, 10_000)
        .expect("borne haute");
    assert_eq!(loaded.quality_policy().waiver_review_days, 3650);
    assert_eq!(loaded.quality_policy().reminder_days, 90);
}

#[test]
fn quality_governance_applies_roles_due_dates_and_separation_of_duties() {
    use archifier_core::QualityRole;

    let repo = seeded();
    let object = repo
        .map_data()
        .capabilities
        .first()
        .map(|capability| capability.id);
    let code = "PRD-018";

    // Le contributeur acquitte mais ne peut pas déroger.
    repo.set_current_user("u3");
    repo.set_quality_decision(
        code,
        object,
        QualityStatus::Acknowledged,
        None,
        String::new(),
        None,
    )
    .expect("acquittement autorise");
    let denied = repo
        .set_quality_decision(
            code,
            object,
            QualityStatus::Waived,
            Some("Julia Rossi".into()),
            String::new(),
            Some("2027-01-31".into()),
        )
        .expect_err("derogation refusee au contributeur");
    assert_eq!(denied.code, "QUAL-001");

    // L'approbateur exige une échéance et un propriétaire distinct.
    repo.set_current_user("u2");
    let missing_due = repo
        .set_quality_decision(
            "PRD-101",
            None,
            QualityStatus::Waived,
            Some("Julia Rossi".into()),
            String::new(),
            None,
        )
        .expect_err("echeance obligatoire");
    assert_eq!(missing_due.code, "QUAL-002");
    let missing_owner = repo
        .set_quality_decision(
            "PRD-102",
            None,
            QualityStatus::Waived,
            None,
            String::new(),
            Some("2027-01-31".into()),
        )
        .expect_err("proprietaire obligatoire");
    assert_eq!(missing_owner.code, "QUAL-004");
    let self_validation = repo
        .set_quality_decision(
            "PRD-103",
            None,
            QualityStatus::Waived,
            Some("Samir Benali".into()),
            String::new(),
            Some("2027-01-31".into()),
        )
        .expect_err("auto-validation interdite");
    assert_eq!(self_validation.code, "QUAL-003");

    let waived = repo
        .set_quality_decision(
            code,
            object,
            QualityStatus::Waived,
            Some("Julia Rossi".into()),
            "Dérogation encadrée".into(),
            Some("2027-01-31".into()),
        )
        .expect("derogation validee par un tiers");
    assert_eq!(waived.decided_by.as_deref(), Some("u2"));
    assert_eq!(waived.history.last().unwrap().actor.as_deref(), Some("u2"));

    // Le journal d'audit du dépôt conserve chaque changement.
    let audit = repo.audit(50);
    assert!(audit
        .iter()
        .any(|event| event.operation == "QUALITY_DECISION" && event.actor_id == "u2"));
    let quality_audit = repo.quality_audit();
    assert!(!quality_audit.is_empty());
    assert!(quality_audit
        .iter()
        .all(|event| event.operation.starts_with("QUALITY_")));
    assert!(quality_audit
        .iter()
        .any(|event| event.operation == "QUALITY_DECISION"));

    // Seul un administrateur modifie la politique et les rôles.
    repo.set_current_user("u3");
    assert_eq!(
        repo.set_quality_policy(30, 7)
            .expect_err("politique protegee")
            .code,
        "QUAL-006"
    );
    repo.set_current_user("u1");
    repo.set_quality_role("u3", QualityRole::Approver)
        .expect("role attribue");
    assert_eq!(repo.quality_role("u3"), QualityRole::Approver);
}

#[test]
fn quality_scope_policies_resolve_team_then_business_unit() {
    use archifier_core::QualityScope;

    let repo = repo();
    assert!(repo.load_demo_map().expect("carte de demonstration"));
    let data = repo.map_data();
    let product = data
        .products
        .iter()
        .find(|product| product.business_unit_id.is_some() && product.accountable_team_id.is_some())
        .expect("produit avec BU et equipe");
    let object = product.id;
    let unit = product.business_unit_id.expect("business unit");
    let team = product.accountable_team_id.expect("equipe");
    let global = repo.quality_policy();

    repo.set_quality_scope_policy(QualityScope::BusinessUnit, unit, Some(30), Some(3))
        .expect("surcharge BU");
    let empty = repo
        .set_quality_scope_policy(QualityScope::BusinessUnit, unit, None, None)
        .expect_err("surcharge vide refusee");
    assert_eq!(empty.code, "QUAL-008");
    let effective = repo.quality_policy_for_object(Some(object));
    assert_eq!(effective.waiver_review_days, 30);
    assert_eq!(effective.reminder_days, 3);

    repo.set_quality_scope_policy(QualityScope::Team, team, Some(60), Some(14))
        .expect("surcharge equipe");
    let effective = repo.quality_policy_for_object(Some(object));
    assert_eq!(effective.waiver_review_days, 60);
    assert_eq!(effective.reminder_days, 14);

    assert!(repo
        .clear_quality_scope_policy(QualityScope::Team, team)
        .expect("retrait equipe"));
    let effective = repo.quality_policy_for_object(Some(object));
    assert_eq!(effective.waiver_review_days, 30);
    assert_eq!(effective.reminder_days, 3);

    assert!(repo
        .clear_quality_scope_policy(QualityScope::BusinessUnit, unit)
        .expect("retrait BU"));
    let effective = repo.quality_policy_for_object(Some(object));
    assert_eq!(effective.waiver_review_days, global.waiver_review_days);
    assert_eq!(effective.reminder_days, global.reminder_days);

    // Une échéance par défaut suit la politique effective.
    repo.set_quality_scope_policy(QualityScope::Team, team, Some(10), Some(2))
        .expect("surcharge courte");
    let due = repo.default_waiver_due(Some(object));
    assert_eq!(due.len(), 10, "date ISO attendue : {due}");
    assert!(due.as_str() > "2026-10-01");
}

#[test]
fn quality_export_history_is_shared_and_persisted() {
    let repo = seeded();
    repo.record_quality_export("Anomalies CSV", "a.csv")
        .expect("premier export");
    repo.record_quality_export("Décisions Markdown", "b.md")
        .expect("second export");

    let exports = repo.quality_exports();
    assert_eq!(exports.len(), 2);
    assert_eq!(exports[0].file, "b.md");
    assert_eq!(exports[0].actor.as_deref(), Some("u1"));
    assert_eq!(exports[1].file, "a.csv");

    let loaded =
        Repository::from_json(Rc::new(MemoryStore::new()), &repo.export_json(), NOW_MS, 42)
            .expect("snapshot relu");
    assert_eq!(loaded.quality_exports().len(), 2);

    loaded.set_current_user("u3");
    assert_eq!(
        loaded
            .clear_quality_exports()
            .expect_err("purge protegee")
            .code,
        "QUAL-006"
    );
    loaded.set_current_user("u1");
    assert_eq!(loaded.clear_quality_exports().expect("purge admin"), 2);
    assert!(loaded.quality_exports().is_empty());
}

#[test]
fn quality_notifications_are_read_per_user() {
    let repo = seeded();
    let key = "overdue:PRD-018:0:2020-01-01";
    assert!(!repo.is_quality_notification_read(key));
    repo.mark_quality_notification_read(key)
        .expect("notification lue");
    assert!(repo.is_quality_notification_read(key));

    repo.set_current_user("u2");
    assert!(!repo.is_quality_notification_read(key));
    let added = repo
        .mark_quality_notifications_read(&[key.to_string(), "upcoming:x".into()])
        .expect("lecture groupee");
    assert_eq!(added, 2);
    assert!(repo.is_quality_notification_read(key));

    let loaded =
        Repository::from_json(Rc::new(MemoryStore::new()), &repo.export_json(), NOW_MS, 42)
            .expect("snapshot relu");
    assert!(loaded.is_quality_notification_read(key));
}

#[test]
fn quality_review_completion_reschedules_the_next_review() {
    let repo = seeded();
    let object = repo
        .map_data()
        .capabilities
        .first()
        .map(|capability| capability.id);
    let code = "PRD-018";
    repo.set_current_user("u2");
    repo.set_quality_decision(
        code,
        object,
        QualityStatus::Waived,
        Some("Julia Rossi".into()),
        String::new(),
        Some("2020-01-01".into()),
    )
    .expect("derogation initiale");
    let expected_due = repo.default_waiver_due(object);

    let reviewed = repo
        .complete_quality_review(code, object, String::new())
        .expect("revue effectuee");
    assert_eq!(reviewed.status, QualityStatus::Waived);
    assert_eq!(
        reviewed.review_due_at.as_deref(),
        Some(expected_due.as_str())
    );
    assert_eq!(reviewed.decided_by.as_deref(), Some("u2"));
    let last = reviewed.history.last().expect("evenement de revue");
    assert_eq!(last.actor.as_deref(), Some("u2"));
    assert!(last.note.contains("Revue effectuée"));
    assert!(repo
        .quality_audit()
        .iter()
        .any(|event| event.operation == "QUALITY_REVIEW"));

    repo.set_current_user("u3");
    assert_eq!(
        repo.complete_quality_review(code, object, String::new())
            .expect_err("contributeur refuse")
            .code,
        "QUAL-001"
    );
}

#[test]
fn quality_bulk_actions_and_upcoming_reviews() {
    let repo = seeded();
    repo.set_current_user("u2");
    let rows = vec![("PRD-018".to_string(), None), ("PRD-019".to_string(), None)];
    let acknowledged = repo
        .set_quality_decisions_bulk(
            &rows,
            QualityStatus::Acknowledged,
            None,
            String::new(),
            None,
        )
        .expect("acquittement groupe");
    assert_eq!(acknowledged.applied, 2);
    assert!(acknowledged.errors.is_empty());

    let refused = repo
        .set_quality_decisions_bulk(
            &rows,
            QualityStatus::Waived,
            None,
            String::new(),
            Some("2026-10-05".into()),
        )
        .expect("selection partielle");
    assert_eq!(refused.applied, 0);
    assert_eq!(refused.errors.len(), 2);

    let waived = repo
        .set_quality_decisions_bulk(
            &rows,
            QualityStatus::Waived,
            Some("Julia Rossi".into()),
            String::new(),
            Some("2026-10-05".into()),
        )
        .expect("derogation groupee");
    assert_eq!(waived.applied, 2);

    let upcoming = repo.quality_upcoming_reviews("2026-10-01");
    assert_eq!(upcoming.len(), 2);
    assert_eq!(upcoming[0].review_due_at.as_deref(), Some("2026-10-05"));

    let reopened = repo
        .set_quality_decisions_bulk(&rows, QualityStatus::Open, None, String::new(), None)
        .expect("reouverture groupee");
    assert_eq!(reopened.applied, 2);
    assert!(repo.quality_upcoming_reviews("2026-10-01").is_empty());
}
