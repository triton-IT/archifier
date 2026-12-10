//! Jeu de démonstration : les quatre chaînes de recette de la spécification.
//!
//! Conception Pneu publie la v1 puis la v2 de son interface en chevauchement,
//! Industrialisation consomme la v1 et découvre l'anomalie d'expiration ; la
//! chaîne multi-notation relie BPMN, ArchiMate et UML sans fusionner les
//! objets ; une Story traverse les vues, du matériau à l'industrialisation.

use crate::{RepoResult, Repository};
use archifier_core::{
    Chapter, Dataset, DiagramNotation, InterfaceCategory, Notation, ObjectId, QualityRole,
    StoryBlock, StoryStructure,
};
use serde_json::Map;
use time::Duration;

pub fn seed_demo(repo: &Repository) -> RepoResult<()> {
    if !repo.domains().is_empty() {
        return Ok(());
    }

    let now = repo.now();
    repo.add_user("u1", "claire.martin@example.org", "Claire Martin")?;
    repo.add_user("u2", "samir.benali@example.org", "Samir Benali")?;
    repo.add_user("u3", "julia.rossi@example.org", "Julia Rossi")?;
    repo.set_current_user("u1");
    repo.set_quality_role("u1", QualityRole::Admin)?;
    repo.set_quality_role("u2", QualityRole::Approver)?;
    repo.set_quality_role("u3", QualityRole::Contributor)?;
    let design = repo.create_domain(
        "Conception Pneu",
        "Conçoit l'architecture, le profil et la performance du pneu. Fournit les interfaces de conception aux équipes d'industrialisation.",
    )?;
    let indus = repo.create_domain(
        "Industrialisation",
        "Transforme un pneu conçu en gamme fabricable, qualifie la ligne pilote et lance la série.",
    )?;
    let material = repo.create_domain(
        "Matériaux",
        "Référentiel des matières, des mélanges et des fournisseurs qualifiés.",
    )?;

    // --- Référentiel ArchiMate -------------------------------------------
    let poste_cao = repo.create_element(
        design,
        Notation::Archimate,
        "application-component",
        "Poste CAO Pneu",
        props(&[
            ("owner", "Équipe Conception Pneu"),
            ("criticality", "haute"),
        ]),
    )?;
    let simulation = repo.create_element(
        design,
        Notation::Archimate,
        "application-service",
        "Simulation Pneu",
        props(&[("owner", "Équipe Conception Pneu")]),
    )?;
    let simulation_iface = repo.create_element(
        design,
        Notation::Archimate,
        "application-interface",
        "Simulation API",
        Map::new(),
    )?;
    let concevoir = repo.create_element(
        design,
        Notation::Archimate,
        "business-service",
        "Concevoir pneu",
        Map::new(),
    )?;
    let ordonnancement = repo.create_element(
        indus,
        Notation::Archimate,
        "application-component",
        "Ordonnancement Usine",
        props(&[("criticality", "haute")]),
    )?;
    let industrialiser = repo.create_element(
        indus,
        Notation::Archimate,
        "business-process",
        "Industrialiser pneu",
        Map::new(),
    )?;

    // --- Chaîne multi-notation : BPMN et UML -----------------------------
    let bpmn_process = repo.create_element(
        indus,
        Notation::Bpmn,
        "process",
        "Industrialiser pneu (BPMN)",
        Map::new(),
    )?;
    let bpmn_task = repo.create_element(
        indus,
        Notation::Bpmn,
        "service-task",
        "Calculer gamme",
        Map::new(),
    )?;
    let uml_component = repo.create_element(
        design,
        Notation::Uml,
        "component",
        "Poste CAO Pneu (UML)",
        Map::new(),
    )?;

    // Relations intra-notation.
    repo.create_relationship(design, poste_cao, simulation, "serving")?;
    repo.create_relationship(design, simulation, simulation_iface, "serving")?;
    repo.create_relationship(design, concevoir, simulation, "serving")?;
    repo.create_relationship(indus, ordonnancement, industrialiser, "serving")?;

    // Relations transverses : jamais de fusion d'objets.
    repo.create_relationship(indus, bpmn_process, industrialiser, "refines")?;
    repo.create_relationship(indus, bpmn_task, simulation, "implements")?;
    repo.create_relationship(design, uml_component, simulation, "realizes")?;

    // --- Interfaces et temporalité ---------------------------------------
    let design_api = repo.create_interface(
        design,
        "Conception Pneu API",
        "conception-pneu-api",
        InterfaceCategory::Application,
    )?;
    let v1 = repo.create_interface_version(
        design_api,
        "1.0.0",
        Some(now - Duration::days(180)),
        Some(now + Duration::days(60)),
        false,
        true,
    )?;
    repo.create_interface_version(
        design_api,
        "2.0.0",
        Some(now + Duration::days(30)),
        Some(now + Duration::days(430)),
        true,
        true,
    )?;

    let prototype_api = repo.create_interface(
        design,
        "Prototypage API",
        "prototypage-api",
        InterfaceCategory::Application,
    )?;
    let prototype_v1 = repo.create_interface_version(
        prototype_api,
        "1.0.0",
        Some(now - Duration::days(400)),
        Some(now - Duration::days(10)),
        false,
        true,
    )?;

    let material_api = repo.create_interface(
        material,
        "Matériaux API",
        "materiaux-api",
        InterfaceCategory::Application,
    )?;
    let material_v1 = repo.create_interface_version(
        material_api,
        "1.0.0",
        Some(now - Duration::days(300)),
        Some(now + Duration::days(200)),
        false,
        true,
    )?;

    // Conception Pneu consulte Matériaux pour valider une formule.
    repo.add_consumer(material_v1, poste_cao)?;
    repo.add_consumer(v1, ordonnancement)?;
    repo.add_consumer(material_v1, ordonnancement)?;
    // Anomalie volontaire : Industrialisation consomme encore une version expirée.
    repo.add_consumer(prototype_v1, ordonnancement)?;

    // --- Diagrammes -------------------------------------------------------
    let diagram = repo.create_diagram(
        design,
        "Conception Pneu — applicatif",
        DiagramNotation::Archimate,
    )?;
    place(
        repo,
        diagram,
        &[
            (poste_cao, 80.0, 120.0),
            (simulation, 380.0, 120.0),
            (simulation_iface, 380.0, 290.0),
            (concevoir, 80.0, 300.0),
        ],
    )?;
    add_edge_between(repo, diagram, poste_cao, simulation)?;
    add_edge_between(repo, diagram, simulation, simulation_iface)?;
    add_edge_between(repo, diagram, concevoir, simulation)?;

    let multi = repo.create_diagram(
        indus,
        "Industrialisation — multi-notation",
        DiagramNotation::Free,
    )?;
    place(
        repo,
        multi,
        &[
            (bpmn_process, 60.0, 80.0),
            (industrialiser, 320.0, 80.0),
            (bpmn_task, 60.0, 260.0),
            (simulation, 320.0, 260.0),
            (uml_component, 580.0, 260.0),
        ],
    )?;
    add_edge_between(repo, multi, bpmn_process, industrialiser)?;
    add_edge_between(repo, multi, bpmn_task, simulation)?;
    add_edge_between(repo, multi, uml_component, simulation)?;

    // --- Documentation ----------------------------------------------------
    repo.set_documentation(
        design_api,
        &format!(
            "## Conception Pneu API\n\n\
             Interface d'échange du modèle de conception d'un pneu : architecture, \
             profil, propriétés matière et hypothèses de simulation.\n\n\
             Deux versions coexistent pendant la migration : **v1** encore consommée \
             par Industrialisation, et **v2** en rupture de contrat.\n\n\
             Voir [Simulation Pneu](arch://element/{simulation}) et \
             [Ordonnancement Usine](arch://element/{ordonnancement}).\n\n\
             Un lien volontairement cassé : [vue supprimée](arch://diagram/01ARZ3NDEKTSV4RRFFQ69G5FAV)."
        ),
    )?;
    repo.set_documentation(
        simulation,
        &format!(
            "Service de simulation et de calcul du comportement pneu.\n\nRéalisé par le poste \
             CAO et consommé par l'ordonnancement usine.\n\nVoir \
             [Conception Pneu API](arch://interface/{design_api})."
        ),
    )?;
    repo.set_documentation(
        ordonnancement,
        "Composant d'ordonnancement des gammes et de préparation de l'industrialisation.",
    )?;

    // --- Story ------------------------------------------------------------
    let story = repo.create_story(
        indus,
        "Comment un pneu conçu devient une gamme industrielle",
    )?;
    let structure = StoryStructure {
        chapters: vec![
            Chapter {
                id: "c1".into(),
                title: "1. Le processus d'industrialisation".into(),
                blocks: vec![
                    StoryBlock::Markdown {
                        id: "b1".into(),
                        markdown: "La gamme entre par le **processus Industrialiser pneu**, \
                                   raffiné par sa version BPMN opérationnelle."
                            .into(),
                    },
                    StoryBlock::Diagram {
                        id: "b2".into(),
                        diagram_id: multi,
                        framing: Default::default(),
                    },
                    StoryBlock::Transition {
                        id: "b3".into(),
                        label: "Voir le calcul de la gamme".into(),
                        target_block_id: "b4".into(),
                    },
                ],
            },
            Chapter {
                id: "c2".into(),
                title: "2. La simulation du pneu".into(),
                blocks: vec![
                    StoryBlock::Element {
                        id: "b4".into(),
                        element_id: bpmn_task,
                        highlight: true,
                    },
                    StoryBlock::Markdown {
                        id: "b5".into(),
                        markdown: "La tâche BPMN **Calculer gamme** implémente le service \
                                   applicatif *Simulation Pneu* : deux objets distincts, reliés \
                                   par une relation native."
                            .into(),
                    },
                    StoryBlock::Element {
                        id: "b6".into(),
                        element_id: simulation,
                        highlight: true,
                    },
                ],
            },
            Chapter {
                id: "c3".into(),
                title: "3. L'interface et sa fenêtre de disponibilité".into(),
                blocks: vec![
                    StoryBlock::Interface {
                        id: "b7".into(),
                        interface_id: design_api,
                        version_id: Some(v1),
                    },
                    StoryBlock::Markdown {
                        id: "b8".into(),
                        markdown: "**Conception Pneu API v1** reste consommée par \
                                   Ordonnancement Usine alors que v2 arrive en rupture. La revue \
                                   du domaine signale l'anomalie."
                            .into(),
                    },
                ],
            },
        ],
        pinned_revisions: Default::default(),
        pinned_versions: Default::default(),
    };
    repo.save_story(story, structure)?;

    // --- Revue ------------------------------------------------------------
    let review = repo.create_review(design, "Revue des interfaces R&D — T4")?;
    repo.add_comment(
        review,
        "v1 est encore consommée par Industrialisation. La migration vers v2 est à planifier \
         avant la fin de disponibilité.",
    )?;

    debug_assert!(repo.timeline(design_api).is_ok());
    Ok(())
}

