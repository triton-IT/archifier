//! Aide contextuelle des fiches d'objet.
//!
//! Chaque fiche porte un repère de lecture : ce que l'objet est, ce qu'il n'est
//! pas, et les relations qui définissent son périmètre. Le contenu est statique
//! et volontairement séparé des pages : une fiche ne réécrit pas sa définition.

use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityHelpTopic {
    Product,
    Team,
    ValueStream,
    ValueStreamStage,
    Capability,
    Application,
    ApplicationComponent,
    Interface,
    Infrastructure,
    BusinessUnit,
    Site,
}

impl EntityHelpTopic {
    pub const ALL: [Self; 11] = [
        Self::Product,
        Self::Team,
        Self::ValueStream,
        Self::ValueStreamStage,
        Self::Capability,
        Self::Application,
        Self::ApplicationComponent,
        Self::Interface,
        Self::Infrastructure,
        Self::BusinessUnit,
        Self::Site,
    ];

    fn content(self) -> &'static EntityHelpContent {
        match self {
            Self::Product => &PRODUCT,
            Self::Team => &TEAM,
            Self::ValueStream => &VALUE_STREAM,
            Self::ValueStreamStage => &VALUE_STREAM_STAGE,
            Self::Capability => &CAPABILITY,
            Self::Application => &APPLICATION,
            Self::ApplicationComponent => &APPLICATION_COMPONENT,
            Self::Interface => &INTERFACE,
            Self::Infrastructure => &INFRASTRUCTURE,
            Self::BusinessUnit => &BUSINESS_UNIT,
            Self::Site => &SITE,
        }
    }
}

pub struct EntityHelpContent {
    pub title: &'static str,
    pub definition: &'static str,
    pub distinction: &'static str,
    pub relations: &'static [EntityHelpRelation],
}

pub struct EntityHelpRelation {
    pub label: &'static str,
    pub description: &'static str,
}

/// Repère d'aide affiché à côté du nom d'une fiche.
///
/// Le déclencheur est un `<summary>` natif : clavier, lecteur d'écran et
/// tactile fonctionnent sans script. `data-popover` permet à `hover-menus.js`
/// de fermer le panneau au clic extérieur et à `Échap`.
#[component]
pub fn EntityHelp(topic: EntityHelpTopic) -> impl IntoView {
    let content = topic.content();
    let label = format!("Aide : {}", content.title);

    view! {
        <details class="entity-help" data-popover="true">
            <summary
                class="entity-help-trigger"
                aria-label=label
                title="Afficher l'aide sur cet objet"
            >
                <svg class="icon" aria-hidden="true"><use href="#i-help"></use></svg>
            </summary>
            <div class="entity-help-panel" role="note">
                <p class="entity-help-eyebrow">"Repère de lecture"</p>
                <h2>{content.title}</h2>
                <p class="entity-help-definition">{content.definition}</p>
                <p class="entity-help-distinction">
                    <strong>"À ne pas confondre"</strong>
                    <span>{format!(" — {}", content.distinction)}</span>
                </p>
                <h3>"Son périmètre"</h3>
                <ul class="entity-help-relations">
                    {content.relations.iter().map(|relation| view! {
                        <li>
                            <strong>{relation.label}</strong>
                            <span>{format!(" — {}", relation.description)}</span>
                        </li>
                    }).collect_view()}
                </ul>
                <p class="entity-help-foot">
                    "Cette aide décrit le modèle ; elle ne crée aucune relation. La fiche et la carte lisent le même référentiel."
                </p>
            </div>
        </details>
    }
}

