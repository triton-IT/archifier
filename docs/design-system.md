# Design system Archifier

Point d'entrée pour les composants visuels partagés. La cible n'est pas une
bibliothèque exhaustive : c'est un contrat commun pour que les écrans cessent de
réinventer les mêmes champs, cartes et badges.

## 1. Fondations

| Fondation | Source | Règle |
|---|---|---|
| Couleurs, ombres, rayons, durées | `assets/tokens.css` | aucune valeur de composant en dur si un jeton existe |
| Typographie | `--font`, `--mono`, `--text-*` | pas de nouvelle taille hors jetons |
| Espacements | `--space-1..8` | pas de marges arbitraires |
| Focus et accessibilité | `--focus-*`, `--tap-target` | tout contrôle clavier garde un focus visible |
| Icônes | sprite `#i-*` dans `crates/ui/src/components.rs` | tracés locaux, pas de jeu normatif reproduit |
| Composants | `crates/ui/src/design_system/` | primitives réutilisables et testées |

Le point de départ est le composant `SearchSelect`. Les anciens écrans restent
progressivement migrés ; on ne duplique pas une primitive pour éviter une
migration.

## 2. `SearchSelect` — sélecteur filtrable

Utilisation : **références d'objets** dont la liste peut grandir (produits,
équipes, capacités, value streams, sites, nœuds, applications…).

Comportement :

- fermé, le composant se lit comme un select : valeur courante, curseur pointeur,
  aucun curseur texte ni sélection ;
- au clic, un panneau s'ouvre avec un **champ de recherche dédié**, qui prend le
  focus et accepte la saisie ;
- la valeur courante reste affichée sur le déclencheur ; la recherche démarre
  vide et filtre la liste, sans réécrire la valeur ;
- le filtrage ignore la casse et les accents (`qualite` trouve « Qualité ») ;
- `↑` / `↓` parcourent les résultats, `Entrée` choisit, `Échap` referme ;
- l'option sélectionnée est signalée par `aria-selected` ;
- le panneau se ferme dès que le focus sort du composant ;
- une option `("", "Toutes…")` permet de revenir à l'absence de filtre.

```rust
use crate::design_system::{options_from_pairs, SearchSelect, SelectOption};

let team = RwSignal::new(String::new());
let options = {
    let mut options = vec![SelectOption::new("", "Toutes les équipes")];
    options.extend(options_from_pairs(teams));
    options
};

view! {
    <label class="field">
        <span>"Équipe"</span>
        <SearchSelect
            aria_label="Équipe"
            options=options
            selected=team
            on_change=Callback::new(move |value: String| team.set(value))
        />
    </label>
}
```

`selected` accepte un `RwSignal<String>`, un `ReadSignal<String>` ou un `Signal<String>`.
`on_change` reçoit la valeur technique de l'option choisie.

### Quand garder un `<select>` natif

Les **énumérations courtes et stables** gardent le natif : type de produit,
cycle de vie, criticité, environnement, exposition, tri. Elles sont plus
accessibles, plus rapides et ne gagnent rien à une recherche.

Règle de décision :

- liste courte et figée → `<select>` natif ;
- liste d'objets ou liste amenée à grandir → `SearchSelect`.

## 3. Cartes et en-têtes

Sur une **fiche**, la nature de l'objet précède toujours le nom : on ne doit jamais
devoir déduire qu'« Ingénierie produit » est une capacité. `EntityKind` reprend
l'icône et la tonalité de la famille d'objet, puis le titre suit :

```rust
use crate::components::EntityKind;

view! {
    <EntityKind label="Capacité" icon="#i-layers" tone="tone-blue" />
    <h1>"Ingénierie produit"</h1>
}
```

Le contexte système central rappelle aussi le type dans le nœud central : la fiche
reste lisible sans son bandeau. Les cartes de type portent un repère visuel stable :

```html
<h2 class="card-title">
  <span class="card-icon tone-blue" aria-hidden="true">
    <svg class="icon"><use href="#i-layers"></use></svg>
  </span>
  <span>Capacités</span>
</h2>
```

Tonalités disponibles : `tone-blue`, `tone-violet`, `tone-teal`, `tone-orange`,
`tone-slate`, `tone-red`. Le choix suit la famille d'objet, pas la page.

| Famille | Icône | Tonalité |
|---|---|---|
| Capacité | `#i-layers` | bleu |
| Value stream | `#i-route` | teal |
| Business unit / organisation | `#i-sitemap` | violet |
| Produit | `#i-product` | bleu |
| Équipe | `#i-users` | violet |
| Application / composant | `#i-grid` | orange |
| Interface | `#i-plug` | orange |
| Information | `#i-database` | teal |
| Technologie | `#i-server` | ardoise |
| Processus | `#i-process` | bleu |
| Roadmap | `#i-flag` | violet |
| Décision | `#i-check` | rouge |

### Aide contextuelle de fiche

Chaque fiche porte un `?` à côté de son nom. `EntityHelp` ouvre un panneau qui
donne la définition de l'objet, ce qu'il n'est pas, et les relations qui
définissent son périmètre. Le contenu est centralisé dans
`crates/ui/src/entity_help.rs` : une page ne réécrit jamais sa définition.

```rust
use crate::entity_help::{EntityHelp, EntityHelpTopic};

view! {
    <div class="entity-name-row">
        <h1>"Développer un nouveau pneu"</h1>
        <EntityHelp topic=EntityHelpTopic::ValueStream />
    </div>
}
```

Le déclencheur est un `<summary>` natif : clavier, lecteur d'écran et tactile
fonctionnent sans script. `data-popover` ferme le panneau au clic extérieur et à
`Échap`. Ajouter une fiche consiste à ajouter une variante dans
`EntityHelpTopic` et son contenu dans le même module ; le test
`every_fiche_has_a_complete_help` vérifie que chaque aide a un titre, une
définition, une distinction et au moins quatre relations.

### Icônes des schémas

La palette, les boîtes d'un schéma authored et la carte utilisent la même table
`glyph_icon` (`crates/ui/src/components.rs`) : un glyphe de métamodèle ou un type
d'objet produit toujours une icône du sprite, jamais le code brut (`actor`,
`component`…). Une boîte affiche son icône à gauche du nom ; la palette utilise la
même icône.

## 4. Conventions d'interface

- Un libellé de champ est toujours visible hors du contrôle, jamais seulement un
  placeholder.
- Les formulaires gardent le gabarit `.field` / `.form-grid` / `.actions`.
- Les actions destructrices utilisent `.btn.danger`, jamais une couleur seule.
- Un état vide explique le prochain geste et propose une action.
- Les textes restent en français ; les codes techniques (`PRD-001`, `MAP-011`)
  restent dans les diagnostics.

## 5. Prochaines briques

1. Extraire `.btn`, `.badge`, `.card` et `.field` dans un fichier de composants
   unique sans changer leur rendu.
2. Ajouter `CommandMenu`, `EmptyState` et `Toolbar` comme primitives nommées.
3. Documenter les états de chargement, d'erreur et de sélection multiple.
4. Ajouter un contrôle visuel automatisé des variantes majeures.