fn props(pairs: &[(&str, &str)]) -> Map<String, serde_json::Value> {
    let mut map = Map::new();
    for (key, value) in pairs {
        map.insert(
            (*key).to_string(),
            serde_json::Value::String((*value).to_string()),
        );
    }
    map
}

fn place(repo: &Repository, diagram: ObjectId, nodes: &[(ObjectId, f64, f64)]) -> RepoResult<()> {
    for (object_id, x, y) in nodes {
        repo.add_node(diagram, *object_id, *x, *y)?;
    }
    Ok(())
}

fn add_edge_between(
    repo: &Repository,
    diagram: ObjectId,
    source: ObjectId,
    target: ObjectId,
) -> RepoResult<()> {
    let detail = repo
        .element_detail(source)
        .ok_or_else(|| crate::RepoError::new("SEED-001", "Élément source introuvable"))?;
    if let Some(view) = detail.outgoing.iter().find(|r| r.other_id == target) {
        return repo.add_edge(diagram, view.id);
    }
    Ok(())
}

/// Reconnaît le jeu de démonstration historique (identités `@example.org` et
/// domaines livrés par la démo). Au démarrage, un tel snapshot n'est jamais
/// rechargé : l'application repart sur un référentiel vierge.
pub fn is_demo_snapshot(json: &str) -> bool {
    let Ok(data) = serde_json::from_str::<Dataset>(json) else {
        return false;
    };
    let demo_user = data
        .users
        .iter()
        .any(|user| user.email.ends_with("@example.org"));
    let demo_domains = data
        .domains
        .iter()
        .filter(|domain| {
            // Domaines du jeu actuel (R&D et industrialisation), puis ceux
            // des anciennes démos afin de les purger au démarrage.
            matches!(
                domain.object.name.as_str(),
                "Conception Pneu"
                    | "Industrialisation"
                    | "Matériaux"
                    | "Paiements"
                    | "Commande"
                    | "Données Clients"
            )
        })
        .count();
    demo_user && demo_domains >= 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemoryStore;
    use std::rc::Rc;

    fn repo() -> Repository {
        Repository::new(Rc::new(MemoryStore::new()), 1_700_000_000_000, 42)
    }

    #[test]
    fn demo_snapshot_is_recognized() {
        let repo = repo();
        seed_demo(&repo).expect("jeu de démonstration");
        assert!(is_demo_snapshot(&repo.export_json()));
    }

    #[test]
    fn empty_snapshot_is_not_a_demo_snapshot() {
        let repo = repo();
        assert!(!is_demo_snapshot(&repo.export_json()));
    }
}