const PRODUCT: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'un produit ?",
    definition: "Une unité durable de valeur offerte à des utilisateurs internes ou externes, possédée par une équipe, avec un cycle de vie, des capacités, des applications et des interfaces.",
    distinction: "Un produit n'est ni une application, ni un projet, ni une business unit. Il utilise des applications ; il ne les possède pas.",
    relations: &[
        EntityHelpRelation {
            label: "Équipe",
            description: "une équipe accountable le possède ; la publication exige cette responsabilité.",
        },
        EntityHelpRelation {
            label: "Business unit",
            description: "au plus une business unit le regroupe dans l'organisation ; elle ne le possède pas.",
        },
        EntityHelpRelation {
            label: "Value stream",
            description: "il contribue à des étapes et a un value stream principal qui détermine son quartier à L0.",
        },
        EntityHelpRelation {
            label: "Capacités",
            description: "il réalise les capacités qu'il porte.",
        },
        EntityHelpRelation {
            label: "Applications",
            description: "il utilise des applications, éventuellement partagées avec d'autres produits.",
        },
        EntityHelpRelation {
            label: "Interfaces",
            description: "il expose des interfaces produit et consomme des versions d'interface.",
        },
        EntityHelpRelation {
            label: "Sous-produits",
            description: "un produit peut être composé de sous-produits, sur trois niveaux maximum.",
        },
    ],
};

const TEAM: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'une équipe ?",
    definition: "Une unité durable de responsabilité, avec une mission et un type de topologie : stream-aligned, plateforme, enabling ou sous-système compliqué.",
    distinction: "Une équipe n'est ni un département, ni une business unit. Elle possède des produits et opère des applications ; la business unit regroupe le portefeuille.",
    relations: &[
        EntityHelpRelation {
            label: "Produits",
            description: "elle possède un ou plusieurs produits et peut contribuer à d'autres.",
        },
        EntityHelpRelation {
            label: "Applications",
            description: "elle opère les applications dont elle est responsable ; une application publiée a une équipe opératrice.",
        },
        EntityHelpRelation {
            label: "Interfaces",
            description: "elle fournit et consomme des interfaces via les produits et applications qu'elle porte.",
        },
        EntityHelpRelation {
            label: "Autres équipes",
            description: "les modes d'interaction décrivent les dépendances : collaboration, X-as-a-service, facilitation.",
        },
        EntityHelpRelation {
            label: "Topologie",
            description: "stream-aligned pour un produit client ou interne, plateforme pour un produit plateforme, enabling pour aider sans posséder.",
        },
    ],
};

const VALUE_STREAM: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'un value stream ?",
    definition: "Un parcours de bout en bout qui produit un résultat pour un client ou un ayant droit, décrit comme une suite d'étapes ordonnées.",
    distinction: "Un value stream n'est ni un processus BPMN, ni un produit. Le processus détaille chemins et exceptions ; le produit porte la valeur et la responsabilité.",
    relations: &[
        EntityHelpRelation {
            label: "Étapes",
            description: "le value stream compose des étapes ordonnées, chacune avec un livrable.",
        },
        EntityHelpRelation {
            label: "Produits",
            description: "les produits contribuent à une ou plusieurs étapes ; leur contribution est datée si elle est planifiée.",
        },
        EntityHelpRelation {
            label: "Capacités",
            description: "les capacités habilitent les étapes et la couverture du stream montre les écarts.",
        },
        EntityHelpRelation {
            label: "Applications",
            description: "elles se lisent via les produits qui les utilisent et les capacités qu'elles supportent.",
        },
        EntityHelpRelation {
            label: "Équipe propriétaire",
            description: "elle porte le flux ; la responsabilité produit reste celle de l'équipe accountable.",
        },
    ],
};

const VALUE_STREAM_STAGE: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'une étape de value stream ?",
    definition: "Une étape ordonnée d'un value stream, avec la valeur ou le livrable produit à ce moment du parcours.",
    distinction: "Une étape n'est pas une tâche BPMN. Le processus détaillé est rattaché comme réalisation ou description de l'étape.",
    relations: &[
        EntityHelpRelation {
            label: "Value stream",
            description: "l'étape appartient à un seul value stream et porte un ordre.",
        },
        EntityHelpRelation {
            label: "Produits",
            description: "les produits contributeurs réalisent tout ou partie de l'étape.",
        },
        EntityHelpRelation {
            label: "Capacités",
            description: "les capacités habilitantes disent ce que l'entreprise doit savoir faire pour tenir l'étape.",
        },
        EntityHelpRelation {
            label: "Processus",
            description: "un processus BPMN peut réaliser ou décrire l'étape.",
        },
        EntityHelpRelation {
            label: "Applications",
            description: "elles se lisent via les produits et les capacités de l'étape.",
        },
    ],
};

const CAPABILITY: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'une capacité ?",
    definition: "Une aptitude stable et hiérarchique de l'entreprise : ce qu'elle sait faire, indépendamment de son organisation et de ses applications.",
    distinction: "Une capacité n'est ni une fonction, ni un processus, ni une application. Elle est réalisée par des produits et supportée par des applications.",
    relations: &[
        EntityHelpRelation {
            label: "Produits",
            description: "les produits réalisateurs prouvent la capacité ; sans produit, la capacité est un écart.",
        },
        EntityHelpRelation {
            label: "Applications",
            description: "elles supportent la capacité, souvent via les produits qui les utilisent.",
        },
        EntityHelpRelation {
            label: "Étapes",
            description: "les étapes de value stream sont habilitées par des capacités.",
        },
        EntityHelpRelation {
            label: "Hiérarchie",
            description: "une capacité peut se décliner en sous-capacités ; la couverture remonte la branche.",
        },
        EntityHelpRelation {
            label: "Périmètre",
            description: "la couverture se lit dans un périmètre business unit ou value stream sans retirer les capacités non réalisées.",
        },
    ],
};

const APPLICATION: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'une application ?",
    definition: "Un système logiciel déployé, composé de composants, qui expose et consomme des interfaces, et qui est opéré par une équipe.",
    distinction: "Une application n'est pas un produit. Elle est utilisée par un ou plusieurs produits ; elle ne les possède pas.",
    relations: &[
        EntityHelpRelation {
            label: "Produits",
            description: "les produits qui l'utilisent ; si plusieurs, elle est partagée et le couplage est visible.",
        },
        EntityHelpRelation {
            label: "Composants",
            description: "elle est composée de composants ou est une feuille assumée : COTS, SaaS ou externe.",
        },
        EntityHelpRelation {
            label: "Interfaces",
            description: "elle expose et consomme des interfaces versionnées.",
        },
        EntityHelpRelation {
            label: "Nœuds",
            description: "elle est déployée sur un ou plusieurs nœuds techniques ; SaaS et externe sont exemptés.",
        },
        EntityHelpRelation {
            label: "Équipe",
            description: "une équipe l'opère ; la publication exige cette responsabilité.",
        },
        EntityHelpRelation {
            label: "Capacités",
            description: "elle supporte des capacités, souvent via les produits qui l'utilisent.",
        },
    ],
};

const APPLICATION_COMPONENT: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'un composant applicatif ?",
    definition: "Une partie d'une application : module, service, batch, adaptateur, base ou interface utilisateur.",
    distinction: "Un composant n'est pas une application et n'est pas déployable seul ; c'est l'application qui porte le déploiement.",
    relations: &[
        EntityHelpRelation {
            label: "Application",
            description: "il appartient à une seule application.",
        },
        EntityHelpRelation {
            label: "Interfaces",
            description: "il peut exposer des interfaces, notamment quand le fournisseur est un composant.",
        },
        EntityHelpRelation {
            label: "Données",
            description: "il peut porter des objets de données (cible).",
        },
        EntityHelpRelation {
            label: "Produits",
            description: "il est visible dans les produits qui utilisent l'application.",
        },
    ],
};

const INTERFACE: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'une interface ?",
    definition: "Un point d'accès versionné et contractualisé entre un fournisseur et des consommateurs. C'est un objet de gouvernance, pas une flèche.",
    distinction: "Une interface n'est ni une intégration ni une simple arête. Elle a un fournisseur unique, des versions et des consommations rattachées à une version précise.",
    relations: &[
        EntityHelpRelation {
            label: "Fournisseur",
            description: "exactement un fournisseur : produit, application, composant ou nœud technique.",
        },
        EntityHelpRelation {
            label: "Versions",
            description: "une ou plusieurs versions ; une interface publiée a au moins une version publiée.",
        },
        EntityHelpRelation {
            label: "Consommateurs",
            description: "chaque consommation référence une version et un consommateur identifié.",
        },
        EntityHelpRelation {
            label: "Produit",
            description: "une interface applicative peut être exposée au niveau produit via providerProductId, sans duplication.",
        },
        EntityHelpRelation {
            label: "Infrastructure",
            description: "une interface d'infrastructure est fournie par un nœud technique.",
        },
        EntityHelpRelation {
            label: "Dépendances",
            description: "les dépendances produit à produit sont dérivées des consommations.",
        },
    ],
};

const INFRASTRUCTURE: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'un nœud d'infrastructure ?",
    definition: "Une plateforme, un serveur, un cluster, un réseau, une base, un environnement ou un autre support technique sur lequel les applications sont déployées.",
    distinction: "Un nœud n'est pas une application. Il fournit l'infrastructure ; les applications s'y déploient.",
    relations: &[
        EntityHelpRelation {
            label: "Applications",
            description: "les applications déployées sur le nœud.",
        },
        EntityHelpRelation {
            label: "Nœuds",
            description: "un nœud peut avoir un nœud parent : cluster, environnement, réseau.",
        },
        EntityHelpRelation {
            label: "Site",
            description: "il est situé sur un site géographique : datacenter, cloud, ville.",
        },
        EntityHelpRelation {
            label: "Interfaces",
            description: "il peut fournir des interfaces d'infrastructure.",
        },
        EntityHelpRelation {
            label: "Équipe",
            description: "une équipe peut fournir le nœud.",
        },
        EntityHelpRelation {
            label: "Produits",
            description: "les produits voient le nœud via les applications qu'ils utilisent.",
        },
    ],
};

const BUSINESS_UNIT: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'une business unit ?",
    definition: "Une unité d'organisation facultative et hiérarchique qui regroupe les produits pour lire le portefeuille. Elle dit qui porte le portefeuille dans l'organisation.",
    distinction: "Une business unit n'est ni une société juridique, ni une équipe, ni un propriétaire. Elle ne remplace pas l'équipe accountable.",
    relations: &[
        EntityHelpRelation {
            label: "Produits",
            description: "elle regroupe des produits ; un produit appartient à au plus une business unit.",
        },
        EntityHelpRelation {
            label: "Sous-unités",
            description: "elle peut avoir une business unit parente, sans imposer une hiérarchie complète.",
        },
        EntityHelpRelation {
            label: "Sites",
            description: "elle peut couvrir plusieurs sites ; la géographie se lit aussi via les nœuds de déploiement.",
        },
        EntityHelpRelation {
            label: "Équipes",
            description: "elles restent responsables des produits ; la business unit ne les possède pas.",
        },
        EntityHelpRelation {
            label: "Lecture agrégée",
            description: "la fiche rassemble capacités, value streams, applications et interfaces de ses produits.",
        },
    ],
};

const SITE: EntityHelpContent = EntityHelpContent {
    title: "Qu'est-ce qu'un site ?",
    definition: "Une géographie native : région, pays, ville, site, datacenter ou cloud.",
    distinction: "Un site n'est ni une business unit ni une équipe. Il localise l'organisation et le déploiement.",
    relations: &[
        EntityHelpRelation {
            label: "Business units",
            description: "une business unit peut couvrir plusieurs sites.",
        },
        EntityHelpRelation {
            label: "Produits",
            description: "un produit hérite de la géographie de sa business unit et des nœuds où ses applications sont déployées.",
        },
        EntityHelpRelation {
            label: "Nœuds",
            description: "un nœud technique est situé sur un site.",
        },
        EntityHelpRelation {
            label: "Applications",
            description: "elles se lisent géographiquement via leurs nœuds de déploiement.",
        },
        EntityHelpRelation {
            label: "Périmètre",
            description: "le sélecteur de périmètre filtre les fiches, la carte et le portefeuille.",
        },
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fiche_has_a_complete_help() {
        for topic in EntityHelpTopic::ALL {
            let content = topic.content();
            assert!(!content.title.trim().is_empty(), "{topic:?} : titre vide");
            assert!(
                !content.definition.trim().is_empty(),
                "{topic:?} : définition vide"
            );
            assert!(
                !content.distinction.trim().is_empty(),
                "{topic:?} : distinction vide"
            );
            assert!(
                content.relations.len() >= 4,
                "{topic:?} : moins de quatre relations"
            );
            for relation in content.relations {
                assert!(
                    !relation.label.trim().is_empty(),
                    "{topic:?} : libellé de relation vide"
                );
                assert!(
                    !relation.description.trim().is_empty(),
                    "{topic:?} : description de relation vide"
                );
            }
        }
    }
}
