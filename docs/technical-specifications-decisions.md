# Spécifications techniques — décisions d'architecture

| | |
|---|---|
| **Document** | Décisions d'architecture consolidées |
| **Version** | 1.2 |
| **Date** | 6 décembre 2026 |
| **Statut** | Référence unique des décisions — remplace les décisions antérieures |
| **Portée** | Décisions D-011 à D-045 |

## 0. Comment lire ce document

Ce document remplace les décisions antérieures. Chaque section **D-0NN** est une décision
opposable : elle fixe un choix d'architecture, ses conséquences et, lorsque
nécessaire, les contraintes d'implémentation.

Les spécifications fonctionnelle, technique et UI restent la référence du
comportement attendu. En cas de divergence, la spécification de comportement
prévaut ; la décision explique le choix et ses conséquences.

Les identifiants **D-0NN** remplacent les identifiants de décision antérieurs dans
les autres documents du dépôt. Les décisions **D-001 à D-010** restent consignées dans
le journal de `technical-specifications.md` §20 ; ce document couvre **D-011 à D-045**.

## 1. Index des décisions

| Réf. | Décision |
|---|---|
| D-011 | Persistance IndexedDB : un snapshot unique plutôt que 21 object stores |
| D-012 | Routage par fragment, sans dépendance de routeur |
| D-013 | Pas de panneau IA générative dans le navigateur au lot 1 |
| D-014 | Édition collaborative temps réel, sans serveur au MVP2 |
| D-015 | Transport de synchronisation : local d'abord, relais préparé |
| D-016 | Port de dépôt : le type `Repository` centralisé, sans trait séparé au MVP2 |
| D-017 | Proxy LLM local : optionnel, sans clé dans le bundle |
| D-018 | Contrats externes : OpenAPI et AsyncAPI, brut conservé et export reproductible |
| D-019 | Cycle de vie des interfaces : dépréciation, retrait et notifications dérivées |
| D-020 | Virtualisation du canvas : culling par viewport, sans dépendance |
| D-021 | Migration de métamodèle ArchiMate 3.2 → 4.x : infrastructure sans classe inventée |
| D-022 | L’Atelier de vues est le point d’entrée et la surface de création |
| D-023 | Le produit et la carte d'entreprise remplacent le domaine et l'intention comme entrée |
| D-024 | Le produit est le pivot de la carte, pas le centre du référentiel |
| D-025 | Le catalogue produits est la vue Produits de l'Explorer (`#/explore?type=product`, alias `#/products`) ; accueil remplacé par D-028 |
| D-026 | La vue a un sujet facultatif, pas un périmètre obligatoire |
| D-027 | La business unit est un axe d'organisation du portefeuille |
| D-028 | L'accueil devient le portail Vue d'ensemble (ex-Enterprise Landscape) |
| D-029 | Contexte d'architecture : dimensions, périmètre et limites |
| D-030 | Le premier écran est le portefeuille de produits, l'Atelier devient secondaire |
| D-031 | Migration additive : `Dataset.map`, pas de renommage destructif |
| D-032 | Deux types d'interface, un seul graphe |
| D-033 | Géographie déterministe, lentilles non géométriques |
| D-034 | Un niveau n'est proposé que si le périmètre porte son objet racine |
| D-035 | Les produits plateformes ne portent pas PRD-033 |
| D-036 | L'exemple est un choix explicite, jamais un seed silencieux |
| D-037 | Création inline non modale |
| D-038 | La preuve de porte est exécutable |
| D-039 | **Historique** — l'accueil est le portefeuille de produits (remplacé par D-028) |
| D-040 | Mise en œuvre de D-026 : la vue a un sujet facultatif |
| D-041 | Mise en œuvre de D-027 : la business unit comme axe d'organisation |
| D-042 | La business unit reste l'unité d'organisation ; suppression du domaine métier |
| D-043 | Navigation simplifiée : Vue d'ensemble, Explorer, Carte ; avenant Option B |
| D-044 | Source unique documentaire : contrats normatifs, specs narratives |
| D-045 | Le value stream est l'entrée métier ; la capacité reste le socle partagé |

## D-011 — Persistance IndexedDB : un snapshot unique plutôt que 21 object stores

| | |
|---|---|
| Statut | **Accepté pour le lot 1**, maintenu au MVP2 |
| Date | 17 novembre 2026 (rétro-décision matérialisé le 18/11/2026) |
| Portée | Persistance locale du référentiel |
| Décisions liées | D-014 (collaboration), D-016 (port de dépôt) |

### Contexte

La spécification technique initiale prévoyait 21 object stores IndexedDB, un par table,
avec des index secondaires, pour reproduire le schéma PostgreSQL. Le lot 1 est un front
autonome : l'index de lecture vit en mémoire, et le seul besoin de durabilité est de
retrouver le référentiel complet au rechargement.

Un découpage en 21 stores aurait imposé des transactions multi-stores, une gestion de
migration par table et un risque de snapshot partiellement écrit. Le volume cible du MVP1
tient dans un enregistrement unique.

### Décision

- La base `archifier` contient le store `snapshot`, clé `current`, valeur JSON.
- **Une écriture = un enregistrement atomique** : `Repository::mutate` sérialise le
  `Dataset` complet et appelle `SnapshotStore::save` une seule fois.
- L'historique complet est conservé dans ce snapshot ; aucune troncature.
- Au lot 2, le store `collab` et le store `local_state` sont ajoutés à côté, sans
  transformer le store `snapshot`.
- Le snapshot reste le format d'échange (export/import JSON).

### Conséquences

Positives :

- rollback trivial : une écriture échouée ne laisse pas de transaction partielle ;
- migration de schéma unique et lisible ;
- export/import direct, sans jointure.

Négatives, acceptées :

- écriture du document complet à chaque mutation ; le volume MVP reste compatible ;
- pas de requête IndexedDB par champ : les index sont reconstruits en mémoire ;
- le snapshot n'est pas adapté à un très gros référentiel ; une migration vers un stockage
  plus fin serait une décision séparée.

### Ce que cette décision ne couvre pas

Le store CRDT `collab` (D-014), le store `local_state`, les quotas, la compaction et la
sauvegarde serveur.

### Références

- `technical-specifications-lot1-front-local.md` §3.
- `crates/repo/src/idb.rs`, `crates/repo/src/storage.rs`.

---

## D-012 — Routage par fragment, sans dépendance de routeur

| | |
|---|---|
| Statut | **Accepté pour le lot 1**, maintenu au MVP2 |
| Date | 17 novembre 2026 (rétro-décision matérialisé le 18/11/2026) |
| Portée | Navigation de l'interface |
| Décisions liées | D-011 (persistance locale), D-016 (port de dépôt) |

### Contexte

La spécification technique prévoyait `leptos_router` en mode history, avec un repli SPA
côté serveur. Le lot 1 est un bundle statique servi par n'importe quel serveur de fichiers :
il n'existe pas de serveur applicatif pour réécrire les URL inconnues vers `index.html`.
Une URL profonde `https://…/view/elements/<id>` renverrait donc 404.

Le produit doit rester servable depuis un simple répertoire, y compris `file://` ou un
serveur statique minimal.

### Décision

- Le routage est porté par le **fragment** `#/...`.
- `crates/ui/src/router.rs` définit `Route`, `parse_hash` et `to_hash` ; aucune dépendance
  de routage externe.
- Les liens internes utilisent `#/view/<type>/<id>` ; les exports Markdown utilisent des
  liens relatifs vers des fichiers générés, pas des routes applicatives.
- L'écoute de `hashchange` est installée dans `App::new`.
- Une route inconnue affiche un écran « page introuvable » avec retour aux domaines.

### Conséquences

Positives :

- aucun serveur à configurer, aucun repli SPA ;
- le bundle est servable par `node scripts/serve.mjs` ou tout serveur statique ;
- les liens sont copiables et survivent au rechargement.

Négatives, acceptées :

- les URL ne sont pas « propres » pour le SEO et le partage social ;
- le fragment n'est pas envoyé au serveur, donc pas de rendu serveur par route ;
- les liens `arch://` doivent être résolus vers un fragment, pas vers une URL HTTP.

### Ce que cette décision ne couvre pas

Le référencement, le rendu serveur, les redirections 301 et les liens profonds sans
fragment.

### Références

- `crates/ui/src/router.rs`.
- `technical-specifications-lot1-front-local.md` §13, D-012.

---

## D-013 — Pas de panneau IA générative dans le navigateur au lot 1

| | |
|---|---|
| Statut | **Accepté pour le lot 1**, maintenu au MVP2 (le proxy est préparé en W6) |
| Date | 17 novembre 2026 (rétro-décision matérialisé le 18/11/2026) |
| Portée | Panneau IA, clés d'API, fournisseur de modèle |
| Décisions liées | D-017 (proxy LLM local), D-016 (port de dépôt) |

### Contexte

La spécification fonctionnelle demande un panneau conversationnel, des réponses sourcées
et des propositions de ChangeSet. Un appel direct à un fournisseur LLM depuis le navigateur
exigerait une clé d'API dans le bundle ou dans `localStorage`. Une clé embarquée est visible
par tout utilisateur ; une clé en `localStorage` est accessible à tout script de l'origine.

Le lot 1 est un front statique sans serveur. Il n'existe aucun endroit sûr pour héberger une
clé.

### Décision

- **Aucune clé d'API n'est présente dans le bundle, les sources, les fixtures ou
  `localStorage`.**
- Le panneau IA générative n'est **pas livré** au lot 1.
- Le moteur conserve les contrats nécessaires : `ChangeSet`, validation déterministe,
  confirmation explicite, analyse d'impact.
- Un `MockProvider` déterministe pourra être livré au MVP2 (T2-02) à condition d'annoncer
  qu'il s'agit de recettes scriptées, jamais d'un LLM.
- Un LLM réel passera exclusivement par `archifier-proxy` (D-017), binaire local, clé lue
  dans une variable d'environnement, désactivé par défaut.

### Conséquences

Positives :

- aucune fuite de secret par construction ;
- le produit reste honnête : l'absence d'IA est annoncée, pas simulée ;
- le chemin ChangeSet est déjà testé côté moteur.

Négatives, acceptées :

- pas de réponse générative au lot 1 ;
- l'utilisateur doit lancer un proxy local pour utiliser un LLM réel au MVP2 ;
- la recherche sémantique reste indisponible sans embeddings.

### Ce que cette décision ne couvre pas

Le choix du fournisseur LLM, la journalisation, la modération, le coût, la conformité RGPD
et l'hébergement du proxy au lot 3.

### Références

- `README.md`, section « Limites assumées du lot 1 ».
- `docs/technical-specifications-decisions.md`.
- `technical-specifications.md` §13.

---

## D-014 — Édition collaborative temps réel, sans serveur au MVP2

| | |
|---|---|
| Statut | Accepté pour le MVP2 |
| Date | 18 novembre 2026 |
| Remplace | La ligne « Édition collaborative CRDT — futur » du tableau « Après MVP1 » |
| Portée | Plan collaboratif uniquement (documentation, nom, layout, blocs de Story, commentaires, présence) |

### Contexte

Le MVP1 est mono-utilisateur de fait : la persistance locale ne partage rien. Le produit
cible est explicitement collaboratif (« référentiel collaboratif »), et le MVP2 doit
introduire l'édition simultanée **sans rendre un serveur obligatoire**, puisque le lot 2
reste une application statique dont la source de vérité est IndexedDB.

Deux exigences se contredisent en apparence : « plusieurs personnes éditent en même temps »
et « aucun serveur ». La sortie de ce dilemme est de séparer ce qui converge de ce qui doit
être arbitré.

### Décision

#### 1. Deux plans, deux algos

| Plan | Contenu | Sémantique |
|---|---|---|
| Gouvernance | domaines, éléments, relations, interfaces, versions, contrats, revues, ChangeSets | écriture unique, verrou optimiste `revision` + `If-Match`, `409` |
| Collaboration | documentation Markdown, `name`, layout de diagramme, blocs de Story, commentaires, présence | CRDT, convergence automatique |

Un contrat d'interface n'est pas un paragraphe : il exige une confirmation humaine
(`BR-010`, `FR-025`). Inversement, bloquer sur un `409` deux personnes qui tapent dans le
même document serait une faute d'ergonomie. Les deux plans ne partagent ni chemin
d'écriture, ni garantie.

**Conséquence dure** : le CRDT ne peut jamais créer un objet, publier une version ou
changer un statut de revue (`CR-002`).

#### 2. CRDT : Yrs (implémentation Rust de Yjs)

| Option | Verdict |
|---|---|
| **Yrs** | retenu — `Y.Text` éprouvé pour le texte riche, vecteurs d'état compacts, WASM natif |
| Automerge | repli si le spike échoue — modèle plus lourd, empreinte mémoire supérieure |
| Loro | écarté pour le MVP2 — écosystème plus jeune sur le texte |
| CRDT maison | refusé — réimplémenter un texte CRDT correct est un projet, pas une tâche |

**Porte de sortie du spike** (une journée, bloquante) :

1. un `Y.Text` de 20 000 caractères supporte 200 insertions concurrentes sans perte ;
2. l'encodage d'une frappe reste sous 2 Ko ;
3. le décodage d'un document de 20 000 caractères reste sous 30 ms ;
4. le bundle WASM augmente de moins de 900 Ko brut.

Si l'un de ces points échoue, on bascule sur Automerge et on documente l'écart. On ne
réécrit pas un CRDT maison.

#### 3. Transport : local d'abord

Un seul trait `SyncTransport`, trois implémentations :

| Implémentation | Statut | Moyen |
|---|---|---|
| `LocalBroadcastTransport` | **nominal MVP2** | `BroadcastChannel("archifier:collab")`, messages binaires |
| `InProcessTransport` | tests | canal en mémoire, ordre et partitions contrôlables |
| `WebSocketTransport` | préparé, non activé | relais réseau, même encodage |

`BroadcastChannel` donne une **vraie** co-édition entre deux fenêtres du même navigateur :
c'est la démonstration de `FR-036`, et elle ne dépend d'aucun serveur. Ses limites sont
assumées et affichées : même origine, même profil, aucune frontière de sécurité.

> **Amendement MVP2 (contrat C-03, `technical-specifications-lot2.md` §5).** Le canal
> exact est `archifier:collab:v1`. Le trait `SyncTransport` inclut `SubscriptionId`,
> `unsubscribe`, `peers` et `status` ; C-03 fait foi en cas de divergence avec ce tableau.

#### 4. Persistance

Un store IndexedDB dédié (`collab`), un enregistrement binaire par document
(`doc:<object_id>`), séparé du snapshot unique d'`D-011`. Le snapshot conserve la
documentation et le layout pour l'export, mais la **source de vérité** du texte et du
layout devient le document CRDT. Initialisation idempotente depuis le snapshot si le
document est absent.

#### 5. Fusion non conforme : signaler, jamais corriger

Un CRDT converge, il ne valide pas. Après application d'une mise à jour distante, le
moteur revalide la vue concernée. Une violation produit un diagnostic `MERGE_VIOLATION`
local, non persisté, et marque l'objet « non conforme » dans l'interface. **Aucune
suppression, aucune correction automatique** (`CR-003`, `FR-037`).

#### 6. Historique

Les rafales d'édition sont regroupées : une révision après 2 s d'inactivité, pas une par
frappe (`FR-038`). L'historique reste celui d'une action humaine.

### Conséquences

Positives :

- collaboration réelle disponible sans serveur, donc démontrable immédiatement ;
- le relais réseau est un ajout d'implémentation, pas une refonte ;
- la gouvernance conserve ses garanties fortes, sans compromis.

Négatives, acceptées :

- dépendance lourde (Yrs) et temps de démarrage à surveiller ;
- deux chemins d'écriture à maintenir, donc deux classes de tests ;
- un état convergé peut être métier-invalide : c'est signalé, pas empêché ;
- `BroadcastChannel` ne franchit ni le profil de navigateur ni la machine.

### Ce que cette décision ne couvre pas

Le relais réseau, l'authentification et l'autorisation du plan collaboratif, le chiffrement
de bout en bout, la conformité RGPD du contenu partagé, et la résolution **sémantique** des
conflits.

### Références

- `functional-specifications.md` — section « Collaboration temps réel (MVP2) », FR-031 à FR-039, CR-001 à CR-007.
- `technical-specifications.md` — §21.
- `technical-specifications-lot1-front-local.md` — D-011 (snapshot unique), D-012 (routage par fragment).

---

## D-015 — Transport de synchronisation : local d'abord, relais préparé

| | |
|---|---|
| Statut | **Accepté pour le MVP2** |
| Date | 18 novembre 2026 |
| Remplace | La ligne « D-015 — Transport de synchronisation » du tableau §20 de `technical-specifications.md`, qui n'était qu'une intention ; matérialise le contrat C-03 |
| Portée | Frontière entre le moteur collaboratif (`crates/collab`) et le canal de diffusion ; aucun choix d'écran, aucune persistance |
| Décisions liées | D-014 (CRDT Yrs), D-016 (port de dépôt) |

### Contexte

Le MVP2 doit satisfaire deux exigences qui semblent opposées :

- `FR-036` : la synchronisation entre deux fenêtres d'un même navigateur est le mode
  nominal, sans serveur ;
- `FR-039` : le relais réseau doit être préparé derrière un contrat unique, activable sans
  modifier les écrans.

L'état vérifié au 18/11/2026 est explicite : `docs/technical-specifications-decisions.md`
est absent, alors qu'D-015 est cité par le tableau §20 de `technical-specifications.md`
et attendu par la porte G1. Aucun code de transport n'existe.

Le risque à éviter est qu'un choix de medium (`BroadcastChannel`, WebSocket, canal de test)
remonte dans le moteur CRDT ou dans l'UI. Si le moteur connaît `BroadcastChannel`, le
relais réseau devient une refonte ; si l'UI connaît le WebSocket, le mode sans serveur
devient une option. Le transport doit donc être une frontière étroite, remplaçable, et
sans capacité métier.

Deux contraintes techniques bornent la décision :

- `NFR-017` interdit d'envoyer le document complet à chaque frappe ; le rattrapage doit
  être différentiel ;
- `BroadcastChannel` ne franchit ni l'origine, ni le profil de navigateur, ni la machine,
  et n'offre aucune frontière de sécurité. Ces limites sont assumées au MVP2.

### Décision

#### 1. Un seul trait, trois implémentations

Le contrat C-03 de `technical-specifications-lot2.md` §5 fait foi. Il ajoute au brouillon
du §21.4 de `technical-specifications.md` l'identifiant d'abonnement et le désabonnement,
nécessaires pour qu'une vue puisse s'inscrire et se retirer sans fuite.

```rust
pub type PeerId = String;          // identifiant de session, jamais persisté
pub type DocId = String;           // "doc:<ULID>"
pub type SubscriptionId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncStatus {
    Disconnected,
    Local,
    Connected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncMessage {
    Update { doc: DocId, from: PeerId, payload: Vec<u8> },
    StateVector { doc: DocId, from: PeerId, payload: Vec<u8> },
    Awareness { from: PeerId, payload: Vec<u8> },
}

pub trait SyncTransport {
    fn send(&self, message: SyncMessage) -> Result<(), SyncError>;
    fn subscribe(&self, on: Box<dyn Fn(SyncMessage) + 'static>) -> SubscriptionId;
    fn unsubscribe(&self, id: SubscriptionId);
    fn peers(&self) -> Vec<PeerId>;
    fn status(&self) -> SyncStatus;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SyncError {
    #[error("transport indisponible")]
    Unavailable,
    #[error("message trop volumineux : {0} octets")]
    TooLarge(usize),
    #[error("encodage invalide")]
    Encoding,
    #[error("transport fermé")]
    Closed,
}
```

Règles du trait :

- `send` ne bloque jamais l'UI et ne rend jamais une écriture locale dépendante du réseau.
  Un échec de `send` est signalé à l'appelant, mais ne défait jamais l'édition déjà
  appliquée au document CRDT.
- Une implémentation peut mettre en file un envoi ; la file est bornée. Un dépassement
  produit `SyncError::Unavailable`, jamais une croissance illimitée en mémoire.
- `subscribe` rend un identifiant stable. `unsubscribe` est idempotent : un identifiant
  inconnu est ignoré sans erreur.
- Un callback n'est jamais invoqué de façon réentrante depuis `send`, et aucun verrou
  interne n'est tenu pendant son exécution. Une exception ou un panic dans un abonné ne
  doit pas rendre le transport inutilisable pour les autres.
- `peers()` est une information **best effort** pour la présence ; ce n'est pas un registre
  d'autorisation. Il peut être vide alors que `status()` vaut `Local`.
- `status()` vaut `Local` pour `BroadcastChannel`, `Connected` pour un relais réellement
  ouvert, `Disconnected` sinon.

#### 2. Trois messages, aucun message de gouvernance

| Variante | `doc` | Contenu du `payload` | Persisté ? |
|---|---|---|---|
| `Update` | requis | encodage binaire Yrs v1, différentiel | oui, dans le store `collab` |
| `StateVector` | requis | vecteur d'état Yrs v1 | non, éphémère |
| `Awareness` | absent | JSON UTF-8 de présence (§6) | jamais (`CR-004`) |

- Le transport ne décode **pas** le `payload`. Il transporte une enveloppe et des octets ;
  le codec Yrs reste dans `crates/collab`. C'est ce qui permet de tester le transport sans
  CRDT et de changer d'implémentation sans changer d'encodage.
- Aucune donnée de gouvernance ne transite par ce canal (`CR-001`) : pas de version, pas
  de contrat, pas de statut de revue, pas de relation. Le seul contenu admis est celui du
  §3 de `technical-specifications-lot2.md`.
- `from` est le `PeerId` de la session émettrice. Il sert à ignorer son propre écho et à
  attribuer une présence ; il n'est jamais persisté, exporté ni projeté dans le snapshot.

#### 3. Enveloppe binaire versionnée

Tous les messages sont encodés dans une enveloppe binaire. Un canal ne doit jamais
interpréter un payload métier comme une structure de contrôle.

```text
magic      : 4 octets  "AFR1"
kind       : u8        1 = Update, 2 = StateVector, 3 = Awareness
doc_len    : u16 LE    longueur de doc_id en octets UTF-8 (0 pour Awareness)
doc        : doc_len octets
from_len   : u16 LE    longueur de peer_id en octets UTF-8
from       : from_len octets
payload_len: u32 LE
payload    : payload_len octets
```

Règles de validation, toutes sans panic :

- `magic` différent de `AFR1` ⇒ `SyncError::Encoding` ; un magic inconnu n'est jamais
  interprété comme une version future tolérante.
- `kind` inconnu ⇒ `SyncError::Encoding`. On échoue fermé, on n'ignore pas silencieusement.
- `doc_len = 0` est refusé pour `Update` et `StateVector` ; `doc` et `from` doivent être de
  l'UTF-8 valide. `from_len = 0` est refusé.
- Toute longueur qui déborde du tampon, tout octet final non consommé et tout dépassement
  d'entier ⇒ `SyncError::Encoding`.
- Limite dure : **1 Mio par message**. Au-delà ⇒ `SyncError::TooLarge(taille)`. Un `Update`
  de plus de 64 Kio est journalisé en mode debug, sans être refusé avant la limite dure.
- Aucune compression ni fragmentation au MVP2. Une évolution incompatible changerait le
  magic (`AFR2`), pas la sémantique d'un champ existant.
- Le décodage est déterministe et sans allocation proportionnelle à une longueur annoncée
  mais absente du tampon.

#### 4. `LocalBroadcastTransport` : le mode nominal

| Caractéristique | Valeur |
|---|---|
| Canal | `BroadcastChannel("archifier:collab:v1")` |
| Encodage | enveloppe binaire ci-dessus, `ArrayBuffer` / `Uint8Array` |
| `status()` | `Local` si le canal est ouvert, `Disconnected` sinon |
| Portée | même origine, même profil de navigateur, même machine |
| Sécurité | aucune frontière ; le canal est lisible par tout script de la même origine |

Règles :

- Le nom versionné `archifier:collab:v1` est le nom **canonique**. D-014 §3 cite la forme
  historique `archifier:collab` ; son amendement C-03 (18/11/2026) et le §5.2 du lot 2
  fixent `:v1`. `technical-specifications.md` §21.4 conserve encore la forme non versionnée.
  Le présent décision confirme `archifier:collab:v1` comme seule constante de canal.
- Seuls des messages binaires sont postés. Aucun objet structuré, aucun `Dataset`, aucun
  `ChangeSet`.
- L'émetteur ignore tout message dont `from` est son propre `PeerId`. `BroadcastChannel`
  ne renvoie normalement pas à l'émetteur, mais le transport ne dépend pas de cette
  garantie.
- Si `BroadcastChannel` est absent ou si le constructeur échoue, le transport passe en
  `Disconnected`. L'édition locale continue ; l'UI affiche « synchronisation inactive ».
  Aucun repli réseau n'est tenté.
- Le canal n'est ni une file durable, ni un journal : un message émis sans abonné est
  perdu. Le rattrapage par vecteur d'état (§7) est la seule compensation admise.
- `peers()` est dérivé des `Awareness` récents et des `from` observés, avec expiration.
  Aucun protocole de jointure ou de départ distinct n'est ajouté.
- L'UI affiche les limites : même origine, même profil, aucune sécurité. On ne présente
  jamais ce mode comme un partage distant.

#### 5. `InProcessTransport` : les tests, pas la production

`InProcessTransport` partage un bus en mémoire entre plusieurs instances et permet de
contrôler :

- l'ordre d'arrivée, y compris l'inversion et la duplication ;
- la perte de messages ;
- la partition et la reconnexion d'un pair ;
- le retard, sans attente murale : les tests avancent par étapes explicites ;
- l'expiration de présence.

Il sert aux tests de convergence, d'indépendance à l'ordre (`CR-006`), de rattrapage, de
partitions et de reprise hors ligne. Il n'est pas exposé à l'UI et ne constitue pas un
mode utilisateur. Ses aides de test (partition, perte, horloge) restent derrière
`#[cfg(test)]` ou une feature de test, jamais dans le chemin WASM de production.

#### 6. `WebSocketTransport` : préparé, non activé

- Le transport dépend d'un `RelaySocket` injecté (trait), pas d'une URL codée en dur. Le
  relais réel, l'authentification et la reconnexion sont du lot 3.
- Il utilise la **même** enveloppe, les mêmes `SyncMessage` et le même trait. Le remplacement
  de `LocalBroadcastTransport` ne change ni le moteur, ni la projection, ni les écrans.
- `status()` ne vaut `Connected` que si la socket est ouverte et la poignée de main
  terminée ; sinon `Disconnected`.
- Aucun chemin UI ne l'instancie. Aucun drapeau d'activation n'est exposé au MVP2. Un test
  d'architecture vérifie que `crates/ui` ne le mentionne pas.
- Les tests du MVP2 l'exercent contre un relais en mémoire pour prouver que le contrat est
  réellement médium-agnostique. Une socket réelle n'est pas nécessaire à la porte G4a.

#### 7. Rattrapage par vecteur d'état

```text
ouverture d'un document éditable
  └─ le pair envoie StateVector { doc, from, payload }
       └─ chaque pair qui possède le document répond
            Update { doc, from, payload = delta depuis le vecteur reçu }
                 └─ si le delta est vide, aucune réponse n'est envoyée
```

Règles :

1. Un `StateVector` ne reçoit jamais un autre `StateVector` en réponse : pas de boucle.
2. Les réponses sont coalescées par document et par tour de boucle ; un pair ne répond
   pas deux fois au même vecteur.
3. Un `Update` ne renvoie jamais le document complet à chaque frappe. La taille d'un lot
   reste bornée par `NFR-017`.
4. En cas de partition, les mises à jour locales restent dans le document et dans le store
   `collab`. À la reconnexion, l'échange de vecteurs suffit ; aucun journal de messages
   n'est rejoué.
5. Un `Update` appliqué deux fois est sans effet supplémentaire : l'idempotence vient du
   CRDT, pas du transport.
6. La présence n'est pas rattrapée. Un pair qui arrive attend le prochain battement
   (`Awareness` toutes les 10 s) ; il ne rejoue pas l'historique de présence.
7. Si le delta nécessaire dépasse 1 Mio, le transport rend `TooLarge`. Le message n'est ni
   tronqué ni fragmenté : l'UI signale que la synchronisation de ce document est impossible
   et le document local reste intact. Un découpage futur exigera une évolution d'enveloppe.

#### 8. Modes dégradés

| Situation | Comportement | Ce qui est préservé |
|---|---|---|
| `BroadcastChannel` absent | `Disconnected`, bandeau, édition locale seule | document local, flush IndexedDB |
| `send` échoue | erreur rendue à l'appelant, aucun rollback | édition locale, état CRDT |
| message illisible | message ignoré avec diagnostic de transport, jamais de panic | autres pairs, document local |
| pair en retard | rattrapage par `StateVector` | convergence, sans blocage UI |
| document trop volumineux | `TooLarge`, message explicite | document local, aucune perte silencieuse |
| relais non activé | aucun chemin réseau | mode nominal local |

Un transport indisponible ne bloque jamais l'édition locale. C'est une exigence produit,
pas une tolérance d'implémentation.

#### 9. Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Le transport ne connaît ni gouvernance ni structure du payload | `sync_transport_is_media_agnostic` |
| L'enveloppe fait un aller-retour exact | `envelope_roundtrip_is_exact` |
| Les magics, types et longueurs invalides sont refusés sans panic | `envelope_rejects_invalid_magic_and_lengths` |
| Deux fenêtres convergent par BroadcastChannel | `t7_02_two_windows_converge` |
| Le rattrapage par vecteur d'état ne renvoie que le delta | `t7_02_state_vector_catch_up` |
| Un `Update` reste borné | `t7_02_update_payload_is_bounded` |
| Le WebSocket respecte le même contrat | `ws_transport_uses_same_contract` |
| Le WebSocket n'est pas câblé dans l'UI | `ws_transport_is_not_wired_in_ui` |
| La présence n'est jamais persistée | `presence_is_never_persisted` |
| Un transport indisponible ne bloque pas l'édition | `transport_unavailable_does_not_block_local_edit` |

### Conséquences

#### Positives

- La collaboration réelle entre deux fenêtres est disponible sans serveur, donc
  démontrable dès le MVP2 (`FR-036`).
- Le relais réseau est un ajout d'implémentation derrière un contrat déjà testé, pas une
  refonte du moteur ni des écrans (`FR-039`).
- Le moteur CRDT ne dépend d'aucune API de navigateur ; il reste testable en natif.
- Les modes dégradés sont explicites et n'entraînent jamais de perte d'édition locale.

#### Négatives, acceptées

- `BroadcastChannel` ne franchit ni le profil, ni la machine, ni une frontière de sécurité.
- Le canal ne garantit ni l'ordre, ni la livraison, ni la durabilité ; le CRDT et le
  rattrapage compensent, mais un message perdu retarde la convergence jusqu'au prochain
  échange de vecteurs.
- Le plafond de 1 Mio rend un très gros delta impossible à rattraper en un message ; le
  comportement est explicite, mais imparfait.
- Le nom de canal versionné diverge de la forme historique d'D-014 §3 (amendée depuis)
  et de `technical-specifications.md` §21.4 (non aligné) ; le présent décision tranche en faveur
  de `:v1`.
- `WebSocketTransport` non activé est du code testé mais non observé en production : il
  peut diverger du futur relais réel.

### Ce que cette décision ne couvre pas

- L'implémentation et l'exploitation du relais réseau, son déploiement et sa supervision.
- L'authentification, l'autorisation et la révocation d'un pair sur le relais.
- Le chiffrement de bout en bout et la conformité RGPD du contenu partagé.
- Le partage entre profils de navigateur ou machines différentes.
- La politique de présence (battement, expiration, rendu), couverte par le contrat C-04.
- La fragmentation, la compression et le transport de documents dépassant la limite dure.
- Les garanties de livraison, d'ordre ou de reprise après crash du canal.

### Références

- `functional-specifications.md` — section « Collaboration temps réel (MVP2) », `FR-035`,
  `FR-036`, `FR-039`, `NFR-015` à `NFR-017`, `CR-001`, `CR-004`, `CR-006`.
- `technical-specifications.md` §20 (ligne D-015) et §21.4 (transport).
- `technical-specifications-lot2.md` §5 — contrat C-03 `SyncTransport`.
- `docs/backlog-mvp2.md` — T7-02, T7-07, décision O-05.
- D-014 — édition collaborative temps réel, CRDT Yrs.
- D-016 — port de dépôt et racine de composition.

---

## D-016 — Port de dépôt : le type `Repository` centralisé, sans trait séparé au MVP2

| | |
|---|---|
| Statut | **Accepté pour le MVP2** |
| Date | 18 novembre 2026 |
| Remplace | La formulation « toute l'UI passe par un trait unique `RepositoryPort` » de `technical-specifications-lot1-front-local.md` §2, **pour le MVP2 uniquement** |
| Portée | Frontière UI ↔ dépôt ↔ stockage |
| Décisions liées | D-011 (snapshot unique), D-014 (collaboration CRDT) |

### Contexte

L'addendum du lot 1 annonçait deux contrats :

1. un trait `RepositoryPort` unique, implémenté par `LocalRepository` puis par un futur `HttpRepository` ;
2. un type `WriteTx` comme point d'entrée unique d'écriture.

L'état vérifié au 18/11/2026 est différent :

- `RepositoryPort` **n'existe pas** comme trait. `archifier-ui` utilise `archifier_repo::Repository`, type concret, via `state::repo()`.
- `WriteTx` **n'existe pas** comme type. Le chemin d'écriture est `Repository::mutate`, privé, qui valide via `archifier-core` et `archifier-metamodel`, puis persiste atomiquement le snapshot.
- Aucune vue n'importe `idb`, `SnapshotStore` ou un moteur de stockage. Le seul point qui connaît `IdbStore` est `crates/ui/src/boot.rs`.
- Les 72 tests du baseline passent sans ce trait.

Deux options étaient possibles :

| Option | Contenu | Coût |
|---|---|---|
| **A** | Extraire un trait `RepositoryPort` en W1-00, faire retourner `Rc<dyn RepositoryPort>` à `state::repo()` | Refactor mécanique large (une quinzaine de fichiers de vues + signatures génériques à adapter), sans bénéfice fonctionnel immédiat |
| **B** | Acter que le type `Repository` **est** le port, centralisé par `state::repo()` | Aucun refactor, mais couplage de l'UI au type concret |

L'arbitrage du 18/11/2026 retient **l'option B**.

### Décision

#### 1. Le port est le type `Repository`

L'API publique de `archifier_repo::Repository` est le contrat de dépôt du MVP2. Elle est gelée pour la durée du lot 2 : un dev ne la modifie pas pour faire passer son propre code sans demande d'évolution à l'orchestrateur.

#### 2. Un seul point d'accès depuis l'UI

- `crates/ui/src/state.rs` expose `repo()` et reste le **seul** point d'accès de l'UI au dépôt.
- Aucune vue n'importe `archifier_repo::Repository`, `archifier_repo::idb`, `SnapshotStore` ou `CollabStore`.
- Les vues appellent `repo().méthode()` ; elles ne construisent jamais de dépôt.

#### 3. `boot.rs` est la racine de composition

`crates/ui/src/boot.rs` est la racine de composition **normale** et le seul fichier autorisé à connaître :

- `IdbStore` / `MemoryStore` pour le démarrage réel ;
- le repli en mémoire si IndexedDB est indisponible ;
- le chargement initial du snapshot.

**Exception anti-panic documentée.** `state::repo()` peut construire un dépôt vide en mémoire si `install` n'a pas encore eu lieu. Ce n'est pas une racine de composition fonctionnelle : c'est un garde de dernier recours pour qu'une vue ne panique jamais avant le montage. Le test `memory_fallback_is_documented_exception` vérifie que `MemoryStore` n'apparaît que dans `boot.rs` et `state.rs`.

Le lot 2 ajoute `CollabStore` et `IdbCollabStore` ; ils sont wired dans `boot.rs` et dans `crates/repo`, jamais dans une vue.

#### 4. Les frontières de stockage restent explicites

| Frontière | Rôle | Visible depuis l'UI ? |
|---|---|---|
| `SnapshotStore` | snapshot unique IndexedDB (D-011) | non |
| `CollabStore` (lot 2) | documents CRDT, store `collab` | non |
| `Repository` | index mémoire, règles, lectures, écritures de gouvernance, collaboration | oui, via `state::repo()` |

#### 5. `WriteTx` reste une cible de nommage, pas un type du MVP2

Le chemin d'écriture de gouvernance reste `Repository::mutate` :

```text
Repository::mutate
  ├─ validation archifier-core / archifier-metamodel
  ├─ mutation de l'index en mémoire
  ├─ réindexation
  └─ un enregistrement atomique du snapshot
```

Le nom `WriteTx` peut être introduit plus tard, lors du lot 3, si un adaptateur HTTP ou un journal d'écriture l'exige. Il ne sera pas ajouté « pour le nom » au MVP2.

#### 6. Pas d'extraction de trait en W1

W1 ne contient pas de lot « W1-00 extraction de `RepositoryPort` ». Les devs travaillent directement contre l'API publique de `Repository`. Toute demande d'évolution de cette API passe par l'orchestrateur.

### Conséquences

#### Positives

- Aucun refactor large avant la dette du lot 1 ; le baseline de 72 tests reste la référence.
- Le risque de fusion entre devs diminue : `state.rs` et `boot.rs` restent les seuls points de couture.
- La règle opérationnelle qui compte est préservée : **aucune vue n'accède au stockage**.
- Le lot 2 peut ajouter `CollabStore` sans toucher aux vues.

#### Négatives, acceptées

- L'UI est couplée au type concret `Repository` ; un futur `HttpRepository` ne sera pas substituable par simple changement de type.
- La formulation « trait unique » de l'addendum lot 1 n'est plus vraie littéralement. Elle est amendée par le présent décision.
- Un adaptateur futur devra soit exposer la même API publique, soit être caché derrière une façade évaluée dans une décision ultérieur.

#### Mesures de compensation

1. **Test d'architecture** `ui_views_do_not_touch_storage` : aucune occurrence de `indexed_db`, `local_storage`, `idb`, `SnapshotStore`, `CollabStore`, `Repository::new` ou `archifier_repo::Repository` dans `crates/ui/src/views/**`.
2. **Test d'architecture** `idb_store_is_only_known_by_boot` : `IdbStore` n'apparaît que dans `boot.rs` et `crates/repo`.
3. **Test d'architecture** `memory_fallback_is_documented_exception` : `MemoryStore` n'apparaît que dans `boot.rs` et `state.rs` (repli anti-panic).
4. **Revue de porte** : toute nouvelle méthode publique de `Repository` utilisée par l'UI est ajoutée avec un test et documentée dans le contrat de dépôt.
5. **Interdiction maintenue** : une vue ne reçoit jamais un `Rc<dyn SnapshotStore>`, un handle IndexedDB ou un `Repository` construit localement.

### Ce que cette décision ne couvre pas

- L'adaptateur HTTP du lot 3 et la substitution d'implémentation.
- L'authentification et l'autorisation du dépôt.
- La migration du snapshot vers un serveur.
- Le nom `WriteTx` et sa future extraction.

### Références

- `technical-specifications-lot1-front-local.md` §2 — contrat initial `RepositoryPort`.
- `technical-specifications.md` §21.1 — chemin d'écriture `CollabEdit`.
- `technical-specifications-lot2.md` §15 — contrat C-08 mis à jour.
- `docs/backlog-mvp2.md` — décision O-01.
- D-011 — snapshot unique IndexedDB.
- D-014 — collaboration CRDT.

---

## D-017 — Proxy LLM local : optionnel, sans clé dans le bundle

| | |
|---|---|
| Statut | **Proposé pour W6** |
| Date | 18 novembre 2026 |
| Remplace | Aucune décision ; précise l'invariant 3 de `technical-specifications-lot2.md` §0 et le point T2-04 du backlog |
| Portée | Frontière entre l'application statique et un fournisseur LLM ; binaire local uniquement |
| Décisions liées | D-016 (port de dépôt), D-018 (contrats externes) |

### Contexte

Le MVP2 doit pouvoir utiliser un LLM réel sans jamais embarquer de clé d'API dans
l'application statique. `MockProvider` reste le mode par défaut et suffit aux cinq recettes
annoncées ; le LLM réel est un **plus**, pas une dépendance de fonctionnement.

Trois contraintes du produit se conjuguent :

1. l'application est un bundle WASM statique, servi depuis un serveur de fichiers ; tout ce
   qui est dans `pkg/` est public ;
2. `NFR-013` interdit que les journaux contiennent des prompts sensibles par défaut ;
3. `NFR-011` limite le contexte envoyé au strict nécessaire.

Un appel direct du navigateur au fournisseur exposerait la clé à `pkg/`, à `localStorage`,
aux outils de développement et à toute extension de navigateur. Un serveur applicatif
central serait contraire à l'invariant « aucun serveur de données ». La seule voie
compatible est un **binaire local optionnel**, démarré explicitement par l'utilisateur,
qui détient la clé hors du navigateur.

Le proxy n'est pas un composant de sécurité contre un poste compromis : un processus local
malveillant peut lire l'environnement du même utilisateur. Il protège contre la fuite
**accidentelle** de la clé dans le dépôt, le bundle, les exports ou les sauvegardes.

### Décision

#### 1. Un crate et un binaire séparés

| Élément | Décision |
|---|---|
| Nom | `archifier-proxy` |
| Forme | binaire Rust local, crate séparé (`crates/proxy`) |
| Port | **8787**, fixe |
| Dépendance de `archifier-ui` | **jamais** |
| Présence dans `pkg/` | **jamais** |
| Bind | `127.0.0.1` uniquement, jamais `0.0.0.0` |
| Démarrage | explicite, manuel ; aucun lancement automatique par l'UI |

Le port 8787 est fixe pour que la configuration de l'UI soit prévisible. Si le port est
occupé, le binaire échoue avec un message clair et un code de sortie non nul ; il ne
bascule pas silencieusement sur un autre port.

#### 2. La clé vient de l'environnement, et de nulle part ailleurs

Nom canonique proposé : `ARCHIFIER_PROXY_API_KEY`.

Règles :

- la clé est lue **une fois au démarrage** depuis la variable d'environnement ;
- aucun argument de ligne de commande, aucun fichier de configuration, aucune valeur par
  défaut, aucun prompt interactif ;
- si la variable est absente ou vide, le binaire **refuse de démarrer** (code de sortie
  non nul, message qui ne contient pas la clé). L'UI traite l'absence de proxy comme le
  mode dégradé, pas comme une erreur bloquante ;
- la clé n'est jamais écrite sur disque, jamais incluse dans une réponse, jamais renvoyée
  au navigateur, jamais placée dans une URL ou un query string ;
- elle n'apparaît ni dans `Debug`, ni dans un message d'erreur, ni dans un journal ; le
  proxy ne journalise pas les en-têtes entrants ou sortants ;
- elle est utilisée uniquement pour construire l'en-tête d'authentification de l'appel
  sortant vers le fournisseur, côté serveur ;
- elle n'est jamais lue par `archifier-ui`, ni exposée par une variable `VITE_*`, ni
  stockée dans `localStorage`, `sessionStorage`, IndexedDB, le snapshot ou un export.

Aucun secret n'est requis pour utiliser le proxy depuis l'UI : le proxy est le seul
détenteur de la clé. Le fait qu'il écoute sur la boucle locale est la seule barrière
d'accès, et elle est explicitement insuffisante pour un déploiement distant.

#### 3. CORS limité à l'origine de l'application

| Réglage | Valeur |
|---|---|
| Origine autorisée | `http://127.0.0.1:4173` **exactement** |
| Origine `http://localhost:4173` | refusée (origine distincte) |
| Origine absente | admise uniquement pour `GET /health`, jamais pour une complétion |
| Wildcard `*` | interdit |
| `Access-Control-Allow-Credentials` | absent ; aucun cookie, aucune session |
| Méthodes | `GET`, `POST`, `OPTIONS` |
| En-têtes autorisés | `content-type`, `accept` |
| Préflight | répondu, avec `Vary: Origin` |

Une requête d'une autre origine reçoit un refus explicite (403) sans en-tête CORS. Le
proxy ne « complète » jamais une origine par une autre : `localhost` et `127.0.0.1` sont
deux origines différentes, même si elles désignent la même machine. Si le serveur de
développement change de port, l'allowlist doit être modifiée par un changement explicite,
pas élargie à `*`.

Le bind loopback et l'allowlist CORS sont deux barrières indépendantes. Aucune des deux ne
suffit seule.

#### 4. Aucun prompt journalisé par défaut

- Les journaux par défaut contiennent uniquement : horodatage, méthode, chemin, statut,
  latence, modèle demandé, nombre de jetons si le fournisseur le renvoie, identifiant de
  requête local.
- Les corps de requête et de réponse, les prompts, les complétions, les pièces jointes et
  les en-têtes d'authentification ne sont **jamais** journalisés.
- W6 n'implémente aucun mode qui journalise les prompts. Un futur mode de débogage
  explicite, local et documenté exigerait une décision distinct ; il ne serait jamais actif par
  défaut.
- Les erreurs renvoyées à l'UI sont normalisées : code, message court, identifiant de
  requête. Elles ne recopient ni le prompt, ni la réponse du fournisseur, ni la clé.
- Le proxy est sans état : aucun historique de conversation, aucun cache de prompt, aucune
  base locale. Le flux de réponse est relayé, pas conservé.

#### 5. Désactivé si absent, jamais requis

| Situation | Comportement |
|---|---|
| Proxy non démarré | mode `MockProvider`, bandeau « proxy local indisponible », aucune complétion réseau |
| Proxy démarré sans clé | refus de démarrer ; l'UI le voit comme absent |
| Proxy démarré avec clé | disponible après activation explicite de l'utilisateur |
| Proxy arrêté en cours de session | l'appel en cours échoue proprement ; retour au mode dégradé, sans perte de travail |

- L'UI ne contacte pas le proxy au démarrage. Elle ne fait aucune requête réseau tant que
  l'utilisateur n'a pas activé le mode LLM réel.
- À l'activation, une seule vérification `GET /health` est permise. En cas d'échec, l'UI
  affiche le mode dégradé et ne réessaie pas en boucle.
- Aucune télémétrie, aucun ping périodique, aucune requête de découverte réseau.
- Le proxy n'est jamais une condition de démarrage, de chargement ou d'export de
  l'application.

#### 6. Surface réseau minimale

| Route | Rôle | Clé requise | Origine requise |
|---|---|---|---|
| `GET /health` | disponibilité et version du protocole | non | oui, sauf diagnostic local sans `Origin` |
| `POST /v1/chat` | complétion en streaming | oui, côté serveur | oui, allowlist exacte |

- Le corps de requête est limité (plafond proposé : 1 Mio) et le flux de réponse est
  relayé sans mise en mémoire intégrale.
- Un délai d'expiration borne chaque appel ; le proxy n'ouvre pas de connexion persistante
  vers le fournisseur au-delà de la requête.
- La requête de l'UI ne peut pas désigner une URL amont arbitraire : l'adresse du
  fournisseur est fixée par la configuration du proxy, jamais par le corps de la requête.
  Cela évite de transformer le proxy en relais SSRF.
- Le modèle demandé fait partie de la requête ; le proxy ne décide pas à la place de l'UI
  et ne propose pas de liste de modèles.

#### 7. Interdictions vérifiées par des tests

| Interdiction | Test |
|---|---|
| Aucune clé dans le bundle | `proxy_reads_key_from_env`, `no_key_like_string_in_pkg` |
| Aucune clé dans `localStorage` / `sessionStorage` | `no_key_in_browser_storage` |
| CORS non élargi | `proxy_cors_is_restricted` |
| Aucun prompt dans les journaux | `proxy_does_not_log_prompts` |
| Absence du proxy = mode dégradé | `proxy_is_disabled_when_absent` |
| Le proxy n'est pas une dépendance de l'UI | `proxy_is_not_a_ui_dependency` |
| Aucune requête réseau au démarrage | `no_network_before_explicit_activation` |

Le test `no_key_like_string_in_pkg` cherche les motifs `sk-`, `Bearer ` et
`ARCHIFIER_PROXY_API_KEY` dans `pkg/`. Il ne remplace pas une revue, mais il attrape la
fuite la plus probable.

### Conséquences

#### Positives

- La clé ne peut pas fuir par le bundle, un export ou une sauvegarde de l'application.
- Le mode par défaut reste entièrement local et fonctionnel sans proxy.
- Le proxy est un crate séparé : il n'alourdit ni le WASM, ni le temps de démarrage.
- La surface réseau est petite, loopback, à origine unique, et sans état.
- L'absence de journalisation des prompts respecte `NFR-013` par construction.

#### Négatives, acceptées

- L'utilisateur doit démarrer un binaire et définir une variable d'environnement : ce
  n'est pas une expérience « clé en main ».
- L'origine exacte `127.0.0.1:4173` est rigide ; `localhost` ou un autre port sont refusés.
- L'absence de journal de prompt rend le diagnostic d'une réponse de mauvaise qualité plus
  difficile ; on préfère cette gêne à une fuite.
- Le proxy n'est pas un composant multi-utilisateur, ni un service distant, ni une
  frontière de sécurité contre un poste compromis.
- Le port fixe peut entrer en conflit avec un autre outil local ; l'échec est explicite,
  mais l'utilisateur doit libérer le port.

### Ce que cette décision ne couvre pas

- Le choix du fournisseur, la liste des modèles, la qualité des réponses et la facturation.
- La rotation, la révocation et le stockage durable de la clé.
- Le déploiement distant, le TLS, l'authentification multi-utilisateur et le quota.
- La politique de contenu, le filtrage, la modération et la conformité des prompts.
- La journalisation d'audit des appels LLM (acteur, objet, décision).
- Le mode de débogage qui afficherait un prompt ; il exigerait une décision dédié.
- Les embeddings, le RAG et tout stockage vectoriel.

### Références

- `functional-specifications.md` — `NFR-011`, `NFR-012`, `NFR-013`.
- `technical-specifications-lot2.md` §0 invariant 3 et §14.2 — proxy `archifier-proxy`.
- `docs/backlog-mvp2.md` — T2-04, porte G6, périmètre W6 `crates/proxy/**`.
- `prompts/mvp2-kickoff.md` §10 — interdiction de simuler une IA sans le dire.
- D-016 — port de dépôt et frontière UI / stockage.

---

## D-018 — Contrats externes : OpenAPI et AsyncAPI, brut conservé et export reproductible

| | |
|---|---|
| Statut | **Accepté pour W1a et W5** |
| Date | 18 novembre 2026 |
| Remplace | Aucune décision ; matérialise le contrat C-09 et précise les §10 et §11 de `technical-specifications-lot2.md` |
| Portée | Import, conservation, empreinte, diff et export des contrats OpenAPI et AsyncAPI |
| Décisions liées | D-016 (port de dépôt), D-019 (cycle de vie des interfaces) |

### Contexte

Le MVP1 conserve un `contract_snapshot` normalisé, mais pas le document d'origine. Cette
perte a deux conséquences :

- un export ne peut pas restituer les extensions, commentaires, ancres et choix de
  présentation du document importé ;
- l'idempotence d'un réimport repose sur une normalisation dont la stabilité n'est pas
  prouvée.

Le MVP2 doit importer OpenAPI 3.0, 3.1 et 3.2, ainsi qu'AsyncAPI 2.x et 3.x, en JSON comme
en YAML, sans transformer l'outil en compilateur de spécifications. Il doit aussi garantir
qu'un même document ne crée pas une nouvelle version à chaque import, et que deux exports
d'une même révision sont identiques octet à octet (`NFR-009`).

Trois tensions doivent être tranchées explicitement :

1. **fidélité vs normalisation** : conserver le brut et produire un modèle normalisé sont
   deux besoins différents, pas deux implémentations du même besoin ;
2. **idempotence vs extensions** : si l'export ajoute des `x-architecture-*`, un réimport
   naïf calcule une autre empreinte et croit à un nouveau contrat ;
3. **contrat vs référentiel** : un canal AsyncAPI ou un chemin OpenAPI n'est pas un objet
   de la palette ; le contrat reste un document, pas une nouvelle classe de référentiel.

### Décision

#### 1. Trois champs additifs, aucun changement d'identité

```rust
pub struct InterfaceVersion {
    // … champs existants, inchangés …
    #[serde(default)]
    pub contract_format: Option<ContractFormat>,
    #[serde(default)]
    pub contract_raw: Option<String>,
    #[serde(default)]
    pub contract_hash: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContractFormat {
    OpenApi30,
    OpenApi31,
    OpenApi32,
    AsyncApi2,
    AsyncApi3,
}
```

- Les trois champs sont **additifs** et `serde(default)` : un snapshot existant désérialise
  avec `None`, sans migration de numéro et sans réécriture.
- `contract_snapshot` reste le modèle normalisé utilisé par le diff et l'export généré.
  `contract_raw` conserve le texte exact du document importé.
- Aucun identifiant d'interface, de version, de domaine ou de relation n'est dérivé du
  contrat ni de son empreinte. `contract_hash` n'est jamais une clé primaire.
- Une version publiée reste immuable : un contenu différent produit une **proposition** de
  nouvelle version, jamais une réécriture silencieuse de la version existante (`BR-010`).

#### 2. Formats et détection de version

| Famille | Versions acceptées | Détection | Refus |
|---|---|---|---|
| OpenAPI | 3.0.x, 3.1.x, 3.2.x | champ racine `openapi` | `OAS-001` |
| AsyncAPI | 2.x, 3.x | champ racine `asyncapi` | `ASYNC-001` |
| Swagger 2.0, OpenAPI 4+, AsyncAPI 1.x/4+ | aucune | — | `OAS-001` / `ASYNC-001` |
| Document illisible, ambigu ou non conforme au format déclaré | — | — | `OAS-002` / `ASYNC-002` |

Règles :

- La version est détectée sur le **contenu**, pas sur l'extension du fichier ni sur un
  choix de l'utilisateur.
- Un document qui contient à la fois `openapi` et `asyncapi` est ambigu et refusé
  (`OAS-002` ou `ASYNC-002` selon la famille attendue), même si l'un des deux champs est
  vide.
- Les versions `-rc`, `-beta` et les versions d'un majeur non listé sont refusées : on
  n'importe pas un contrat dont la sémantique n'est pas stabilisée.
- Le format retenu est stocké dans `contract_format`. Il est cohérent avec
  `Interface.contract_type` : `OpenApi` pour OpenAPI, `Event` pour AsyncAPI.

#### 3. Le document brut est conservé tel quel

- `contract_raw` contient le texte **exact** reçu : mêmes espaces, mêmes commentaires,
  même ordre de clés, mêmes fins de ligne (`LF` ou `CRLF`), mêmes extensions `x-*`.
- Le texte est stocké en UTF-8. Un BOM UTF-8, un encodage UTF-16 ou un encodage non UTF-8
  est refusé à l'import (`OAS-002` / `ASYNC-002`) : accepter puis retirer un BOM rendrait
  la promesse « même texte » ambiguë. Le refus est explicite, jamais silencieux.
- Un import YAML ne doit contenir qu'**un seul document**. Les flux multi-documents
  (`---` répétés) sont refusés (`ASYNC-002` / `OAS-002`) : l'empreinte d'un flux n'a pas
  de sens unique.
- Les balises personnalisées et les constructions qui ne se projettent pas en JSON sont
  refusées. Les ancres et alias YAML standard sont résolus ; les limites anti-abus
  s'appliquent (plafond proposé : 2 Mio de texte, profondeur 128).
- Aucun `$ref` externe n'est résolu, ni par HTTP, ni par fichier. Un `$ref` non résolu
  produit `OAS-030` / un statut « inconnu » au diff, jamais une requête réseau. Cela évite
  un SSRF et rend l'import reproductible hors ligne.
- Le brut est affiché comme du **texte**, jamais injecté comme HTML. Il n'est ni exécuté,
  ni interprété par un moteur de template.

#### 4. Empreinte canonique SHA-256

`contract_hash` est l'empreinte SHA-256, en 64 caractères hexadécimaux minuscules, de la
forme canonique du document. Le `sourceFingerprint` de la spécification fonctionnelle
correspond à ce champ ; il n'existe pas deux empreintes concurrentes. Forme canonique :

```text
document brut
  └─ décodage JSON ou YAML vers un modèle de données JSON
       └─ suppression récursive des clés réservées « x-architecture-* »
            └─ canonicalisation JSON (RFC 8785, JCS)
                 └─ SHA-256 sur les octets UTF-8
```

Règles :

- La canonicalisation trie les clés d'objet, supprime les espaces insignifiants et fixe la
  représentation des nombres et des chaînes selon RFC 8785. Deux documents YAML et JSON
  sémantiquement identiques produisent la même empreinte.
- Le namespace `x-architecture-*` est **réservé à Archifier** et exclu de l'empreinte, à
  tous les niveaux. C'est ce qui rend l'aller-retour export → réimport idempotent : les
  extensions ajoutées par l'export ne créent pas un nouveau contrat.
- Toutes les autres extensions `x-*` sont incluses dans l'empreinte. Deux documents qui
  diffèrent par une extension métier sont deux contrats différents.
- L'empreinte est une **identité de contenu**, pas une signature, pas une preuve
  d'authenticité et pas une autorisation. Une collision SHA-256 n'est pas traitée comme un
  risque opérationnel au MVP2.
- L'idempotence est évaluée par le couple `(contract_format, contract_hash)` à l'échelle
  du référentiel. Si l'empreinte est déjà connue, l'import renvoie l'interface et la version
  existantes (`OAS-050`) et ne crée rien. La réutilisation d'une interface par un autre
  domaine est une opération d'attachement par identifiant, pas un réimport.

#### 5. Import : proposer, jamais publier

```text
lire le texte
  └─ détecter le format et la version
       └─ parser et normaliser vers contract_snapshot
            └─ calculer contract_hash
                 ├─ empreinte déjà connue → OAS-050, aucun changement
                 └─ empreinte nouvelle → proposition de version + diff
                      └─ confirmation utilisateur → écriture de gouvernance
```

- `serde_yaml_ng 0.10` est le parseur YAML approuvé en G1. JSON est traité par le parseur
  JSON du workspace ; si le contenu n'est pas du JSON strict, on tente YAML.
- Un import ne publie jamais une version, ne clôt jamais une revue et ne modifie jamais un
  statut (`CR-002`). Il produit une proposition qui passe par le verrou optimiste et la
  confirmation humaine (`BR-010`).
- `OAS-050` n'est pas une erreur : c'est un no-op idempotent. L'UI peut afficher
  « document déjà importé » et proposer l'interface et la version existantes.
- Une empreinte déjà connue ne crée ni interface, ni version, ni attachement. Pour réutiliser
  une interface dans un autre domaine, on attache l'interface par son identifiant, on ne
  réimporte pas son contrat.
- Les doublons de clés YAML sont refusés. En JSON, la règle du parseur est documentée et
  le brut reste la référence en cas d'ambiguïté.

#### 6. Export : deux modes, deux garanties

| Mode | Source | Extensions `x-architecture-*` | Garantie |
|---|---|---|---|
| **Brut** | `contract_raw` | non ajoutées | identique octet à octet au document importé |
| **Normalisé** | `contract_snapshot` | ajoutées | identique octet à octet pour une même révision |

**Export brut.** Il restitue `contract_raw` sans reformatage. Il est refusé si le brut est
absent (snapshot MVP1) ; l'UI explique alors que seul l'export normalisé est disponible. Il
ne prétend pas ajouter les extensions d'Archifier : ce serait changer le document.

**Export normalisé.** Il est réservé aux interfaces éligibles (§8) et produit :

- un JSON UTF-8, clés triées lexicalement à tous les niveaux, indentation de 2 espaces,
  fins de ligne `LF`, saut de ligne final ;
- aucune date d'export, aucun nom d'hôte, aucun numéro de build, aucun identifiant de
  session ;
- les extensions `x-architecture-*` suivantes, valeurs issues du modèle :

| Extension | Valeur |
|---|---|
| `x-architecture-interface-id` | identifiant de l'interface |
| `x-architecture-version-id` | identifiant de la version |
| `x-architecture-domain-id` | domaine responsable |
| `x-architecture-logical-key` | clé logique de l'interface |
| `x-architecture-version` | version sémantique de l'interface |
| `x-architecture-generated-by` | constante `archifier`, sans version ni horodatage |

Deux exports normalisés de la même révision sont identiques, y compris sur deux machines
et deux builds différents. Toute donnée volatile qui entrerait dans le document est
considérée comme un défaut, pas comme une commodité.

Le modèle normalisé ne couvre que les champs connus. Les extensions `x-*` inconnues, les
commentaires et les constructions non modélisées ne sont garantis que par l'export brut.
L'UI ne doit donc pas présenter l'export normalisé comme une copie fidèle.

#### 7. AsyncAPI : même contrat, sémantique événementielle

- `Interface.contract_type = Event`, `contract_format = AsyncApi2 | AsyncApi3`.
- Même conservation que OpenAPI : `contract_raw`, `contract_snapshot`, `contract_hash`.
- Le modèle normalisé couvre `info`, `servers`, `channels`, `operations`, `messages`,
  `schemas`, `security` et les bindings connus. Les bindings inconnus restent dans le brut.
- La détection de version lit `asyncapi`. Les erreurs sont `ASYNC-001` (version non
  supportée), `ASYNC-002` (document illisible ou ambigu) et `ASYNC-003` (identifiant de
  canal, d'opération ou de message dupliqué).
- Aucun canal, message ou schéma ne devient un objet du référentiel. La palette, la
  recherche d'objets et les relations n'en contiennent aucune trace.
- L'export normalisé est reproductible et porte les mêmes `x-architecture-*`. Il est refusé
  pour une interface qui n'est pas événementielle (`ASYNC-060`, code proposé par cette décision).

#### 8. Aucun faux document pour une interface non concernée

| Interface | OpenAPI | AsyncAPI |
|---|---|---|
| `Application` + `contract_type = OpenApi` | autorisé | refusé |
| `Application` ou `Technical` + `contract_type = Event` | refusé | autorisé |
| `Business`, quel que soit le contrat | refusé (`OAS-060`) | refusé (`ASYNC-060`) |
| `contract_type` `None` ou `Other` | refusé | refusé |
| `Technical` + `contract_type = OpenApi` | refusé (`OAS-060`) | refusé |

Un export refusé est un **résultat explicite**, pas un document vide, pas un document
synthétique et pas un fichier nommé `.yaml` sans contenu. L'UI désactive l'action et
explique la règle. C'est l'application directe de la spécification fonctionnelle : on ne
fabrique pas un faux OpenAPI pour une interface business ou un faux AsyncAPI pour une
interface qui n'est pas événementielle.

#### 9. Diff et rupture

- Le diff est calculé sur les `contract_snapshot` normalisés, jamais sur le texte brut.
  Deux documents identiques mais formatés différemment ne produisent pas de faux diff.
- `OAS-001` à `OAS-003` couvrent les erreurs de format et les doublons d'`operationId` ;
  `OAS-010` à `OAS-014` classent les ruptures ; `OAS-020` et `OAS-021` les changements
  compatibles ; `OAS-030` et `OAS-031` les cas inconnus.
- Une rupture exige une confirmation explicite (`BR-010`, `OAS-040`). Elle n'est jamais
  appliquée parce que « le diff est vert ».
- Un `$ref` non résolu reste « inconnu » ; il n'est jamais traité comme compatible par
  défaut.
- Le diff AsyncAPI suit la même règle : suppression de canal ou de message = rupture ;
  ajout de champ optionnel = compatible ; `$ref` non résolu = inconnu.

#### 10. Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| OpenAPI 3.0, 3.1 et 3.2 sont détectés | `oas_import_3_0_3_1_3_2` |
| Le brut est conservé exactement | `oas_raw_document_is_preserved` |
| L'import est idempotent par empreinte | `oas_import_is_idempotent_by_fingerprint` |
| Une empreinte connue ne crée pas une seconde interface | `same_fingerprint_does_not_create_second_interface` |
| L'export normalisé est reproductible | `oas_export_is_byte_reproducible` |
| L'export est refusé hors HTTP applicatif | `oas_export_refuses_non_http_interface` |
| L'export brut est identique au brut importé | `oas_raw_export_is_byte_identical` |
| Les extensions Archifier ne changent pas l'empreinte | `contract_hash_ignores_archifier_extensions` |
| YAML et JSON du même document partagent l'empreinte | `yaml_and_json_share_fingerprint` |
| AsyncAPI 2.x et 3.x sont détectés | `asyncapi_version_is_detected` |
| AsyncAPI conserve le brut et exporte de façon reproductible | `asyncapi_import_preserves_raw`, `asyncapi_export_is_reproducible` |
| Un `$ref` externe n'est jamais récupéré | `external_ref_is_never_fetched` |
| Le brut n'est jamais interprété comme HTML | `contract_raw_is_never_rendered_as_html` |
| Un snapshot sans brut reste lisible | `snapshot_without_contract_raw_deserializes` |

### Conséquences

#### Positives

- Un contrat importé peut être restitué tel quel, extensions et commentaires compris.
- L'idempotence ne dépend ni du formatage, ni du format JSON/YAML, ni des extensions
  ajoutées par Archifier.
- L'export normalisé est reproductible entre runs, machines et builds (`NFR-009`).
- Aucun faux document n'est produit pour une interface non HTTP ou non événementielle.
- L'import est hors ligne et sans `$ref` réseau, donc sans SSRF ni dépendance à un serveur
  distant.
- Les snapshots existants restent lisibles : les trois champs sont additifs.

#### Négatives, acceptées

- Le snapshot grossit du texte brut complet ; le plafond de 2 Mio et le quota IndexedDB
  deviennent des limites d'usage réelles.
- Maintenir deux exports (brut et normalisé) et deux garanties est plus coûteux qu'un seul
  chemin, mais c'est la seule façon d'être à la fois fidèle et reproductible.
- L'export normalisé perd les extensions inconnues et les commentaires ; c'est documenté et
  l'export brut reste disponible.
- La canonicalisation RFC 8785 sur un document issu de YAML demande une conversion
  prudente des scalaires, des dates et des ancres ; le brut reste la référence en cas de
  doute.
- Refuser un BOM, un flux multi-documents ou une balise personnalisée est une rigidité
  assumée ; elle évite des empreintes ambiguës.
- `ASYNC-003` et `ASYNC-060` sont proposés par cette décision et doivent être ratifiés avec le jeu
  de codes de la W5.

### Ce que cette décision ne couvre pas

- La validation sémantique complète d'OpenAPI ou d'AsyncAPI, la génération de code, les
  serveurs mock et les tests de conformité.
- La résolution des `$ref` externes, les registres de schémas et les catalogues d'API.
- La signature, la provenance, la confiance et le scan de secrets dans les contrats.
- Les formats binaires (protobuf, Avro), GraphQL et les extensions propres à un fournisseur.
- Le versionnement sémantique des interfaces et la politique de rupture, couverts par
  D-019.
- La compression ou la déduplication du brut dans IndexedDB.
- L'import d'un contrat comme source d'objets de référentiel : les canaux et messages
  restent dans le document.

### Références

- `functional-specifications.md` — import/export OpenAPI, `FR-012`, `FR-020`, `FR-021`,
  `BR-010`, `NFR-009`, section « Statut d'ArchiMate 4 » pour la frontière des notations.
- `technical-specifications-lot2.md` §0.1 (dépendances approuvées), §10 (OpenAPI),
  §11 (AsyncAPI), décision D-06/D-07.
- `docs/backlog-mvp2.md` — T1-01 à T1-03, T4-02, contrat C-09.
- D-016 — écriture de gouvernance par `Repository`, jamais par une vue.
- D-019 — cycle de vie, dépréciation et politique de rupture.

---

## D-019 — Cycle de vie des interfaces : dépréciation, retrait et notifications dérivées

| | |
|---|---|
| Statut | **Proposé pour W5** |
| Date | 18 novembre 2026 |
| Remplace | Aucune décision ; matérialise les décisions D-08/D-09 et le §12 de `technical-specifications-lot2.md` |
| Portée | `InterfaceVersion`, fenêtres temporelles, politique de rupture, centre de notifications local |
| Décisions liées | D-016 (écriture de gouvernance), D-018 (contrats et diff) |

### Contexte

`InterfaceVersion` possède déjà `available_from`, `available_until`, `breaking_change`,
`supersedes_version_id` et un statut éditorial `DRAFT | PUBLISHED | WITHDRAWN`. Les règles
existantes sont claires :

- `BR-001` : une version publiée définit `available_from` et `available_until` ;
- `BR-002` : `available_until > available_from` ;
- `BR-007` : le statut éditorial est distinct du statut temporel ;
- `BR-009` : plusieurs versions coexistent pendant une migration ;
- `BR-010` : une rupture est marquée puis confirmée par l'utilisateur.

Il manque la dimension **planifiée** du retrait : savoir qu'une version est dépréciée,
quand elle sera retirée, par quoi elle est remplacée, et ce qu'il advient d'une rupture
pendant cette fenêtre. Il manque aussi un centre de notifications qui signale les
échéances sans introduire un workflow d'approbation, explicitement refusé par le produit.

Deux pièges doivent être évités :

1. ajouter un statut `DEPRECATED` au statut éditorial, ce qui mélangerait `BR-007` et
   créerait une transition d'état à maintenir ;
2. persister des notifications ou des acquittements dans le snapshot, ce qui en ferait des
   données partagées, exportées et éventuellement synchronisées par la CRDT.

La dépréciation est une **propriété temporelle déclarée** de la version, pas un statut
éditorial. Les notifications sont des **faits dérivés** de l'état courant et de l'horloge,
pas des objets du référentiel.

### Décision

#### 1. Champs additifs, portés par `InterfaceVersion`

```rust
pub struct InterfaceVersion {
    // … champs existants, inchangés …
    #[serde(default)]
    pub deprecation: Option<DeprecationPolicy>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeprecationPolicy {
    #[serde(with = "time::serde::rfc3339")]
    pub announced_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub retirement_at: OffsetDateTime,
    pub replacement_version_id: Option<ObjectId>,
    pub breaking_policy: BreakingPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BreakingPolicy {
    Announce,
    RequireConfirmation,
    Forbid,
}
```

- `deprecation` est `Option` et `serde(default)` : un snapshot existant désérialise avec
  `None`, sans migration de numéro et sans réécriture.
- `breaking_policy` n'a pas de valeur par défaut à l'intérieur de `DeprecationPolicy` :
  dès qu'une dépréciation est déclarée, la politique est explicite (`IFACE-013`).
- Aucun champ n'est ajouté au `RepositoryObject` ni à `Interface`. La dépréciation est
  celle d'une **version**, pas celle de l'interface entière.
- Aucun statut `DEPRECATED` n'est ajouté à `PublicationStatus`. Le statut éditorial reste
  `DRAFT`, `PUBLISHED` ou `WITHDRAWN`, et le statut temporel reste calculé (`BR-007`).

#### 2. Sémantique temporelle

Les fenêtres existantes sont semi-ouvertes : `[available_from, available_until)`. Un
`None` signifie « pas de borne ». La dépréciation ajoute une fin planifiée :

```text
fin_effective = min(available_until si défini, retirement_at)
fenêtre_effective = [available_from, fin_effective)
période_de_dépréciation = [announced_at, retirement_at)
```

Règles :

- `retirement_at` est le premier instant où la version n'est **plus disponible** ; la borne
  est exclusive, comme `available_until`.
- `announced_at` est l'instant où la dépréciation est annoncée et devient visible. Il peut
  précéder `available_from` (version planifiée dont le retrait est déjà annoncé).
- `announced_at` doit être **strictement antérieur** à `retirement_at`. Une annonce et un
  retrait au même instant relèvent d'un retrait éditorial (`WITHDRAWN`), pas d'une
  dépréciation planifiée.
- `retirement_at >= available_from` lorsqu'`available_from` est défini (`IFACE-010`).
- `retirement_at <= available_until` lorsqu'`available_until` est défini (`IFACE-011`).
  Pour une version publiée, `BR-001` garantit qu'il l'est. Pour un brouillon, la règle ne
  s'applique que si la borne existe.
- Une date de retrait dans le passé est acceptée pour un import historique : elle décrit
  un fait, elle ne déclenche aucune suppression.
- Les comparaisons se font en UTC. Les dates sont sérialisées en RFC 3339 avec offset ;
  aucun calcul en heure locale, aucun effet de changement d'heure.
- Le passage de `retirement_at` ne change **aucun** champ persisté. Il change uniquement
  le statut temporel dérivé et les notifications.

#### 3. Politique de rupture

`breaking_change` reste le fait : la version contient une rupture, détectée manuellement ou
par le diff de contrat. `breaking_policy` est la **réponse autorisée** à ce fait pendant la
fenêtre de dépréciation. `BR-010` s'applique dans tous les cas : la rupture est marquée et
confirmée par l'utilisateur ; aucune politique ne rend une rupture silencieuse.

| Politique | Rupture autorisée ? | Confirmation requise | Effet |
|---|---|---|---|
| `Announce` | oui | confirmation standard `BR-010` | la rupture est annoncée dans le centre de notifications |
| `RequireConfirmation` | oui, après confirmation renforcée | `BR-010` + confirmation nominative des consommateurs impactés | sans confirmation, la publication de la rupture est refusée (`IFACE-013`) |
| `Forbid` | non | aucune confirmation ne suffit | toute rupture est refusée pendant `[announced_at, retirement_at)` (`IFACE-013`) |

Précisions :

- `Announce` ne veut pas dire « rupture automatique ». C'est le régime actuel, rendu
  visible : `BR-010` reste la porte.
- `RequireConfirmation` ajoute une confirmation qui nomme les consommateurs impactés, ou
  qui déclare explicitement qu'aucun consommateur n'est déclaré. Un simple « OK » générique
  ne suffit pas. Cette confirmation est une action de publication, pas un workflow
  persistant : aucun statut « en attente » n'est stocké.
- `Forbid` impose de publier une **nouvelle version** (ou une nouvelle interface) plutôt
  que de casser la version dépréciée. Une rupture déjà publiée avant `announced_at` n'est
  pas réécrite : la politique ne vaut que pour les publications suivantes.
- Une version sans `deprecation` conserve le régime `BR-010` standard. L'absence de
  politique n'est pas une politique `Announce` implicite.
- `replacement_version_id` est indépendant de `BreakingPolicy` : une dépréciation peut
  annoncer un remplaçant sans imposer de rupture.

#### 4. Cohérence des fenêtres et du remplacement

| Code | Règle | Conséquence |
|---|---|---|
| `IFACE-010` | `announced_at < retirement_at` et `retirement_at >= available_from` (si défini) | erreur de validation |
| `IFACE-011` | `retirement_at <= available_until` (si défini) | erreur de validation |
| `IFACE-012` | `replacement_version_id` existe, appartient à la même interface, n'est pas la version elle-même, et la chaîne de remplacement est acyclique | erreur de validation |
| `IFACE-013` | une rupture sur une version dépréciée exige une politique explicite ; `Forbid` refuse, `RequireConfirmation` exige la confirmation | publication refusée |
| `IFACE-014` | une version dépréciée encore consommée sans acquittement local est signalée | notification |
| `IFACE-015` | un consommateur orphelin est signalé | notification |
| `IFACE-016` | une rupture non consommée par les consommateurs de la version précédente est signalée | notification |

Précisions :

- « Consommateur orphelin » : `consumer_object_id` absent ou archivé, `consumer_domain_id`
  absent, ou version cible absente. C'est un lien cassé, pas une faute de l'utilisateur.
- « Rupture non consommée » : une version `breaking_change = true` est publiée, et au moins
  un consommateur de la version précédente (désignée par `supersedes_version_id` ou par la
  chaîne de remplacement) n'a pas déclaré consommer la nouvelle. Le signal est informatif ;
  il ne bloque ni la publication ni le retrait.
- Un remplacement non publié à `retirement_at` ne rend pas la fenêtre invalide, mais produit
  une notification : le retrait laisserait un trou de couverture.
- L'absence de `replacement_version_id` n'est pas une erreur : une version peut être retirée
  sans successeur. Elle est signalée si la version est encore consommée, pas comme une
  incohérence de fenêtre.
- Les fenêtres de dépréciation de deux versions peuvent se chevaucher : `BR-009` autorise
  explicitement la coexistence pendant une migration. Aucune règle n'interdit ce
  chevauchement.
- Aucune règle n'oblige à retirer une version à `retirement_at`. La date est une
  planification, pas un déclencheur d'archivage.

#### 5. Statut dérivé, jamais persisté

Le statut éditorial et les dates restent les seules données stockées. L'UI et les
notifications calculent :

| Notion dérivée | Calcul | Persisté ? |
|---|---|---|
| `deprecated` | `now >= announced_at && now < fin_effective` | non |
| `retirement_due` | `now >= announced_at` et `retirement_at - now <= 30 jours` et `now < retirement_at` | non |
| `retired` | `now >= fin_effective` | non |
| `replacement_missing` | un remplacement est déclaré, mais absent, archivé ou non disponible à `retirement_at` | non |

- Le seuil de 30 jours est une constante de produit proposée, révisable par mesure ou par
  décision UX. Il n'est pas stocké dans le snapshot.
- `TemporalStatus` existant (`SCHEDULED | ACTIVE | EXPIRED`) est calculé à partir de la
  fenêtre effective, donc de `retirement_at` lorsqu'il est défini. Une version dépréciée
  encore active reste `ACTIVE` ; elle n'invente pas un quatrième statut temporel.
- Aucune tâche de fond, aucun réveil planifié, aucun job de minuit ne change l'état. Le
  calcul se fait à l'ouverture de l'écran, à la demande, et reste déterministe pour une
  même horloge.

#### 6. Centre de notifications : dérivé, sans workflow

Le centre de notifications est une **liste calculée** :

| Notification | Source | Acquittable localement |
|---|---|---|
| Dépréciation annoncée | `announced_at <= now < retirement_at` | oui |
| Retrait proche | `retirement_due` | oui |
| Version retirée | `retired` | oui |
| Version dépréciée encore consommée | `IFACE-014` | oui |
| Consommateur orphelin | `IFACE-015` | oui |
| Rupture non consommée | `IFACE-016` | oui |
| Remplacement indisponible au retrait | `replacement_missing` | oui |

Règles :

- Aucune notification n'est un objet du snapshot, une ligne de base, un `ChangeSet` ou un
  événement persisté. La liste est recalculée depuis le snapshot et `now`.
- L'ordre est déterministe : échéance croissante, puis code de règle, puis identifiant.
- Aucun workflow d'approbation, aucun statut « approuvé », aucun « en attente de
  validation », aucune transition à maintenir.
- Une notification ne bloque jamais une publication, un retrait ou un export. Elle informe.
- Une notification ne modifie jamais l'objet source : acquitter n'est pas approuver, et
  masquer n'est pas corriger.
- L'UI affiche le code de règle, l'objet concerné, l'échéance et un lien vers la fiche. Les
  notifications ne sont ni exportées, ni incluses dans un snapshot, ni projetées.

#### 7. Acquittements strictement locaux

- Les acquittements et masquages sont stockés dans le store IndexedDB `local_state`
  (décision D-08), additif, séparé du snapshot et du store `collab`.
- Ils ne sont jamais exportés, jamais synchronisés par la CRDT, jamais envoyés à un pair et
  jamais inclus dans une sauvegarde de référentiel.
- La clé d'acquittement contient `rule_code`, `version_id` et une empreinte du fait
  (révision de l'objet, date d'échéance, ensemble des consommateurs). Si le fait change, la
  clé change : la notification réapparaît. Un acquittement ne masque pas une nouvelle
  rupture.
- Un changement de profil de navigateur, de poste ou de stockage local réaffiche les
  notifications. C'est cohérent avec leur nature locale.
- L'acquittement n'a ni auteur, ni horodatage exporté, ni valeur d'audit. Ce n'est pas une
  décision de gouvernance.

#### 8. Écriture de gouvernance uniquement

- `DeprecationPolicy` est écrite par `Repository::mutate`, avec `revision` et `If-Match` ;
  un conflit produit `409` et le dialogue recharger / comparer / forcer.
- Aucune variante de `CollabEdit` ne peut créer, modifier ou retirer une dépréciation. La
  CRDT ne change jamais un statut de revue, une version ou une rupture (`CR-001`,
  `CR-002`).
- Une modification de politique est une révision d'objet comme une autre : elle est
  historisée, attribuée à un utilisateur et jamais silencieuse.
- Les champs sont additifs : aucune migration de snapshot n'est nécessaire, aucun numéro
  de version de snapshot n'est consommé.
- Une proposition de `ChangeSet` peut regrouper plusieurs dépréciations, mais chaque
  version est validée séparément et l'écriture reste une écriture de gouvernance unique.

#### 9. Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Les fenêtres de retrait sont cohérentes | `lifecycle_retirement_window_is_consistent` |
| Une politique est obligatoire dès qu'une dépréciation existe | `breaking_policy_is_required` |
| Le remplacement existe et appartient à la même interface | `replacement_version_must_exist` |
| Une chaîne de remplacement cyclique est refusée | `replacement_cycle_is_refused` |
| `Forbid` refuse une rupture pendant la fenêtre | `forbid_policy_refuses_breaking_change` |
| `RequireConfirmation` exige une confirmation nominative | `require_confirmation_names_consumers` |
| Une version dépréciée encore consommée est signalée | `deprecated_version_still_consumed_is_reported` |
| Un consommateur orphelin est signalé | `orphan_consumer_is_reported` |
| Une rupture non consommée est signalée | `unconsumed_breaking_change_is_reported` |
| La dépréciation ne change pas le statut éditorial | `deprecation_does_not_change_publication_status` |
| L'acquittement est local et non exporté | `notification_ack_is_local_and_not_exported` |
| L'acquittement ne modifie pas la source | `notification_ack_does_not_mutate_source` |
| Un snapshot sans dépréciation reste lisible | `snapshot_without_deprecation_deserializes` |
| La dépréciation n'est jamais accessible par la CRDT | `deprecation_policy_is_governance_only` |

### Conséquences

#### Positives

- Une version peut annoncer sa fin de vie, son remplaçant et sa politique de rupture sans
  créer un nouveau statut ni une nouvelle machine à états.
- Les notifications sont recalculables, donc jamais désynchronisées d'un snapshot restauré
  ou importé.
- L'acquittement local ne pollue ni le référentiel, ni les exports, ni la synchronisation.
- `BR-007` est préservé : la dépréciation est temporelle, pas éditoriale.
- `BR-009` est préservé : plusieurs versions peuvent se chevaucher pendant une migration.
- Aucune migration de snapshot n'est nécessaire.

#### Négatives, acceptées

- L'absence de notification persistée signifie qu'une notification peut réapparaître après
  un changement de poste ou de profil. C'est le prix de la nature locale.
- Le seuil de 30 jours est arbitraire et devra être validé par l'usage.
- `RequireConfirmation` ajoute une étape UX qui peut être perçue comme lourde ; elle est
  réservée aux versions dépréciées qui cassent.
- Les règles `IFACE-014` à `IFACE-016` sont informatives : un utilisateur peut ignorer une
  alerte et retirer une version encore consommée. Le produit ne l'empêche pas.
- Une date de retrait dans le passé ne déclenche rien : un import historique peut produire
  une notification « déjà retiré » sans action automatique.

### Ce que cette décision ne couvre pas

- Le workflow d'approbation formel, les rôles et les circuits de validation, refusés au
  MVP2.
- L'archivage automatique, la suppression d'une version ou la migration forcée des
  consommateurs.
- La politique de versionnement sémantique et la numérotation des versions.
- Le contenu du diff de contrat et la classification des ruptures, couverts par D-018.
- La synchronisation multi-utilisateur des acquittements et des notifications.
- Les notifications par e-mail, webhook ou canal externe.
- La conformité RGPD des journaux de notification.

### Références

- `functional-specifications.md` — `FR-008`, `FR-013`, `FR-027`, `BR-001`, `BR-002`,
  `BR-007`, `BR-009`, `BR-010`, `NFR-001`, `NFR-002`.
- `technical-specifications-lot2.md` §12 — politique de cycle de vie et centre de
  notifications ; décisions D-08 et D-09.
- `docs/backlog-mvp2.md` — T4-01, T4-03, T4-04.
- D-016 — `Repository::mutate`, verrou optimiste et frontière de stockage.
- D-018 — import, diff et rupture de contrat.

---

## D-020 — Virtualisation du canvas : culling par viewport, sans dépendance

| | |
|---|---|
| Statut | **Proposé pour W7** |
| Date | 18 novembre 2026 |
| Remplace | Aucune décision ; précise la décision D-008 du §20 de `technical-specifications.md` et le §16 de `technical-specifications-lot2.md` |
| Portée | Rendu SVG des diagrammes ; performance de navigation, pas de persistance |
| Décisions liées | D-014 (layout collaboratif) ; `technical-specifications-lot2.md` §3.3 (viewport local) |

### Contexte

`NFR-007` exige une navigation interactive sur un diagramme de 500 représentations sans
blocage perceptible. Le rendu est SVG : chaque nœud, arête, libellé et marqueur est un
élément DOM. À 500 nœuds, le coût de création, de mise en page et de peinture devient le
facteur limitant, avant même les calculs de layout.

Le produit dispose déjà d'une intention forte : « SVG, culling au-delà de 200 nœuds »
(D-008 du §20). Elle mélange deux mécanismes distincts :

- le **culling** : ne pas monter ce qui n'est pas visible ;
- le **niveau de détail** (LOD) : simplifier ce qui est visible.

Le MVP2 doit trancher quand chacun s'applique, sans ajouter de bibliothèque de
virtualisation. Une dépendance de virtualisation générique est calibrée pour des listes
linéaires, pas pour un graphe 2D avec pan, zoom, sélection et arêtes. Elle ajouterait du
poids au bundle et une abstraction à contourner pour les arêtes.

La contrainte la plus importante est ailleurs : **le layout reste la source de vérité**.
La virtualisation ne doit jamais déplacer, supprimer ou réécrire un nœud. Elle décide
seulement de ce qui est monté dans le DOM.

### Décision

#### 1. Culling par viewport, avec marge

- Le viewport est un rectangle en coordonnées monde, dérivé du pan et du zoom courants.
- Une marge fixe de **200 unités monde** est ajoutée de chaque côté. Elle évite le
  clignotement d'un nœud qui entre ou sort au bord pendant un pan lent.
- Un nœud est monté si son rectangle (`x`, `y`, `w`, `h`) intersecte le viewport élargi.
- Un nœud sélectionné, survolé ou ayant le focus est **toujours** monté, même hors
  viewport.
- Les voisins directs d'un nœud sélectionné sont montés, même hors viewport : le halo de
  sélection et les arêtes incidentes restent cohérents. « Direct » signifie une arête
  incidente, sans transitivité.
- Le culling est recalculé à chaque frame de pan, de zoom ou de déplacement, dans un
  `requestAnimationFrame`. Il n'y a pas de recalcul par nœud lors d'une frappe ou d'une
  édition de documentation.

#### 2. Arêtes : une règle simple, une limite assumée

- Une arête est montée si au moins une de ses extrémités est montée.
- Une arête dont les **deux** extrémités sont hors viewport n'est pas montée, même si son
  tracé traverse le viewport. C'est la règle explicite du §16.
- Une arête sélectionnée est toujours montée, ainsi que ses deux extrémités.
- Les libellés d'arête suivent la règle de leur arête et le niveau de détail (§3).

La limite est réelle : une arête longue qui traverse l'écran entre deux nœuds hors champ
disparaît. Elle est acceptée au MVP2 parce qu'elle est rare dans les diagrammes produits et
qu'elle évite de calculer l'intersection de chaque courbe avec le viewport. Un correctif
par boîte englobante d'arête est possible plus tard, mais il changera cette règle et devra
être mesuré : il remonterait justement les arêtes les plus longues, donc les plus coûteuses.

#### 3. Niveau de détail au-delà de 200 nœuds

| Nombre total de nœuds du diagramme | Libellés | Marqueurs secondaires |
|---|---|---|
| ≤ 200 | tous les libellés visibles | tous |
| > 200 | libellés du nœud sélectionné, survolé ou focalisé uniquement | réduits aux stéréotypes essentiels |

- Le seuil porte sur le **nombre total de nœuds du layout**, pas sur le nombre de nœuds
  visibles. Il est donc stable pendant un pan et ne provoque pas de bascule en rafale.
- Le LOD ne supprime jamais un nœud qui passe le culling : il simplifie son rendu.
- Les libellés d'arête suivent la même règle : sélection, survol, focus.
- Il n'y a que deux niveaux au MVP2. Un troisième niveau (mode « déplacement » sans aucun
  libellé) n'est ajouté que si la mesure l'exige.
- Le survol et le focus sont des états transitoires : ils ne sont ni persistés, ni
  synchronisés, ni exportés.

#### 4. Aucune dépendance de virtualisation

- Le culling est un calcul de rectangles et d'intersections, pas une bibliothèque.
- Aucune dépendance de type `react-virtualized`, `tanstack-virtual`, `virtual-scroller` ou
  équivalent n'est ajoutée. Le bundle reste sous le budget de 4 Mio gzip.
- Aucun moteur Canvas 2D ou WebGL n'est introduit au MVP2. Le rendu reste SVG, conformément
  à D-008.
- Les nœuds montés conservent des clés stables : un pan ne doit pas recréer les nœuds déjà
  visibles ni perdre leur focus.
- Le pan et le zoom s'appliquent à un groupe de transformation, pas en recalculant les
  coordonnées de chaque nœud.
- La liste des nœuds à monter est dérivée du layout à chaque frame ; aucun cache persistant
  de visibilité n'est écrit dans le snapshot ni dans IndexedDB.

#### 5. Le layout reste la source de vérité

La virtualisation est **purement un rendu**. Elle ne doit jamais :

- modifier `DiagramLayout.nodes`, `edges` ou `annotations` ;
- supprimer un nœud ou une arête du modèle ;
- changer un identifiant, une position ou une taille ;
- influencer un calcul de validation, de recherche, de diff ou d'export.

Le pan et le zoom mettent à jour le viewport local ; ils ne modifient ni les nœuds, ni les
arêtes, ni le layout persisté.

Conséquences directes :

- l'export SVG, l'impression et la génération Markdown utilisent le **layout complet**,
  jamais le sous-ensemble monté ;
- la recherche et le fil d'Ariane parcourent le layout complet ; sélectionner un résultat
  hors viewport force son montage et centre la vue avant de lui donner le focus ;
- les tests de convergence CRDT et de projection ignorent le culling : ils lisent le
  layout, pas le DOM ;
- le viewport est un état local de fenêtre : il n'est jamais un champ du document CRDT.
  S'il est présent dans `DiagramLayout` pour la compatibilité ou l'export, il n'est ni
  projeté ni synchronisé (`technical-specifications-lot2.md` §3.3 ; D-014 §3 pour la
  frontière du plan collaboratif).

#### 6. Accessibilité et navigation clavier

- Le focus clavier ne dépend pas de la présence DOM : la navigation parcourt le modèle,
  puis force le montage du nœud cible avant de le focaliser.
- Un nœud focalisé est toujours monté, même hors viewport.
- L'ordre de tabulation suit le modèle ou l'ordre visuel documenté, pas l'ordre d'insertion
  dans le DOM virtualisé.
- L'interface annonce le nombre de nœuds hors viewport dans une zone de résumé accessible,
  sans prétendre qu'ils sont absents du diagramme.
- Un utilisateur de lecteur d'écran ne doit pas croire que le diagramme ne contient que les
  nœuds montés : le résumé et la navigation vers le modèle complet corrigent cette
  impression.

#### 7. Budgets et dégradation

| Mesure | Cible | Méthode |
|---|---|---|
| 500 nœuds | 60 fps en pan, zoom et déplacement | trace Chromium sur la machine de référence G7 |
| Frame p95 | ≤ 16,7 ms | mesure sur 2 s d'interaction continue |
| Frame maximale | ≤ 50 ms | aucune frame longue pendant l'interaction |
| Ouverture de fiche | < 100 ms | mesure locale |
| Recherche | < 50 ms | mesure locale |

Ordre de dégradation si le budget casse :

1. réduire les libellés au sélectionné / survolé / focus, même sous 200 nœuds ;
2. masquer les marqueurs secondaires et les ombres ;
3. masquer les libellés d'arête ;
4. réduire la marge de préchargement ;
5. documenter l'écart et demander un arbitrage : aucune dépendance de virtualisation n'est
   ajoutée sans décision.

On ne dégrade jamais en retirant des nœuds du **layout**. Le pire cas d'un nœud très
connecté (halo et voisins nombreux) est mesuré explicitement ; s'il casse le budget, la
règle de voisinage est plafonnée par une révision de cette décision.

#### 8. Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Seuls les nœuds visibles sont montés | `culling_renders_only_visible_nodes` |
| Le nœud sélectionné et ses voisins restent montés | `selected_node_and_neighbors_stay_mounted` |
| Une arête avec une extrémité visible est rendue | `edge_with_one_visible_endpoint_is_rendered` |
| Une arête avec deux extrémités hors viewport n'est pas rendue | `edge_with_both_endpoints_hidden_is_not_rendered` |
| Le LOD réduit les libellés au-delà de 200 nœuds | `lod_reduces_labels_above_200_nodes` |
| Le culling ne modifie pas le layout | `culling_does_not_mutate_layout` |
| L'export utilise le layout complet | `export_uses_full_layout` |
| Le focus force le montage d'un nœud hors viewport | `focus_forces_offscreen_node_mount` |
| Le pan ne recrée pas les nœuds visibles | `pan_preserves_mounted_node_identity` |
| Aucune dépendance de virtualisation n'est ajoutée | `no_virtualization_dependency` |
| 500 nœuds restent interactifs | `canvas_500_nodes_is_responsive` |

### Conséquences

#### Positives

- Le coût DOM suit la surface visible, pas la taille totale du diagramme.
- Aucune dépendance nouvelle, donc pas de poids de bundle ni d'abstraction à contourner.
- Le layout reste l'unique source de vérité : export, recherche, validation et CRDT ne
  dépendent pas du rendu.
- Le comportement est déterministe et testable par des rectangles, sans horloge ni
  bibliothèque externe.
- Le LOD est simple : deux niveaux, un seuil stable, des états transitoires non persistés.

#### Négatives, acceptées

- Une arête qui traverse le viewport entre deux nœuds hors champ n'est pas rendue. C'est
  une limite visuelle assumée.
- Les nœuds hors viewport n'existent pas dans le DOM : les tests E2E et l'accessibilité
  doivent passer par le modèle, pas par un sélecteur DOM naïf.
- Le halo de sélection et les voisins directs peuvent surcharger le rendu d'un nœud très
  connecté ; ce cas est mesuré et pourra être plafonné.
- Le seuil de 200 nœuds est une discontinuité visible : les libellés apparaissent et
  disparaissent d'un coup au passage du seuil.
- La mesure de 60 fps dépend de la machine de référence ; elle n'est pas une garantie sur
  tout poste.

### Ce que cette décision ne couvre pas

- L'algorithme de layout automatique et le routage des arêtes.
- Le rendu Canvas 2D ou WebGL, une scène 3D ou un moteur de graphe externe.
- La mini-carte, le zoom sémantique et le rendu hors écran.
- L'export SVG complet, l'impression et la génération Markdown, qui utilisent le layout
  complet mais ont leurs propres budgets.
- La synchronisation du viewport entre fenêtres : il est local
  (`technical-specifications-lot2.md` §3.3).
- La sélection de texte, l'édition inline et les interactions riches dans le canvas.
- Les tests de performance sur matériel bas de gamme.

### Références

- `functional-specifications.md` — `NFR-007`, navigation de diagramme à 500 représentations.
- `technical-specifications.md` §20 — décision D-008 (SVG, culling) ; §21 pour la
  collaboration et le viewport local.
- `technical-specifications-lot2.md` §16 — virtualisation et budgets.
- `docs/backlog-mvp2.md` — T6-02, `canvas_500_nodes_is_responsive`, décision D-10.
- `technical-specifications-lot2.md` §3.3 — `DiagramLayout.viewport` interdit en CRDT.
- D-014 — le layout est collaboratif, le viewport ne l'est pas.

---

## D-021 — Migration de métamodèle ArchiMate 3.2 → 4.x : infrastructure sans classe inventée

| | |
|---|---|
| Statut | **Proposé pour W2** |
| Date | 18 novembre 2026 |
| Remplace | Aucune décision ; précise le §13 de `technical-specifications-lot2.md` et supersède la formulation du fichier de mapping du §5 de `technical-specifications.md` |
| Portée | Fichier de mapping, diagnostic de compatibilité, rapport de couverture ; aucune migration automatique |
| Décisions liées | D-016 (écriture de gouvernance pour une future application) |

### Contexte

La spécification fonctionnelle est explicite : la cible produit est ArchiMate 4, mais
**aucun métamodèle ArchiMate 4 ne doit être inventé**. Au 18 novembre 2026, le constat du
17 novembre 2026 reste valable : The Open Group ne publie pas de spécification ArchiMate 4
stable. Le profil effectivement chargé est `archimate:3.2`, avec 42 classes et 11 relations
au début de W2.

Le MVP2 doit donc préparer la migration sans la simuler :

- un fichier de mapping doit exister et être chargeable ;
- un diagnostic doit dire, pour chaque objet, s'il est compatible, mappé, non mappé ou à
  revoir ;
- aucune classe `archimate:4.*` ne doit être déclarée dans un profil chargeable ;
- les identifiants doivent survivre à toute migration future.

Deux formulations coexistent dans les documents existants :

| Source | Chemin | Schéma |
|---|---|---|
| `technical-specifications.md` §5 | `profiles/mappings/archimate-3.2_to_4.x.toml` | `[[element_map]] from/to`, `[[relation_map]] from/to`, `[unmapped] policy = "keep" \| "block"` |
| `technical-specifications-lot2.md` §13 | `crates/metamodel/mappings/archimate-3.2-to-4.x.toml` | `source_profile`, `target_profile`, `status`, `classes = []`, `default_policy = "preserve"` |

Le présent décision retient la seconde forme, plus récente et cohérente avec l'arborescence
réelle des crates. Le chemin et le schéma du §5 sont supersédés.

Le risque principal n'est pas technique, il est documentaire : un développeur zélé déclare
« juste une classe temporaire » pour tester la palette, et le produit se met à prétendre
connaître un standard qui n'existe pas. La porte doit échouer avant ce scénario.

### Décision

#### 1. La cible est une étiquette, pas un profil chargeable

- Le profil source normative reste `archimate:3.2`. C'est le seul profil ArchiMate
  enregistré dans `MetamodelRegistry` au MVP2.
- `archimate:4.x` est un **identifiant de cible** dans le fichier de mapping. Il n'est pas
  enregistré comme profil, ne fournit aucune classe, aucune relation, aucune règle et
  n'alimente ni la palette ni l'inspecteur.
- Aucune classe, aucun `metaclass`, aucun identifiant d'élément ne commence par
  `archimate:4` dans un profil chargeable. Un test échoue si c'est le cas.
- Aucune classe 4 « temporaire », « de test » ou « derrière un feature flag » n'est admise.
  Le test d'architecture ne connaît pas d'exception.
- La palette et l'inspecteur continuent de lire le profil au runtime (T3-05) : ajouter une
  classe 3.2 dans un TOML suffit, sans modification de code. Ce mécanisme ne sert pas à
  déclarer une classe 4.

#### 2. Un fichier unique, vide par construction

Chemin canonique :

```text
crates/metamodel/mappings/archimate-3.2-to-4.x.toml
```

Contenu initial et unique état valide au MVP2 :

```toml
# Mapping ArchiMate 3.2 → 4.x.
# Aucune classe cible n'est inventée : The Open Group n'a pas publié de
# spécification 4.x stable. Ce fichier est une infrastructure, pas un métamodèle.

source_profile = "archimate:3.2"
target_profile = "archimate:4.x"
status = "unpublished"
default_policy = "preserve"

classes = []
relations = []
```

Forme d'une entrée future, volontairement vide de tout identifiant cible :

```toml
# classes = [
#   { from = "<clé de classe source déclarée dans archimate:3.2>",
#     to = "<clé de classe cible publiée par The Open Group>",
#     review = "required" },
# ]
```

Règles du fichier :

- `source_profile` doit valoir `archimate:3.2` ; `target_profile` doit valoir
  `archimate:4.x`.
- `status` doit valoir `unpublished`. Toute autre valeur est refusée au chargement tant que
  la cible n'est pas publiée.
- `default_policy` doit valoir `preserve`. L'ancienne valeur `block` est refusée : elle
  impliquerait de supprimer ou de bloquer un objet non mappé, contraire à la préservation
  des identifiants et à l'esprit de `CR-003`.
- `classes` et `relations` sont des tableaux. Au MVP2, ils sont vides.
- Une entrée `from` dupliquée est refusée. Une entrée sans `to` est refusée. Une entrée
  `to` qui ne correspond à aucune classe du profil cible est refusée dès que ce profil
  existe.
- Le chargement refuse les champs inconnus : une faute de frappe dans un mapping ne doit
  pas être ignorée silencieusement.
- Un fichier non vide est refusé tant que le profil cible n'est pas enregistré.
  « Enregistrer un profil » est un acte normatif, pas une commodité de développement.

#### 3. Le mapping est une donnée, pas un profil ni du code

- Le mapping ne crée aucune classe, ne modifie aucune règle de relation et ne remplace pas
  le profil source.
- Il ne contient pas de code exécutable, pas d'expression, pas de script. C'est une table
  de correspondance déclarative.
- Il ne duplique pas les libellés, glyphes, couches ou propriétés : ceux-ci restent dans le
  profil cible, lorsqu'il existera.
- Le charger ne modifie pas `MetamodelRegistry`, ne change pas le profil par défaut de la
  notation et n'affecte pas les objets existants.
- Le mapping est versionné avec le code, relu comme une ressource normative et couvert par
  des tests. Ce n'est pas un réglage utilisateur.

#### 4. Diagnostic en lecture seule

Le diagnostic prend un snapshot, le profil source, le mapping et, si disponible, le profil
cible. Il produit un rapport par objet et par relation, sans jamais écrire.

Statuts, par ordre de priorité :

| Statut | Signification | Condition |
|---|---|---|
| `requires_review` | une décision humaine est nécessaire | cible non publiée, mapping marqué `review = "required"`, risque sémantique (changement de couche, classe abstraite devenue concrète, règle de relation incompatible), ou relation dont une extrémité est à revoir |
| `mapped` | une correspondance explicite et valide existe | entrée `classes` valide, classe cible présente dans le profil cible |
| `compatible` | la classe source existe à l'identique dans la cible | profil cible publié, aucune mapping nécessaire, sémantique identique |
| `unmapped` | aucune correspondance n'est déclarée | profil cible publié, aucune entrée, aucune identité de classe |

Précisions :

- Aujourd'hui, le profil cible n'existe pas : tous les objets et relations ressortent en
  `requires_review`, avec la raison `target_unpublished`. C'est le résultat honnête. On ne
  certifie pas `compatible` ni `mapped` sans cible.
- `unmapped` n'est pas une erreur : avec `default_policy = "preserve"`, l'objet conserve sa
  classe source et son identifiant. Le diagnostic le dit explicitement.
- Une relation est `requires_review` si l'une de ses extrémités l'est, ou si le couple
  source/relation/cible n'est pas autorisé par les règles du profil cible.
- Le rapport est trié par identifiant d'objet, puis par identifiant de relation. Il ne
  contient ni horodatage, ni numéro de build, ni ordre dépendant d'une `HashMap`.
- Le rapport peut être affiché dans l'UI et produit en Markdown ou JSON. Il n'est pas
  persisté dans le snapshot et ne crée pas de `MergeDiagnostic`.
- Aucun objet n'est migré automatiquement, même si son statut est `compatible` ou `mapped`.
  Le diagnostic ne fait que constater.

#### 5. Préservation des identifiants

- Les identifiants d'objets, de relations, d'interfaces, de versions, de diagrammes, de
  stories, de revues et de ChangeSets ne sont **jamais** réécrits par le diagnostic ni par
  une future migration.
- Un objet `unmapped` conserve sa classe source, son `metamodel_version` source et son
  identifiant. Il n'est ni supprimé, ni converti en une classe générique, ni dupliqué.
- Une future migration, si elle est décidée, devra être une écriture de gouvernance
  explicite : proposition de `ChangeSet`, avant/après, validation déterministe,
  confirmation humaine, puis application. Elle ne passera jamais par la CRDT
  (`CR-001`, `CR-002`).
- Le changement éventuel de `metamodel_version` ou de `metaclass` est l'objet même de cette
  future migration, pas un effet de bord du diagnostic. Il sera tracé comme une révision
  d'objet, avec un acteur et une date.
- Aucun bouton « migrer tout » n'est livré en W2. Le lot W2 livre l'infrastructure et le
  diagnostic, pas la bascule.

#### 6. Rapport de couverture

- `docs/metamodel-coverage.md` est généré par `coverage_report()` de
  `archifier-metamodel`, puis publié. Il n'est jamais édité à la main.
- W2 étend le rapport pour inclure, par profil : classes, relations, couples autorisés,
  lacunes connues, et pour `archimate:4.x` : statut `unpublished`, nombre de classes
  déclarées (zéro), nombre d'entrées de mapping (zéro) et objets `requires_review`.
- Le rapport ne liste aucune classe 4. Il liste l'**absence** de classe 4 comme un fait.
- Un test `metamodel_coverage_is_up_to_date` régénère le rapport et le compare au fichier
  versionné. Une modification de profil qui n'est pas répercutée fait échouer la porte.
- Le rapport reste un document de couverture, pas une preuve de conformité à un standard
  non publié.

#### 7. Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Le mapping ne déclare aucune classe | `archimate4_mapping_has_no_declared_class` |
| Aucun profil chargeable ne contient de classe 4 | `no_archimate4_class_in_loadable_profiles` |
| Un mapping non vide est refusé tant que la cible est non publiée | `mapping_rejects_non_empty_classes_while_unpublished` |
| La politique `block` est refusée | `mapping_rejects_block_policy` |
| Le diagnostic rapporte la compatibilité | `migration_diagnostic_reports_compatibility` |
| Le diagnostic préserve les identifiants | `migration_diagnostic_preserves_ids` |
| Le diagnostic n'écrit jamais | `migration_diagnostic_is_read_only` |
| Le diagnostic est déterministe | `migration_diagnostic_is_deterministic` |
| Une relation dont une extrémité est à revoir est signalée | `mapping_relation_endpoints_must_map` |
| Le rapport de couverture est à jour | `metamodel_coverage_is_up_to_date` |
| La palette lit le profil au runtime | `palette_reflects_runtime_profile` |
| L'inspecteur lit le profil au runtime | `inspector_reflects_profile_properties` |

### Conséquences

#### Positives

- Le produit peut dire « cible ArchiMate 4 » sans prétendre connaître un standard non
  publié.
- Le fichier de mapping existe, il est versionné, relu et testé ; le jour de la
  publication, il reste à le remplir et à lever le verrou, pas à créer l'infrastructure.
- Les identifiants sont protégés par conception : le diagnostic ne touche à rien et une
  future migration est une écriture explicite.
- Le rapport de couverture rend les lacunes visibles au lieu de les masquer.
- Le schéma unique du fichier met fin à la divergence entre le §5 de
  `technical-specifications.md` et le §13 de `technical-specifications-lot2.md`.

#### Négatives, acceptées

- Tant que la cible n'est pas publiée, le diagnostic est pessimiste : tout est
  `requires_review`. C'est peu spectaculaire, mais honnête.
- Le fichier de mapping est inerte au MVP2 ; il ne sert qu'à prouver que le chargeur et le
  diagnostic fonctionnent.
- Le chemin et le schéma du §5 de `technical-specifications.md` deviennent obsolètes ; une
  mise à jour documentaire hors de cette décision sera nécessaire.
- Le rapport de couverture doit être régénéré à chaque évolution de profil, ce qui ajoute
  une étape à la porte.
- Une migration réelle restera un chantier humain, même après publication : le mapping ne
  décide pas des équivalences sémantiques à la place des architectes.

### Ce que cette décision ne couvre pas

- Le contenu réel du mapping 3.2 → 4.x : aucune classe cible n'est proposée ici.
- L'application de la migration, la réécriture des snapshots et la bascule de profil.
- La conformité formelle à une future spécification The Open Group.
- Le mapping inverse 4.x → 3.2.
- La palette et l'inspecteur 4.x, qui n'existent pas tant que le profil cible n'est pas
  publié.
- La migration des documents CRDT : la CRDT ne porte ni classe, ni type, ni identifiant.
- Les profils BPMN et UML, qui ne sont pas concernés par ce mapping.

### Références

- `functional-specifications.md` — section « Statut d'ArchiMate 4 », décision v0.1 sur la
  cible et l'interdiction d'inventer un métamodèle.
- `technical-specifications.md` §5 — profils, `MetamodelRegistry`, ancien chemin de mapping
  supersédé ; §20 pour le journal des décision.
- `technical-specifications-lot2.md` §13 — migration de métamodèle, fichier canonique,
  `status = "unpublished"`, `default_policy = "preserve"`.
- `docs/backlog-mvp2.md` — T3-01, T3-02, T3-05, porte G3.
- `crates/metamodel/src/lib.rs` — `Profile::parse`, `MetamodelRegistry::coverage`,
  `coverage_report()`.
- `crates/metamodel/profiles/archimate-3.2.toml` — profil source, 42 classes et 11
  relations à l'ouverture de W2.

---

## D-022 — L’Atelier de vues est le point d’entrée et la surface de création

| | |
|---|---|
| Statut | **Accepté** — **partiellement remplacé par D-023/024/025** (l'accueil est le portefeuille de produits ; l'Atelier reste la surface d'édition) |
| Date | 18 novembre 2026 |
| Remplace | Corrige l’interprétation du § « Modes MODÉLISER et VISUALISER » de `functional-specifications.md` et le plan de routes §15.2 de `technical-specifications.md` |
| Portée | Expérience utilisateur, routage, surface de création, modèle de vue |
| Décisions liées | D-008 (rendu SVG), D-017 (proxy LLM), D-020 (virtualisation du canvas), D-011 (snapshot IndexedDB) |

> **Avenant D-023 (18/11/2026).** Cette décision reste valide pour la **surface d'édition** : création depuis la vue, formalisation progressive, deux postures, commandes validées. Son §1 (l’Atelier est le point d’entrée) et son §4 (la vue a une intention comme préalable) sont remplacés : l’accueil est le **portefeuille de produits**, la **Carte de l’entreprise** est sur `/map`, et les intentions deviennent des lentilles ou des actions de détail. Voir `D-023-produit-carte-entreprise.md` et `D-025-accueil-portefeuille-produits.md`.

### Contexte

Le lot 1 a livré une application correcte mais dont le point d’entrée est un **inventaire de domaines** : cartes, compteurs, formulaires. L’utilisateur doit d’abord créer ou choisir un domaine, puis naviguer vers une vue pour commencer à travailler. Les objets se créent principalement par des formulaires, et la vue est traitée comme un rendu secondaire.

Ce parcours produit trois effets mesurables :

1. **Le produit se lit comme une CMDB.** L’inventaire est le contenu dominant ; l’architecture est une conséquence. Or une CMDB documente l’existant ; un outil d’architecture produit des vues, des arbitrages et des récits.
2. **La création est lente.** Créer un élément demande de quitter la vue, remplir un formulaire, revenir. Un architecte qui pense en schéma est interrompu à chaque geste.
3. **L’UI est austère.** Sans bandes de couches, zones de domaine, frontières ni ports, une vue ne dit rien de l’architecture : elle ressemble à un formulaire dessiné.

La spec fonctionnelle affirmait déjà que le référentiel est la source de vérité. Cette décision est conservée. Ce qui change est le **plan d’interface** : la vérité n’impose pas un parcours de saisie.

### Décision

#### 1. L’Atelier de vues est le point d’entrée

La route `/` ouvre l’**Atelier** : dernière vue éditée, ou écran « Nouvelle vue ». La Bibliothèque (`/library`) et le Contrôle (`/control`) sont des espaces secondaires. Aucun écran d’inventaire n’est requis pour créer, modifier ou comprendre une architecture.

#### 2. On conçoit tous les objets depuis une vue

Éléments typés, relations, interfaces et versions, domaines et zones, groupes, annotations, documentation, cadrages, Revues et Stories se créent ou s’éditent depuis le canevas. Aucune création ne doit **exiger** un formulaire modal préalable ni un changement de route. L’inspecteur est un panneau contextuel non bloquant.

#### 3. Formalisation progressive, sans laxisme

Une forme suit `Croquis → Brouillon formalisé → Objet valide`. Le croquis est local, jamais publiable, jamais exporté au référentiel. La publication exige un type de métamodèle et un domaine responsable (`DSG-001`). Une relation est validée par `is_relation_allowed` au moment du geste (`DSG-002`).

#### 4. La vue a une intention et une grammaire

Chaque vue porte une `intent` parmi un catalogue fermé (contexte, applicatif, processus, déploiement, capacité, migration, revue d’interface). L’intention pilote la palette, les bandes et les invitations. La grammaire visuelle est stable : bandes de couches, zones de domaine, frontières et ports, encodage temporel redondant (motif + texte), hiérarchie typographique, densité progressive.

#### 5. Deux postures, une seule surface

CONCEPTION et LECTURE ne sont plus deux applications ni deux jeux de routes. Ce sont deux postures du même Atelier, avec conservation de la vue, du cadrage, du curseur temporel et de la sélection. Aucun droit ne change.

#### 6. Édition fluide par commandes

Toute mutation passe par un `ViewCommand` validé par `archifier-core`. L’interface n’écrit jamais le layout. Enregistrement automatique au repos, pile d’annulation locale, palette de commandes, parité clavier.

### Conséquences

#### Positives

- Le produit se juge sur sa capacité à produire une vue lisible, pas sur son exhaustivité documentaire.
- La création est mesurable : première forme < 5 s, création ≤ 3 gestes, aucun modal.
- Le référentiel reste la vérité : aucune forme non identifiée n’est publiée, aucune suppression de forme ne supprime un objet.
- La grammaire visuelle rend la temporalité et les interfaces lisibles sans ouvrir de fiche.
- Le routage est plus simple : un espace de conception, un espace de lecture, deux espaces secondaires.

#### Négatives, acceptées

- Le lot 1 doit être réorganisé : l’accueil, la bibliothèque, le contrôle et le canvas changent de rôle. Ce n’est pas une retouche cosmétique.
- Les tests E2E existants qui supposent un accueil par domaine doivent être réécrits.
- Deux vocabulaires coexistent un temps (`Diagram` dans le modèle, « vue » dans l’interface) ; le modèle n’est pas renommé pour éviter une migration destructive.
- Le croquis ajoute un état local à persister et à expliquer ; il doit être visible sans ambiguïté (NFR-029).
- La densité visuelle demande un vrai travail de design system ; une implémentation paresseuse produirait un « dessin austère » au lieu d’un outil d’architecture.

### Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| `/` ouvre l’Atelier, jamais un inventaire | `home_opens_atelier_not_inventory` |
| Un élément se crée sans changer de route | `create_element_without_leaving_view` |
| Aucun modal n’est requis pour créer un objet | `no_modal_required_for_creation` |
| Une relation interdite est refusée avant création | `forbidden_relation_is_rejected_before_creation` |
| Un croquis non typé ne peut pas être publié | `draft_cannot_be_published` |
| Supprimer une forme ne supprime pas l’objet | `delete_representation_keeps_object` |
| Le cadrage est restauré depuis un lien partagé | `shared_link_restores_framing` |
| Le curseur temporel ne modifie pas la géométrie | `temporal_cursor_does_not_mutate_layout` |
| L’inventaire est absent du parcours de création | `inventory_is_not_in_creation_path` |

> **Depuis D-028/D-043**, l'invariant d'accueil est porté par
> `home_opens_overview_portal`, `products_route_opens_catalog` et `map_opens_enterprise_map` :
> `/` est le portail, `#/products` le catalogue, `/map` la carte.
> `home_opens_atelier_not_inventory` ne s'applique plus.

### Ce que cette décision ne couvre pas

- L’algorithme de disposition automatique et le routage avancé des arêtes.
- La collaboration temps réel sur le layout (D-014) : cette décision prépare des commandes idempotentes, il ne l’active pas.
- Le contenu exact des sept intentions de vue : il appartient à `docs/ui-spec.md`.
- La charte de marque et les polices : les tokens restent la source.
- La migration des données : aucune migration destructive n’est autorisée.

### Références

- `functional-specifications.md` — FR-040 à FR-054, NFR-021 à NFR-030, § « L’Atelier de vues ».
- `technical-specifications.md` — §14.4 (modèle de l’Atelier), §15.0 à §15.6 (frontend, grammaire visuelle).
- `technical-specifications-lot1-front-local.md` — §7 (lots F0.5/F1), §8.6 (livrables UX).
- `docs/backlog-mvp1.md` — à compléter par les points de l’Atelier lors de la vague W0.

---

## D-023 — Le produit et la carte d'entreprise remplacent le domaine et l'intention comme entrée

> **Amendé par D-042.** La séparation entre domaine métier et business unit est
> supprimée : la business unit reste l'axe d'organisation, le domaine métier séparé
> disparaît. Les sections ci-dessous restent l'historique de la décision.

| | |
|---|---|
| Statut | **Accepté** — décision produit structurante |
| Date | 18 novembre 2026 |
| Remplace | D-022 §1 (l'Atelier est le point d'entrée) et §4 (la vue a une intention) |
| Conserve | D-022 §2 (création depuis la vue), §3 (formalisation progressive), §5 (deux postures), §6 (commandes) |
| Portée | Modèle métier, navigation, page d'accueil, pages produit/équipe/value stream, contrats de routes et de projection |
| Décisions liées | D-012 (routage par fragment), D-013 (pas d'IA dans le navigateur), D-019 (cycle de vie des interfaces), D-020 (virtualisation), D-021 (ArchiMate 3.2/4), D-022 (Atelier) |
| Complété par | **D-024** — le produit est le pivot de la carte, pas le centre du référentiel ; **D-025** — l'accueil est le portefeuille de produits, la carte reste `/map` |

### Contexte

Le MVP3 a fait de l'**Atelier de vues** le point d'entrée du produit. Cette décision a corrigé un défaut réel : le lot 1 s'ouvrait sur un inventaire de domaines et se lisait comme une CMDB. Mais elle a déplacé le problème plutôt que de le résoudre.

Trois symptômes sont désormais visibles.

1. **L'accueil est ultra guidé, mais il ne raconte rien de l'entreprise.** Il propose sept intentions de vue avant que l'utilisateur ait vu l'entreprise. On demande « quel type de vue voulez-vous créer ? » à quelqu'un qui vient d'abord chercher « à quoi ressemble mon SI ? ».
2. **« Créer un domaine à partir d'une intention » mélange deux notions.** Un domaine est tantôt une zone de connaissance, tantôt un périmètre de responsabilité ; une intention est un modèle de vue. L'un ne se déduit pas de l'autre. L'utilisateur ne peut pas répondre à « nommez le domaine » avant d'avoir situé les produits, les équipes et les flux.
3. **Le mot « domaine » est ambigu.** Il désigne tour à tour une zone de connaissance métier (DDD), une unité d'organisation, un périmètre de responsabilité, une frontière de sécurité ou un regroupement d'applications. Utilisé comme clé primaire de navigation et de propriété, il brouille la responsabilité réelle : **une équipe possède un produit**.

La demande produit est claire : **voir la big picture, puis descendre jusqu'à l'infrastructure**, en passant par les produits, les applications et les interfaces. Le cœur du modèle reste ArchiMate ; BPMN et UML interviennent là où ils apportent de la précision.

### Décision

#### 1. L'unité de lecture et de responsabilité est le produit

Le produit est l'unité durable de valeur offerte à des utilisateurs internes ou externes. Il est possédé par une équipe, il a un cycle de vie, une valeur, des capacités, des applications, des interfaces, des données et des risques.

Un produit n'est **pas** :

- une application : une application est un système logiciel déployé ; un produit peut utiliser plusieurs applications, et une application peut servir plusieurs produits ;
- un projet : un projet a une fin ; un produit vit ;
- un domaine : un domaine est une classification de connaissance, pas un propriétaire ;
- un value stream : un value stream est un flux de bout en bout, un produit y contribue.

#### 2. Le domaine devient une classification, l'équipe devient le propriétaire

Le `Domain` historique est conservé sous le nom de **domaine métier** (`BusinessDomain`) : il classifie les produits, capacités et applications par zone de connaissance. Il ne possède plus rien et n'est plus le point d'entrée.

La responsabilité est portée par une **équipe** (`Team`) :

- une équipe possède un ou plusieurs produits ;
- une équipe opère une ou plusieurs applications ;
- une équipe peut contribuer à un produit sans le posséder ;
- une équipe a un type (stream-aligned, plateforme, enabling, sous-système compliqué, autre) et des modes d'interaction ;
- une application partagée est un signal de couplage, pas une anomalie à cacher.

#### 3. Le point d'entrée est la carte de l'entreprise

La route `/` ouvre la **Carte de l'entreprise**, pas l'Atelier et pas une galerie d'intentions.

> **Depuis D-025**, `/` ouvre le **portefeuille de produits** ; la carte est servie par
> `/map`.

La carte est une **projection générée, à géographie stable, du référentiel**. Elle n'est ni un diagramme dessiné à la main, ni un inventaire :

- les **quartiers** sont des value streams, portefeuilles ou unités d'organisation ;
- les **bâtiments** sont des produits ;
- les **blocs** sont des applications, visibles quand on ouvre un produit ;
- les **utilités** sont les produits plateformes et les infrastructures partagées ;
- les **routes** sont des interfaces ou des flux agrégés ;
- les **ports** sont les interfaces exposées sur une frontière de produit ou d'application.

La géographie est **stable** : un produit reste au même endroit d'une session à l'autre et d'une lentille à l'autre. Les lentilles changent la couleur, les arêtes et les filtres, jamais la disposition.

#### 4. La navigation est un zoom sémantique à cinq niveaux

| Niveau | Nom | Ce que l'on voit | Ce que l'on ne voit pas |
|---|---|---|---|
| **L0** | Entreprise | value streams, produits, produits plateformes, flux agrégés | applications individuelles, composants, nœuds |
| **L1** | Portefeuille / quartier | produits du périmètre, plateformes partagées, interfaces produit à produit | composants, infrastructure |
| **L2** | Produit | frontière du produit, ports, applications, interfaces applicatives, dépendances externes | composants internes, nœuds |
| **L3** | Application | composants, services, interfaces, données, déploiement | nœuds détaillés |
| **L4** | Infrastructure | nœuds, environnements, réseaux, applications déployées, interfaces techniques | composants métier |

Le zoom est **sémantique** : franchir un seuil change la requête et l'agrégation, pas seulement l'échelle du dessin. Il est aussi **géographique** : le cadrage reste continu, l'objet cliqué reste au même endroit, le fil d'Ariane situe le niveau courant.

#### 5. Les dimensions sont des lentilles, pas des diagrammes séparés

Une **lentille** est une projection du même graphe. Elle répond à une question et encode une dimension :

- valeur : value streams, étapes, contributions ;
- capacité : couverture, maturité, duplication ;
- produit : portefeuille, cycle de vie, criticité ;
- organisation : équipes, propriété, dépendances inter-équipes ;
- applicatif : applications, composants, services, âge ;
- interface : fournisseurs, consommateurs, versions, contrats ;
- technologie : plateformes, nœuds, obsolescence ;
- données : objets, flux, classification ;
- temps : états planifié/actif/expiré, migrations ;
- risque et coût : criticité, conformité, dette, propagation.

Les lentilles se **superposent** : couleur par équipe, arêtes par interface, filtre par cycle de vie. Elles ne se remplacent pas et ne recalculent jamais la géographie.

Les sept intentions de l'Atelier ne disparaissent pas : elles deviennent des **lentilles ou des actions de détail**. « Applicatif » devient la lentille applicative au niveau produit ; « Processus » ouvre le BPMN d'une étape de value stream ; « Revue d'interface » ouvre la lentille interface. Elles ne sont plus un préalable à la création d'un domaine.

#### 6. ArchiMate est la colonne vertébrale, BPMN et UML sont contextuels

- **ArchiMate** porte la structure aux niveaux L0 à L4 : produits, services, capacités, applications, composants, interfaces, nœuds, relations. C'est la notation par défaut de la carte.
- **BPMN** intervient au niveau d'une étape de value stream ou d'un processus de produit. Un processus BPMN `REALIZES` ou `DESCRIBES` une étape ; il n'apparaît pas au niveau entreprise.
- **UML** intervient au niveau d'une application ou d'une interface : composant, classe, séquence, déploiement. Un composant UML `IMPLEMENTS` un composant applicatif ; une interface UML `REALIZES` une interface applicative.
- Aucune notation n'est imposée à un niveau où elle n'apporte pas de précision. Une carte d'entreprise en UML est un contre-sens ; un contrat d'interface en ArchiMate seul est souvent insuffisant.

Le référentiel reste **un seul graphe d'objets**. Une représentation BPMN ou UML est une vue d'un objet existant, jamais une copie.

#### 7. L'Atelier reste la surface d'édition

La carte est le **point d'entrée** et la **surface de navigation**. L'Atelier reste la **surface d'édition** des vues authored : un diagramme narratif, une vue de revue, une Story.

La règle de continuité est conservée : on peut créer et modifier un produit, une équipe, une application ou une interface **depuis la carte**, sans formulaire modal ni changement de route. Un clic profond ouvre la page de l'objet, qui reste une vue de la carte à son niveau, pas un formulaire.

#### 8. Interfaces de premier rang, à tous les niveaux

Une interface n'est pas une flèche. C'est un objet de gouvernance avec :

- un **niveau** : métier/produit, applicatif, infrastructure ;
- une **catégorie** : `BUSINESS`, `APPLICATION`, `TECHNICAL` ;
- un **type** : API, événement, fichier, batch, UI, base de données, réseau, autre ;
- un **fournisseur** : produit, application ou nœud ;
- des **consommateurs** : produits, applications ou nœuds ;
- des **versions** datées et un contrat ;
- une **exposition** : interne, produit, partenaire, public ;
- une **criticité**, une classification de données, un SLA.

À la carte, une route peut agréger plusieurs interfaces. Elle est toujours **dépliable** : le clic montre les interfaces réelles, leurs versions et leurs consommateurs.

### Conséquences

#### Positives

- Le produit répond à la question « à quoi ressemble mon entreprise ? » avant de demander « quelle vue voulez-vous créer ? ».
- La responsabilité est explicite : une équipe possède un produit, opère des applications, expose des interfaces.
- Le zoom donne un parcours unique de l'entreprise à l'infrastructure, sans changer d'outil ni perdre le contexte.
- Les dimensions (valeur, capacité, organisation, interface, temps, risque) sont des lentilles d'une même géographie, pas des diagrammes concurrents qui divergent.
- ArchiMate reste le socle ; BPMN et UML sont utilisés au bon niveau de détail.
- Le référentiel reste la vérité : une route agrégée se déplie vers des interfaces identifiées, pas vers une approximation.

#### Négatives, acceptées

- L'accueil, les routes, la Bibliothèque et les tests E2E changent. Ce n'est pas une retouche cosmétique.
- Le modèle natif s'enrichit de `Product`, `Team`, `ValueStream`, `Capability`, `Application`, `TechnologyNode` et `InterfaceConsumption`. Ces objets ne sont pas tous des classes ArchiMate : ils forment la couche native qui relie ArchiMate, BPMN et UML.
- Le `Domain` existant ne peut pas être converti automatiquement en produit ou en équipe. Une migration guidée, non destructive, est nécessaire.
- La carte exige un moteur de projection, des ancres de position et des règles d'agrégation. Ce n'est pas un composant de rendu trivial.
- Deux vocabulaires coexistent : `ViewIntent` pour les vues authored, `MapLens` pour la carte. Cette séparation est volontaire ; les fusionner créerait une collision de contrats.

#### Ce que cette décision ne dit pas

- Ce n'est pas une CMDB : la carte ne remplace pas un inventaire exhaustif, et le Contrôle reste secondaire.
- Ce n'est pas un outil de découverte automatique : les objets viennent du modèle, d'un import ou d'une saisie explicite.
- Ce n'est pas une conformité BPMN ou UML complète : les sous-ensembles annoncés restent la règle.
- Ce n'est pas un remplacement d'ArchiMate : la cible reste ArchiMate 3.2 implémenté, ArchiMate 4 préparé.
- Ce n'est pas un moteur de disposition automatique parfait : la géographie est stable, les nouvelles formes sont placées par une heuristique et peuvent être déplacées explicitement.

### Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| `/map` ouvre la carte de l'entreprise, jamais l'Atelier ni une galerie d'intentions | `map_opens_enterprise_map` |
| La carte se zoome de l'entreprise à l'infrastructure | `map_zooms_enterprise_to_infrastructure` |
| Changer de lentille ne déplace aucun objet | `map_keeps_geometry_across_lenses` |
| Une route agrégée se déplie vers des interfaces identifiées | `map_aggregate_edge_expands_to_interfaces` |
| Un produit exige une équipe accountable | `product_requires_accountable_team` |
| Une application est utilisée par des produits, jamais possédée par eux | `application_is_used_by_products_not_owned` |
| Un domaine est une classification, pas un propriétaire | `domain_is_classification_not_owner` |
| Un lien profond restaure niveau, périmètre, lentille et date | `map_deep_link_restores_context` |
| Le curseur temporel ne modifie pas la géométrie | `map_temporal_cursor_does_not_mutate_layout` |
| Les anciennes routes de domaine restent résolvables | `legacy_domain_routes_still_resolve` |
| Un processus BPMN s'ouvre depuis une étape de value stream | `bpmn_process_opens_from_value_stream_stage` |
| Un composant UML s'ouvre depuis une application | `uml_component_opens_from_application` |
| Le premier lancement crée un produit, pas un domaine | `first_run_creates_product_not_domain` |
| Aucune migration destructive n'est exécutée | `legacy_domain_migration_is_additive` |

### Migration depuis le modèle MVP3

| Objet MVP3 | Devient | Règle |
|---|---|---|
| `Domain` | Espace de vues | Le domaine métier séparé est supprimé par D-042 ; `Domain` ne possède plus d'objets. |
| `responsibleDomainId` | `accountableTeamId` + `businessUnitId?` | Conservé pour l'historique ; les nouveaux objets utilisent l'équipe accountable et la business unit. |
| Page `/library/domains/:id` | `/business-units/:id` | Ancienne route conservée en alias. |
| `ViewIntent` | `ViewIntent` (Atelier) + `MapLens` (Carte) | Aucune fusion : les deux catalogues sont distincts. |
| Interface `providerDomainId` | `providerObjectId` + `businessUnitId?` | Le fournisseur peut être un produit, une application, un composant ou un nœud ; la business unit ne le remplace pas. |
| Diagramme authored | Vue authored | Inchangé ; il reste éditable dans l'Atelier. |
| Carte | Nouvel objet de projection | Pas de migration de layout : la carte a ses propres ancres. |

La migration est **guidée et additive** : le produit propose de rattacher un ancien domaine à une équipe et à un produit, mais ne supprime jamais l'objet ni son historique. Un domaine utilisé comme propriétaire reste visible avec l'anomalie `DOMAIN_USED_AS_OWNER` (règle `MIG-001`).

### Références

- The Open Group, *ArchiMate 3.2 Specification* : `Product` est un élément composite métier (services + structure passive + contrat), `ValueStream` et `Capability` appartiennent à la couche Strategy. Un produit ArchiMate n'est donc pas une unité de propriété : la couche native `Product` est nécessaire.
- Simon Brown, *C4 model* : les abstractions hiérarchiques (système, conteneur, composant, code) valident le zoom, mais s'arrêtent au logiciel ; la carte les étend à l'entreprise et à l'infrastructure.
- Matthew Skelton et Manuel Pais, *Team Topologies* : quatre types d'équipes, trois modes d'interaction, équipe stream-aligned propriétaire d'un flux de valeur.
- TOGAF / Business Architecture Guild : la capability map est stable et indépendante de l'organisation ; le value stream est un flux ; les deux se croisent par les étapes.
- Product operating model et taxonomies produit : portefeuille → ligne/famille → produit → plateforme ; le produit n'est pas l'application.
- Pratiques de catalogue d'API : une interface a un fournisseur, des consommateurs, des versions, un cycle de vie et un propriétaire ; une intégration n'est pas une interface.
- Pratiques de « city map » / paysage applicatif : géographie stable, pan/zoom, calques et styles ; la carte doit être générée depuis le référentiel pour ne pas pourrir.

### Documents impactés

- `functional-specifications.md` — nouvelle section « Cible v0.4 — Le produit, la carte et le zoom », FR-055 à FR-081.
- `docs/ui-spec.md` — v2.2 : portefeuille de produits, carte, niveaux, lentilles, pages produit/équipe/value stream/application/infrastructure.
- `docs/contracts/C-10-produit-carte-navigation.md` — contrat des objets, de la projection et des routes.
- `docs/contracts/C-06-routes.md` — conservé ; les routes de la carte sont ajoutées par C-10.
- `README.md` — positionnement et état (cible v0.4 vs implémentation MVP3).
- `technical-specifications.md` — avenant au §15.0/§15.2 ; le moteur de carte fera l'objet d'un lot dédié.

---

## D-024 — Le produit est le pivot de la carte, pas le centre du référentiel

| | |
|---|---|
| Statut | **Accepté** — précise D-023 ; **§3 remplacé par D-025** (l'accueil est le portefeuille de produits) ; **lentille par défaut de L0/L1 amendée par D-045** |
| Date | 21 novembre 2026 |
| Complète | D-023 §1 (le produit est l'unité de lecture et de responsabilité) |
| Portée | Accueil, projection L0, lentilles, ontologie native, contrats C-10 et docs/ui-spec |
| Décisions liées | D-023 (carte et produit), D-025 (catalogue produits), D-020 (virtualisation), D-021 (ArchiMate) |

### Contexte

D-023 a fait du **produit** l'unité de lecture et de responsabilité. C'était la bonne
correction face au domaine, qui mélangeait classification, propriété et navigation. Mais
la décision laisse ouverte une ambiguïté : le produit est-il seulement le **point
d'entrée**, ou devient-il la **clé primaire** de tout le modèle ?

Le glissement est déjà visible dans les discussions produit : « quel produit porte cette
capacité ? », « quel produit contient cette donnée ? », « quel produit est cette
société ? ». À force, tout objet doit être rattaché à un produit, et l'on invente des
produits pour ranger ce qui n'en est pas : une application legacy, une base partagée, une
capacité réglementaire, une unité juridique. C'est le **product-washing** : le mot perd son
sens, la carte se remplit de faux produits et les dimensions qui ne sont pas des produits
disparaissent.

Le produit est un excellent **pivot** parce qu'il combine identité durable, propriétaire,
cycle de vie, valeur et interfaces. Ce n'est pas pour autant un bon **centre ontologique** :
il n'est ni la société, ni la capacité, ni le processus, ni le nœud technique.

### Décision

#### 1. Le produit est le pivot de lecture et de responsabilité

- Le produit est le **point d'entrée par défaut** de la carte et l'unité d'imputabilité.
- Une équipe possède un produit ; une application est **utilisée** par des produits, elle
  n'est pas possédée par eux.
- Le produit porte la valeur, le cycle de vie, la criticité, les interfaces exposées et les
  applications utilisées.

#### 2. Le produit n'est pas la clé primaire du référentiel

Le référentiel reste **multi-centré** :

- les **relations** sont des objets de premier rang (`réalise`, `contribue à`, `utilise`,
  `expose`, `consomme`, `déployé sur`) ; l'architecture est dans les arêtes, pas dans un
  nœud unique ;
- un objet peut exister **sans produit** : une capacité non réalisée, une application sans
  produit consommateur, une interface inter-sociétés, une donnée de référence, un nœud
  partagé. Ces objets portent une **anomalie explicite**, jamais un produit artificiel ;
- le rattachement à un produit n'est **jamais un containment obligatoire**. `PRD-001`
  impose une équipe accountable à un produit ; il n'impose pas qu'un produit soit le
  conteneur de tout le reste.

#### 3. L'accueil s'ouvre sur les produits

> **Avenant D-025 (21/11/2026).** Le §3 d'origine (l'accueil = la carte) est **remplacé**.
> L'accueil est le **catalogue produits** (`ProductQuery::home()`) ; la carte est servie par
> `/map` (`MapQuery::map_default()`). Voir `D-025-accueil-portefeuille-produits.md`.

Conséquences opposables :

- `/` liste les produits avec leurs filtres relationnels ; le value stream est une facette,
  pas le cadre de l'accueil ;
- `/map` applique `scope=ENTERPRISE`, `level=ENTERPRISE`, lentille primaire `PRODUCT` ; à
  L0, les seuls nœuds de carte sont des produits ; les quartiers sont le contexte ;
- le premier objet proposé à la création est un **produit** ; l'équipe accountable est une
  **condition** du produit, pas l'entrée de l'accueil ;
- un lien profond qui change `scope`, `level` ou `lens` reste prioritaire sur la carte ;
  l'accueil n'est qu'un défaut, jamais une contrainte de navigation.

> **Avenant D-045 (6/12/2026).** La lentille par défaut de L0/L1 devient `VALUE` ; le
> produit reste le nœud de la carte et l'unité de responsabilité. Voir D-045.

#### 4. Le premier plan dépend du niveau

Le centre de lecture change avec le zoom sémantique. Imposer le produit partout aplatit
la carte.

| Niveau | Objet au premier plan | Question |
|---|---|---|
| **L0 — Entreprise** | Produits (quartiers = value streams, portefeuilles ; unités d'organisation en cible) | Quelle valeur, pour qui, sous quelle responsabilité ? |
| **L1 — Portefeuille** | Produits, plateformes | Quel portefeuille, quels trous, quelles dépendances ? |
| **L2 — Produit** | Applications, interfaces | De quoi le produit dépend-il, qu'expose-t-il ? |
| **L3 — Application** | Composants, services, données | Comment est-ce construit ? |
| **L4 — Infrastructure** | Nœuds, environnements, réseaux | Où ça tourne, quelle obsolescence ? |

Les lentilles `VALUE`, `CAPABILITY` et `ORGANIZATION` **doivent pouvoir** promouvoir un
autre objet au premier plan **sans changer la géographie ni le graphe**. Aujourd'hui elles
changent surtout l'encodage (couleur, arêtes, légende) ; la promotion complète d'un autre
objet est une cible, pas un acquis. Une question de capacité ne doit pas exiger la
création d'un produit pour être répondue.

#### 5. Le groupe reste une dimension de premier rang

Une société, une unité ou une entité juridique n'est pas un produit. Elle ne se déduit pas
d'un portefeuille de produits. Tant qu'aucun objet `OrganizationUnit` de premier rang
n'est exposé et projeté, le product-centrisme écrase les frontières du groupe. Cette
dimension est traitée comme un sujet distinct (scope et quartier d'organisation), pas comme
un attribut du produit.

### Conséquences

#### Positives

- L'accueil répond immédiatement à « quels produits avons-nous ? », sans inventaire ni
  galerie d'intentions.
- Le produit reste le repère stable de la carte, sans devenir un fourre-tout.
- Les capacités, applications, interfaces et données conservent une existence propre et
  une lecture possible sans produit. La société/groupe reste une dimension distincte à
  modéliser, pas un attribut du produit.
- Le modèle résiste au product-washing : un objet sans produit est un cas légitime et
  signalé, pas une erreur de saisie.

#### Négatives, acceptées

- Deux vocabulaires de « centre » coexistent : pivot de navigation (produit) et centre de
  lecture (dépend du niveau). La documentation doit le dire explicitement.
- Le titre de l'accueil doit refléter la lentille active : « Produits de l'entreprise » en
  lecture Produits, « Carte de l'entreprise » pour les autres lentilles. Ce n'est pas un
  texte figé.
- Les objets sans produit restent visibles avec une anomalie, ce qui peut être lu comme du
  bruit par un utilisateur habitué aux inventaires exhaustifs.

### Invariants et tests nommés

| Invariant | Test | État |
|---|---|---|
| `#/products` ouvre le catalogue produits (D-025) | `products_route_opens_catalog` (router) | **couvert** |
| La carte garde la lentille primaire `VALUE` à L0/L1 (D-045) | `map_default_lens_is_value` | **couvert** |
| À L0, les seuls nœuds de carte sont des produits | `map_products_are_the_only_nodes_at_l0` | **couvert** |
| Changer de lentille ne déplace aucun objet | `map_keeps_geometry_across_lenses` | couvert (D-023) |
| Une question de capacité n'exige pas de produit | `capability_view_without_product` | à ajouter |
| Une question applicative n'exige pas de produit | `application_view_without_product` | à ajouter |
| Une société n'est pas un produit | `group_is_not_a_product` | à ajouter (dépend d'`OrganizationUnit`) |
| Le premier plan suit le niveau de zoom | `level_foreground_follows_zoom` | à ajouter |
| Un produit n'est pas un conteneur obligatoire | `product_is_not_mandatory_container` | à ajouter |

### Ce que cette décision ne dit pas

- Elle n'ajoute **aucun niveau** de carte : la carte reste L0 à son point d'entrée ; l'accueil est le catalogue (D-025).
- Elle ne fait pas du produit un conteneur de tous les objets.
- Elle ne remplace pas la dimension organisationnelle du groupe.
- Elle ne transforme pas les applications en produits, ni les produits en applications.
- Elle ne change pas la géographie stable ni les règles de projection de C-10.

### Références

- D-023 — Le produit et la carte d'entreprise remplacent le domaine et l'intention comme entrée.
- `docs/contracts/C-10-produit-carte-navigation.md` — `MAP-001`, `MAP-015`, projection L0.
- `docs/ui-spec.md` §1 — principes de la Carte.
- `crates/core/src/map.rs` — `MapQuery`, `MapLens::default_for`, `project_enterprise`.

---

## D-025 — L'accueil est le portefeuille de produits, la carte reste une surface

| | |
|---|---|
| Statut | **Accepté** — remplace D-024 §3 (l'accueil est la carte) ; **destination Portefeuille remplacée par l'Explorer (avenant Option B de D-043)** |
| Date | 21 novembre 2026 (avenant 6 décembre 2026) |
| Complète | D-024 (le produit est le pivot de la carte, pas le centre du référentiel) |
| Portée | Accueil, routes, filtres produits, contrats C-06/C-10, `docs/ui-spec.md`, README |
| Décisions liées | D-023 (carte et produit), D-024 (produit pivot), D-012 (routage par fragment) |

> **Mise à jour (3 décembre 2026)** — Le point d'entrée `/` est remplacé par le portail
> Enterprise Architecture (D-028). Le portefeuille de produits reste la référence décrite
> ici, mais il est servi sur `#/products`. Les sections 2 à 4 restent applicables au
> portefeuille déplacé.
>
> **Avenant Option B (6 décembre 2026, D-043).** Le catalogue produits n'est plus une
> destination : il devient la **vue Produits** de l'**Explorer** (`#/explore?type=product`),
> avec `#/products` comme alias. Les filtres, cartes et règles décrits ici restent valables
> pour cette vue ; la navigation principale expose Vue d'ensemble · Explorer · Carte.

### Contexte

D-024 a rendu l'accueil « produit » en appliquant la lentille `PRODUCT` à la carte L0.
Mais la carte reste **value-stream-first** : `project_enterprise` construit d'abord des
quartiers à partir des value streams, puis place les produits à l'intérieur. Un utilisateur
qui crée un value stream et un produit voit donc **le value stream avec le produit dedans**,
pas un portefeuille de produits.

La lentille ne change ni le regroupement ni la géographie ; elle change la couleur, les
arêtes et la légende. L'accueil « produit » était donc vrai au niveau des nœuds, faux au
niveau de la lecture. Le besoin exprimé est explicite : **un écran qui présente les produits,
avec des filtres sur leurs relations** (équipe, value stream, capacité, application,
interface, complétude).

### Décision

#### 1. `/` est le portefeuille de produits

L'accueil applique `ProductQuery::home()` et rend un **catalogue filtrable**, pas la carte :

- en-tête : nombre total de produits, nombre affiché, filtres actifs ;
- filtres : recherche, équipe, type, cycle de vie, criticité, value stream, capacité,
  application, niveau d'interface, exposition, complétude ;
- cartes produit : nom, type, cycle de vie, criticité, équipe accountable, value stream,
  nombre de capacités/applications/interfaces, signaux et manques ;
- actions : ouvrir la fiche produit, voir le produit sur la carte, créer un produit ;
- état vide : créer un produit, charger l'exemple, ouvrir la carte.

#### 2. `/map` est la carte de l'entreprise

La carte reste disponible, avec sa requête par défaut `MapQuery::map_default()` :

- scope et niveau Entreprise ;
- lentille primaire `PRODUCT` ;
- quartiers value streams, plateformes partagées, non rattaché ;
- routes agrégées et dépliables.

La carte n'est plus l'accueil. Un lien profond `#/map?scope=…&level=…&lens=…` reste
prioritaire. Un produit ouvert depuis le catalogue peut pointer vers
`#/map?scope=PRODUCT:<id>&level=PRODUCT`.

#### 3. Le produit reste le pivot, le catalogue est sa lecture d'ensemble

Le catalogue ne crée aucun objet et ne duplique aucune relation : il lit le même
référentiel que la carte. Il applique les règles D-024 :

- un produit **publié** a exactement une équipe accountable (`PRD-001`) ;
- une application est utilisée, pas possédée (`PRD-005`) ;
- une capacité est réalisée par le produit (`PRD-016`) ;
- une interface est un objet versionné (`PRD-024`..`PRD-030`) ;
- une business unit organise le portefeuille et ne possède pas le produit (`PRD-031`).

#### 4. Sémantique des filtres

Une facette est une liste de valeurs ; **OU à l'intérieur d'une facette**, **ET entre
facettes**.

| Facette | Source | Sémantique |
|---|---|---|
| Recherche | produit, équipe, VS, capacité, application, interface | sous-chaîne insensible à la casse |
| Équipe | `Product.accountableTeamId` | produits dont l'équipe est accountable |
| Type | `Product.kind` | `CUSTOMER`, `INTERNAL`, `PLATFORM`, `DATA`, `PARTNER` |
| Cycle de vie / criticité | `Product` | attributs du produit |
| Value stream | `primaryValueStreamId` + `ValueStreamStage.productIds` | produit rattaché ou contributeur |
| Capacité | `Product.capabilityIds` | produit qui réalise la capacité |
| Application | `Product.applicationIds` | produit qui utilise l'application |
| Niveau d'interface | interfaces exposées ou consommées | `BUSINESS`, `APPLICATION`, `INFRASTRUCTURE` |
| Exposition | interfaces exposées | `INTERNAL`, `PRODUCT`, `PARTNER`, `PUBLIC` |
| Complétude | règles et relations | sans équipe, sans VS, sans capacité, sans application |

Les filtres sont **sérialisés dans l'URL** : `#/products?team=…&lifecycle=…&capability=…`. Le lien
est partageable et restaure la lecture. Les anciens liens `#/?team=…` restent des alias de
compatibilité.

#### 5. Périmètre de la première tranche

Le catalogue expose les facettes réellement alimentées aujourd'hui : équipe, type, cycle
de vie, criticité, value stream, capacité, application, interfaces dérivées, complétude.
Les facettes **domaine métier, portefeuille, étape de value stream, données, risque et
initiative** attendent les commandes d'édition correspondantes ; elles ne sont pas affichées
comme si elles étaient renseignées.

### Conséquences

#### Positives

- L'accueil répond à « quels produits avons-nous, et lesquels correspondent à ces
  critères ? » sans passer par la géographie d'un value stream.
- Le value stream reste un cadre de carte et une facette de filtre, pas le sommaire du
  portefeuille.
- La carte reste la lecture spatiale, sans concurrence de rôle avec l'accueil.
- Les liens profonds de filtres sont partageables.

#### Négatives, acceptées

- Deux surfaces à maintenir : catalogue et carte.
- Les filtres relationnels coûtent des jointures ; le catalogue charge le référentiel en
  mémoire, ce qui convient à la cible locale actuelle.
- Les facettes non alimentées sont absentes : le catalogue ne promet pas plus que le modèle
  ne permet.

### Invariants et tests nommés

| Invariant | Test | État |
|---|---|---|
| `#/products` ouvre le catalogue produits, pas la carte | `products_route_opens_catalog` | couvert |
| `/map` ouvre la carte entreprise | `map_opens_enterprise_map` | couvert |
| La carte garde la lentille Valeur par défaut à L0/L1 (D-045) | `map_default_lens_is_value` | couvert |
| À L0, les nœuds de carte sont des produits | `map_products_are_the_only_nodes_at_l0` | couvert |
| Le catalogue liste tous les produits | `catalog_lists_all_products` | couvert |
| Filtre équipe | `catalog_filters_by_team` | couvert |
| Filtre value stream (principal ou étape) | `catalog_filters_by_value_stream` | couvert |
| Filtre capacité | `catalog_filters_by_capability` | couvert |
| Filtre application | `catalog_filters_by_application` | couvert |
| OU dans une facette | `catalog_filter_or_within_facet` | couvert |
| ET entre facettes | `catalog_filter_and_across_facets` | couvert |
| Complétude sans value stream | `catalog_gap_without_value_stream` | couvert |
| Compteurs de relations sur la carte produit | `catalog_card_counts_relations` | couvert |
| Lien profond de filtres | `home_deep_link_restores_product_filters` | couvert |

### Ce que cette décision ne dit pas

- Elle ne supprime pas la carte ni ses lentilles.
- Elle ne fait pas du catalogue un inventaire exhaustif : le Contrôle reste l'inventaire.
- Elle n'ajoute pas les facettes domaine/portefeuille/étape/données/risque avant leurs
  commandes d'édition.
- Elle ne change pas la géographie stable de la carte.

### Références

- D-023 — carte, produit, zoom.
- D-024 — produit pivot, pas centre.
- `docs/contracts/C-10-produit-carte-navigation.md` — objets, carte, routes.
- `docs/contracts/C-06-routes.md` — routes `/` et `/map`.
- `crates/core/src/catalog.rs` — `ProductQuery`, `ProductCatalog`, filtres.

---

## D-026 — La vue a un sujet facultatif, pas un périmètre obligatoire

| | |
|---|---|
| Statut | **Accepté** |
| Date | 22 novembre 2026 |
| Remplace | Le volet « périmètre obligatoire » de l'Atelier (D-022 §4, FR-048) et la question ouverte n° 2 de `docs/ux-audit-2026-11-19.md` |
| Portée | Modèle de vue, création dans l'Atelier, vocabulaire, Bibliothèque |
| Décisions liées | D-022 (Atelier), D-023 (produit pivot), D-024, D-025, C-01, C-05 |

### Contexte

L'Atelier demandait de **nommer un « périmètre de vue »** avant de créer la première vue.
Ce formulaire était l'ancien « domaine d'atelier » renommé, sans changement de modèle :

- `Repository::create_domain` créait un `ObjectType::Domain` dans `data.domains` ;
- `create_diagram(domain_id, …)` exigeait cet identifiant ;
- l'objet apparaissait ensuite dans `Bibliothèque > Domaines` sous le libellé
  « Domaine historique MVP3 », et dans l'export sous « Domaine ».

Trois problèmes en découlaient.

1. **La spec se contredisait.** FR-040, FR-052, FR-054 et D-022 §2 interdisent un
   formulaire préalable et exigent une première valeur en moins de trois minutes. Le
   verrou « nommez le premier périmètre » était exactement ce parcours.
2. **Le mot recouvrait déjà deux autres notions.** `scope` de la Carte (`MapScope`) et
   étendue représentée par une vue (« Applicatif d'un périmètre », aujourd'hui « Paysage
   applicatif »). « Périmètre de vue » se lisait donc comme un cadrage, pas comme un
   conteneur.
3. **Le modèle restait coupé en deux.** Les domaines métier de la Carte
   (`data.map.domains`) et les domaines historiques (`data.domains`) sont deux objets
   distincts. Le message « il ne crée ni équipe ni domaine métier » était techniquement
   vrai, mais l'objet créé restait affiché comme un domaine ailleurs.

L'audit UX avait déjà tranché la direction : « plus de domaine obligatoire ; le périmètre
de vue est un contexte, pas une taxonomie » (`docs/ux-audit-2026-11-19.md`, §5.1), et
laissait la décision formelle ouverte (§8, question 2).

### Décision

#### 1. Aucun objet à créer avant une vue

`/atelier` ouvre directement le choix d'intention et la création. Il ne demande ni nom de
périmètre, ni domaine, ni formulaire préalable. Le premier geste reste « créer une vue ».

#### 2. Une vue porte un sujet facultatif

`Diagram` reçoit `subject_id: Option<ObjectId>` (C-01) :

- il désigne l'objet natif que la vue documente : **produit, capacité ou value stream** ;
- `None` signifie **vue libre** — c'est un état normal, pas un manque ;
- le sujet peut être précisé ou retiré plus tard depuis l'en-tête de la vue
  (`set_diagram_subject`), sans migration destructive.

Une **équipe n'est pas un sujet** : c'est un propriétaire. Le sujet dit *ce que la vue
documente*, pas *qui la possède*. Le propriétaire reste traité à la formalisation
(`DSG-001`) et par l'espace de vues.

Le sujet est une **référence**, pas une copie : renommer le produit ne renomme pas la vue
et ne duplique aucune donnée.

#### 2 bis. Le sujet est réel, pas décoratif

- Les fiches **produit, capacité et value stream** listent leurs vues authored
  (`views_for_subject`) et proposent « Créer une vue »
  (`#/design/new?subject=<id>`).
- L'en-tête de `/design/:id` permet de changer le sujet à tout moment.
- La Bibliothèque et le titre de la vue reflètent le sujet.

#### 2 ter. L'action de création reste visible

L'écran `/atelier` garde une **barre de création collante** en bas : titre vivant de la vue
à créer, **combobox recherchable** « Rattacher à (facultatif) » groupée par type, bouton
« Créer cette vue ». L'utilisateur ne descend plus deux écrans pour trouver l'action. Le
guide de première vue n'apparaît qu'au premier lancement (mémorisé) et peut être rouvert.

#### 3. L'ancien domaine devient un espace interne, jamais demandé

Les vues ont toujours besoin d'un `responsible_domain_id` pour l'intégrité du référentiel.
`ensure_free_view_domain()` garantit un espace unique, `Vues libres`
(`vues-libres`), créé à la demande. Il est :

- invisible dans le parcours de création ;
- filtré de la liste des espaces de la Bibliothèque ;
- disponible pour la formalisation (`DSG-001`) tant que l'utilisateur n'a pas choisi un
  propriétaire réel.

Les anciens domaines restent lisibles comme **espaces de vues** ; ils ne sont plus le
prérequis d'une vue.

#### 4. Le propriétaire se décide à la publication, pas à la création

`DSG-001` continue d'exiger un domaine responsable pour formaliser une forme. Cette
décision appartient à l'inspecteur, au moment où l'utilisateur publie un objet — pas à
l'écran d'ouverture. La création d'une vue n'engage aucune propriété.

#### 5. Vocabulaire

| Notion | Terme retenu | Terme abandonné |
|---|---|---|
| Ce que la vue documente | **Sujet** (facultatif) | « périmètre de vue » |
| Vue sans sujet | **Vue libre** | « domaine d'atelier » |
| Conteneur de vues historique | **Espace de vues** | « domaine historique » |
| Étendue d'une projection de Carte | **Périmètre** (`scope`) | — |

« Périmètre » reste réservé au `scope` de la Carte et au cadrage d'une vue. Il ne désigne
plus un objet du référentiel créé dans l'Atelier.

### Conséquences

#### Positives

- Première valeur sans prérequis : l'Atelier ne demande plus de nommer une taxonomie.
- Un seul vocabulaire par notion ; « domaine métier » reste réservé à la Carte.
- Les vues libres sont représentables et publiables sans créer de faux domaine.
- Le modèle reste additif : `subject_id` est `Option`, sérialisé seulement s'il existe.

#### Négatives, acceptées

- Une vue libre n'a pas de propriétaire explicite avant sa première formalisation ; c'est
  assumé, et `DSG-001` le signale au bon moment.
- Les anciens domaines restent dans les snapshots ; ils sont relus comme des espaces, pas
  migrés.
- Changer le sujet ne renomme pas automatiquement la vue : son titre reste un choix
  éditorial. La Bibliothèque distingue le titre et le sujet.

### Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Aucun formulaire de périmètre dans l'Atelier | `atelier_does_not_require_a_perimeter` |
| Une vue libre crée un seul espace interne, sans demander | `free_view_creates_one_internal_workspace_without_asking` |
| Une vue sans sujet reste valide | `view_without_subject_is_a_free_view` |
| Le sujet est persisté et peut être retiré | `view_subject_is_persisted_and_can_be_changed` |
| Un sujet inconnu est refusé | `unknown_subject_is_rejected` |
| La Bibliothèque expose le sujet, pas l'espace interne | `view_card_exposes_the_subject_not_the_internal_workspace` |
| Les fiches objet listent leurs vues authored | `authored_views_are_listed_for_their_subject` |
| L'action de création est toujours visible | `atelier_does_not_require_a_perimeter` (barre collante) |
| Le sujet est éditable depuis l'en-tête | `view_subject_is_editable_from_the_design_header` |
| Le sélecteur est recherchable et groupé | `subject_picker_is_searchable_and_grouped` |
| Les fiches produit, capacité et value stream listent les vues | `object_pages_list_authored_views` |

### Références

- `functional-specifications.md` — FR-040, FR-048, FR-052, FR-054, `DSG-001`.
- `docs/ux-audit-2026-11-19.md` — §5.1, §6 (Sprint 4), §8 (question 2).
- `docs/contracts/C-01-view-command.md`, `docs/contracts/C-05-view-template.md`.
- `crates/core/src/model.rs` — `Diagram::subject_id`.
- `crates/repo/src/lib.rs` — `ensure_free_view_domain`, `create_diagram_with_subject`,
  `set_diagram_subject`.
- `crates/ui/src/routes/atelier.rs` — création directe, sujet facultatif.

---

## D-027 — La business unit est un axe d'organisation du portefeuille

> **Amendé par D-042.** La business unit reste l'axe d'organisation et conserve son
> nom. Le domaine métier séparé est supprimé.
> Les sections ci-dessous restent l'historique de la décision.

| | |
|---|---|
| Statut | **Accepté** |
| Date | 23 novembre 2026 |
| Mise à jour | 24 novembre 2026 — cycle de vie et page de gestion |
| Complète | D-024 (produit pivot), D-025 (accueil portefeuille) |
| Portée | Modèle produit, catalogue d'accueil, filtres, fiches produit, gestion des unités |
| Décisions liées | C-06, C-09, C-10 |

### Contexte

L'accueil est un **catalogue de produits** (D-025). Une grille plate répond à « je
cherche un produit », pas à « comment le portefeuille est-il organisé ? ».

Les dimensions existantes ne suffisent pas à elles seules :

- le **value stream** dit pourquoi le produit existe et où il vit sur la carte ;
- le **domaine métier** classe la connaissance, en many-to-many ;
- l'**équipe accountable** possède le produit ;
- le **portefeuille** regroupe l'investissement, mais n'est pas encore projeté à L0 ;
- la **société / entité juridique** n'est pas un axe de carte (D-024 §5).

Il manque un axe **organisationnel** stable, lisible dans le catalogue et compatible avec
un groupe multi-entités : la **business unit**.

### Décision

#### 1. La business unit est un objet natif

```text
BusinessUnit
  id
  name
  description?
  parentId?: BusinessUnitId
  revision
```

- Elle est **facultative** : un produit peut ne pas en avoir.
- Elle est **unique** par produit (`BU-001`) : au plus une business unit d'appartenance.
- Elle peut avoir une **business unit parente**, sans imposer une hiérarchie complète.
- Elle ne crée ni équipe, ni domaine métier, ni value stream.

#### 2. Elle ne remplace aucun autre axe

| Axe | Question | Cardinalité |
|---|---|---|
| Business unit | Qui porte le portefeuille dans l'organisation ? | 0..1 par produit |
| Value stream | Pourquoi le produit existe ? | 1 principal |
| Domaine métier | Quelle connaissance ? | 0..n |
| Équipe accountable | Qui possède ? | 1 |
| Portefeuille | Comment investit-on ? | 0..1 principal |

La business unit est un **axe d'organisation**, pas une taxonomie. Elle ne déplace pas la
géographie de la carte dans cette tranche : L0 reste groupé par value streams.

#### 3. L'accueil groupe par business unit

- Si des business units existent, le catalogue affiche des **sections par business unit**,
  avec le nombre de produits.
- Les produits sans business unit forment le groupe **« Sans business unit »**.
- Si aucune business unit n'existe, le catalogue reste une grille plate et propose
  d'en créer une.
- Un filtre **Business unit** est disponible, sérialisé dans l'URL (`bu=…`).
- La carte produit affiche la business unit dans ses métadonnées.

#### 4. Création, gestion et rattachement

- La business unit se crée depuis le panneau **Créer** (`CreateKind::BusinessUnit`), avec
  un nom, une description et une unité parente facultative.
- L'accueil garde une entrée **permanente** : menu « ＋ Créer » et lien « Business units ».
  L'invitation de l'état vide n'est plus le seul chemin.
- La page `#/business-units` couvre le cycle de vie complet : créer, renommer, décrire,
  déplacer dans la hiérarchie, **fusionner** et **supprimer**. Elle liste aussi les
  produits non rattachés et permet de les rattacher en un geste.
- Chaque groupe du catalogue propose « ＋ Produit » (business unit présélectionnée) et
  « Gérer » (ouvre la page sur l'unité concernée).
- Le produit peut être créé avec une business unit, rattaché, détaché ou créé depuis sa
  fiche (`BusinessUnitCreate`), sans quitter la fiche.
- Une suppression détache les produits et fait remonter les sous-unités à la parente ;
  aucune donnée produit n'est supprimée.
- Une fusion déplace produits et sous-unités vers la cible, puis supprime la source ; la
  cible ne peut pas être une descendante de la source.
- Aucun rattachement n'est obligatoire ; l'absence n'est pas une anomalie.

#### 5. La carte reste lisible

La business unit ne devient **pas** un quartier L0 dans cette tranche. Elle peut :

- filtrer le catalogue ;
- colorer ou filtrer la carte plus tard (lentille Organisation) ;
- devenir un niveau de regroupement supérieur si le besoin multi-entités est confirmé.

Cela évite de superposer deux hiérarchies (business unit et value stream) sur la même
géographie.

### Conséquences

#### Positives

- L'accueil raconte l'organisation du portefeuille, pas seulement une liste.
- Les produits sans business unit ne sont pas perdus : un groupe explicite les accueille.
- Le modèle reste additif : `businessUnitId` est optionnel et sérialisé seulement s'il
  existe.
- La société juridique reste hors du modèle ; la business unit est l'axe organisationnel
  par défaut.

#### Négatives, acceptées

- Une business unit mal renseignée crée un groupe inutile ; le filtre, le renommage et la
  fusion permettent de la corriger sans perdre les rattachements.
- La carte L0 ne montre pas encore la business unit comme quartier : c'est une décision
  explicite, pas un oubli.
- Le premier lancement ne demande pas de business unit : elle reste facultative.

### Invariants vérifiés par des tests nommés

| Invariant | Test |
|---|---|
| Un produit a au plus une business unit | `product_has_at_most_one_business_unit` |
| Le nom d'une business unit est unique | `business_unit_names_are_unique` |
| Le catalogue filtre par business unit | `catalog_filters_by_business_unit` |
| Le catalogue groupe par business unit et isole les non rattachés | `catalog_groups_by_business_unit` |
| Le filtre business unit est restauré depuis l'URL | `home_deep_link_restores_product_filters` |
| La création d'une business unit ne crée rien d'autre | `business_unit_does_not_create_team_or_domain` |
| Une unité peut avoir une parente | `business_unit_can_have_a_parent` |
| Une modification refuse les cycles | `business_unit_update_renames_moves_and_rejects_cycles` |
| Une suppression détache les produits et replace les enfants | `business_unit_delete_detaches_products_and_reparents_children` |
| Une fusion déplace produits et enfants | `business_unit_merge_moves_products_and_children` |
| La page de gestion expose le cycle de vie | `business_units_page_manages_the_full_lifecycle` |
| L'accueil garde une création permanente | `home_has_a_permanent_create_entry_and_group_actions` |

### Références

- `functional-specifications.md` — FR-057, FR-082, FR-083.
- `docs/contracts/C-10-produit-carte-navigation.md` — `BU-001..003`, `ProductQuery`.
- `docs/contracts/C-06-routes.md` — paramètre `bu`.
- `docs/contracts/C-09-repository-surface.md` — `map_create_business_unit`,
  `map_set_product_business_unit`.
- `docs/ui-spec.md` — accueil groupé, fiche produit.

---

## D-028 — L'accueil devient le portail Vue d'ensemble (ex-Enterprise Landscape)

| | |
|---|---|
| Statut | **Accepté** — remplace D-025 §1 pour le point d'entrée ; navigation complétée par D-043 |
| Date | 3 décembre 2026 |
| Complète | D-024 (le produit est un pivot), D-025 (le portefeuille reste une lecture), D-027 (business units) |
| Portée | Accueil, routes, navigation, fiches domaine, `docs/ui-spec.md` |
| Décisions liées | D-012 (routage par fragment), D-023 (carte), D-026 (sujet de vue), D-043 (navigation) |

> **Renommage D-043.** Le portail est présenté dans l'interface sous le nom **Vue d'ensemble**.
> « Enterprise Landscape » reste le nom historique de cette décision et de sa section.

### Contexte

D-025 avait fait du portefeuille de produits le point d'entrée unique. Cette lecture reste
utile pour les équipes produit, mais elle ne constitue pas une porte d'entrée commune à tous
les architectes : un architecte métier, data, intégration, technologie ou sécurité n'entre pas
par un produit.

Le besoin est un **portail d'architecture d'entreprise** qui donne une lecture synthétique du
groupe et permet de changer de perspective sans revenir à un inventaire. Le portefeuille reste
accessible, mais comme une lecture parmi d'autres.

### Décision

#### 1. `/` est le portail Vue d'ensemble

`#/` (et `#/landscape`) ouvre le portail **Vue d'ensemble** (historiquement
**Enterprise Landscape**), avec une section **Lecture de l'entreprise**. Le portefeuille de
produits est déplacé sur `#/products`.

Les liens de filtres produits antérieurs (`#/?team=…`, etc.) continuent de résoudre vers le
portefeuille pour ne pas casser les liens partagés.

#### 2. Le paysage est une lecture du même référentiel

Le portail ne crée ni objets ni relations. Il propose trois projections :

- **Value streams** : value streams et produits rattachés — projection d'ouverture (D-045) ;
- **Capacités** : regroupement de présentation par familles de capacités ;
- **Organisation** : business units et équipes.

La quatrième projection « Domaines » de la version initiale de D-028 est supprimée par D-042 (le domaine métier n'existe plus).

Les regroupements de capacité sont une lecture d'affichage. La hiérarchie des capacités et
les relations du référentiel restent la source de vérité.

#### 3. Contexte d'architecture

La barre de contexte propose les filtres réellement portés par le modèle :

- business unit ;
- géographie (`Site`, D-029) ;
- date de référence ;
- recherche transverse (capacité, produit, application, interface).

L'état As-Is/To-Be reste porté par les vues authored ; la **date de référence** filtre les
interfaces.

Le contexte est partagé dans la coquille, persisté localement et appliqué au portail, au
catalogue produits (business unit et géographie), aux listes produits / équipes /
value streams / capacités de la Bibliothèque, à la Carte, à l'inventaire du Contrôle et aux
fiches business unit. Les anomalies, la couverture et les exports du Contrôle restent globaux.

#### 4. Perspectives et transformation

Les perspectives Business, Solution, Data, Integration, Technology et Security sont des
points d'entrée vers les espaces existants (bibliothèque, carte, contrôle, interfaces). Elles
ne créent pas d'espaces de modélisation cloisonnés.

Le bloc Transformation & gouvernance relie les roadmaps (vues et Stories), les standards
(couverture du métamodèle) et les décisions (revues) aux espaces existants.

#### 5. Fiche business unit

Une business unit (`#/business-units/:id`) devient une fiche de lecture qui agrège :

- capacités réalisées par les produits de l'unité ;
- value streams ;
- équipes et produits de l'unité ;
- applications, interfaces, information et technologie ;
- processus, initiatives et décisions lorsqu'ils existent.

La business unit **regroupe** les produits ; elle ne les possède pas et ne duplique aucune relation.
Les routes legacy `#/business-domains/:id` et `#/domains/:id` restent des alias de cette fiche.

### Conséquences

- Le catalogue produits reste la référence métier, mais n'est plus l'accueil ni une
  destination : il devient la **vue Produits de l'Explorer** (avenant Option B de D-043).
- D-025 §1 est remplacé pour le point d'entrée ; le reste de la décision (filtres, sémantique,
  états) reste applicable à la vue Produits déplacée.
- `docs/ui-spec.md` doit être lu avec cette mise à jour : §13.1 décrit l'Explorer et sa vue
  Produits (`#/products` en alias), pas `#/`.
- La barre de contexte est partagée par la coquille, le portail, l'Explorer, la
  Bibliothèque, la Carte, l'inventaire du Contrôle et les fiches business unit. La date de
  référence filtre les interfaces ; la géographie est portée par `Site` (D-029) et l'état
  d'architecture par les vues authored.

---

## D-029 — Contexte d'architecture : dimensions, périmètre et limites

| | |
|---|---|
| Statut | **Accepté** |
| Date | 4 décembre 2026 |
| Complète | D-025 (portefeuille), D-027 (business units), D-028 (portail) |
| Portée | Contexte transversal, filtres, persistance, date de référence |

### Décision

Le contexte d'architecture est composé de :

- la **business unit** ;
- la **géographie** (`Site`) ;
- la **date de référence** (ISO, persistée) ;
- la recherche, locale au portail.

La business unit, la géographie et la date sont persistées localement et partagées
par la coquille. Elles s'appliquent au portail Vue d'ensemble, au catalogue
produits, aux listes produits / équipes / value streams / capacités de la
Bibliothèque, à la Carte, à l'inventaire du Contrôle et aux fiches business unit.

La date de référence filtre les interfaces selon la disponibilité de leurs
versions : Carte, fiches business unit, compteur d'intégration du portail et inventaire
du Contrôle. Les compteurs d'interface des cartes produit et la Bibliothèque des
interfaces restent, à ce stade, des lectures globales.

### Limites assumées

**Mise à jour (4 décembre 2026).** L'**état d'architecture As-Is / Transition /
To-Be** est porté par chaque **vue authored** (`Diagram.architecture_state`,
sélecteur de l'Atelier). Il n'est pas un attribut des produits et n'est pas encore un
filtre global de contexte.

La **géographie** est une entité native `Site` (`Région`, `Pays`, `Ville`, `Site`,
`Datacenter`, `Cloud`) rattachée aux **business units** par `BusinessUnitSite` et aux
**nœuds de déploiement** par `TechnologyNode.site_id`. Les produits héritent de la
géographie de leur business unit et des sites des nœuds où leurs applications sont
déployées. Le contexte de géographie filtre le portail, le catalogue, la Carte, la
Bibliothèque, le Contrôle, les fiches business unit et les inventaires.

Une géographie ne doit pas être une chaîne libre ajoutée aux produits.

L'état d'architecture porte sur des vues ; il devra s'étendre aux roadmaps ou aux
versions d'architecture sans devenir un attribut global des produits.

### Conséquences

- Les filtres de contexte sont réels pour BU, géographie et date.
- Un produit est dans une géographie par sa BU ou par un nœud de déploiement de ses
  applications.
- L'état d'architecture est visible, filtrable dans la Bibliothèque et persisté au
  niveau de la vue, pas du produit.
- Les anomalies, la couverture et les exports du Contrôle restent globaux.
- L'état d'architecture reste à étendre aux roadmaps et versions d'architecture.

---

## D-030 — Le premier écran est le portefeuille de produits, l'Atelier devient secondaire

| | |
|---|---|
| Statut | **Historique** — remplacée par D-028 pour le point d'entrée |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-001) |

`#/products` ouvre le portefeuille de produits filtrable (`ProductQuery::home()`, D-025) ; la
carte est sur `#/map` (`MapQuery::map_default()`, scope entreprise, lentille Produit). Le
produit reste le pivot (D-024). L'Atelier reste accessible par `#/atelier` et par les
liens des surfaces. Les tests d'accueil du MVP3 sont réécrits : ils contredisaient
D-023/025 et sont remplacés par le portail D-028.

Preuve : `crates/ui/src/router.rs::products_route_opens_catalog`,
`crates/ui/src/router.rs::map_opens_enterprise_map`,
`crates/core/src/map.rs::map_opens_on_value_streams`, complétés par
`map_default_lens_is_value`, `map_products_are_the_only_nodes_at_l0` et les tests
`catalog_*` (D-025/D-045).

---

## D-031 — Migration additive : `Dataset.map`, pas de renommage destructif

| | |
|---|---|
| Statut | **Accepté** — migration additive |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-002) |

La couche native v0.4 vit dans un champ `map` additif de `Dataset`. Le `Domain` MVP3
reste lisible, ses routes restent résolues (`#/library/domains/:id`,
`#/view/domains/:id` → page **business unit**, alias legacy). Aucun snapshot MVP3 n'est invalidé.

Preuve : `Dataset` sérialise `#[serde(default)] map` ; test
`map_commands_survive_reload` ; alias de route dans `legacy_domain_routes_still_resolve`.

---

## D-032 — Deux types d'interface, un seul graphe

| | |
|---|---|
| Statut | **Accepté** — deux types d'interface, un seul graphe |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-003) |

`archifier_core::Interface` reste le binding de métamodèle MVP3.
`archifier_core::map::MapInterface` porte le niveau de navigation, l'exposition, le
fournisseur polymorphe et les versions de la carte. Aucune duplication d'objet : les
deux couches sont reliées par la même identité de référentiel et la carte ne crée pas de
diagramme.

---

## D-033 — Géographie déterministe, lentilles non géométriques

| | |
|---|---|
| Statut | **Accepté** — géographie déterministe |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-004) |

Le placement est calculé par quartier + grille stable, puis remplacé par les ancres
persistées (`MapAnchor`). Une lentille ne touche ni `x`, ni `y`, ni `w`, ni `h`.
Les liens profonds sérialisent `scope`, `level`, `lens`, `date` et `focus` ; `mode=edit`
n'est jamais transporté par un lien partagé.

Preuves : `map_keeps_geometry_across_lenses`, `map_temporal_cursor_does_not_mutate_layout`,
`projection_is_deterministic`, `map_deep_link_restores_context`.

---

## D-034 — Un niveau n'est proposé que si le périmètre porte son objet racine

| | |
|---|---|
| Statut | **Accepté** — zoom sémantique |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-005) |

Depuis un produit, on ne peut pas basculer sur le niveau Application sans avoir cliqué
une application. Cela évite une projection vide et respecte les règles `MAP-002` (cinq niveaux) et `MAP-006` (zoom sémantique) : le zoom est sémantique, pas un simple changement d'échelle. Les niveaux incompatibles sont grisés avec leur raison.

---

## D-035 — Les produits plateformes ne portent pas PRD-033

| | |
|---|---|
| Statut | **Accepté** — produits plateformes |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-006) |

Un produit `PLATFORM` est une utilité de la carte : il vit dans « Plateformes
partagées » et n'est pas signalé comme produit sans value stream. Il reste soumis à
PRD-007 (il doit exposer une interface).

---

## D-036 — L'exemple est un choix explicite, jamais un seed silencieux

| | |
|---|---|
| Statut | **Accepté** — exemple explicite |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-007) |

Le premier lancement reste vide. Un bouton « Charger un exemple » crée un référentiel
lisible (recherche, développement et industrialisation d'un manufacturier de
pneumatiques) et ne s'exécute que si la carte est vide : aucune donnée utilisateur
n'est écrasée.

---

## D-037 — Création inline non modale

| | |
|---|---|
| Statut | **Accepté** — création inline |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-008) |

La création depuis la carte s'ouvre dans un panneau du flux (`CreateTray`), sans
`<dialog>`, sans changement de route imposé. Les commandes sont validées par le dépôt
(PRD-001, PRD-009, PRD-024/025/026) avant toute écriture.

**Amendement du 7 décembre 2026 — fiches d'objet.** La création liée d'une fiche ne vit
plus dans la carte « Créer et lier » sous le schéma : un bouton **« + »** dans le schéma
ouvre les types disponibles, puis le formulaire s'affiche dans une boîte `<dialog>`
native. Une création réussie referme la boîte (`app.version`) et met à jour le schéma.
La carte et l'Atelier conservent leur création inline non modale (`CreateTray`).

---

## D-038 — La preuve de porte est exécutable

| | |
|---|---|
| Statut | **Accepté** — preuve exécutable |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-009) |

Une porte se juge sur `cargo test --workspace`, le build WASM et un parcours navigateur,
pas sur une capture. Le détail est dans `docs/v0.4/implementation-report.md`.

---

## D-039 — L'accueil est le portefeuille de produits

| | |
|---|---|
| Statut | **Historique** — remplacée par D-028 |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-010) |

`/` rend le catalogue produits filtrable (`ProductQuery::home()`) ; `/map` rend la carte
(`MapQuery::map_default()`). Le value stream reste un quartier de carte et une facette de
filtre, pas le sommaire du portefeuille. Décision : D-025.

---

## D-040 — Mise en œuvre de D-026 : la vue a un sujet facultatif

| | |
|---|---|
| Statut | **Accepté** — consolide D-026 |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-011) |

`/atelier` crée directement une vue. `Diagram.subject_id` référence un produit, une capacité
ou un value stream ; `None` est une **vue libre**. Le sujet est modifiable dans l'en-tête de
la vue et les fiches objet listent leurs vues authored. L'ancien domaine d'atelier devient
l'espace interne `vues-libres`, créé à la demande et filtré de la Bibliothèque.
Décision : D-026. Preuve : `view_subject_acceptance`,
`atelier_does_not_require_a_perimeter`, `object_pages_list_authored_views`.

---

## D-041 — Mise en œuvre de D-027 : la business unit comme axe d'organisation

| | |
|---|---|
| Statut | **Accepté** — consolide D-027 |
| Date | 19 novembre 2026 |
| Origine | `docs/v0.4/decision-log.md` (D-012) |

`BusinessUnit` est un objet natif facultatif ; `Product.businessUnitId` est 0..1. Le
catalogue d'accueil groupe les produits par business unit dès qu'il en existe, avec un
groupe « Sans business unit ». Le filtre `bu` est sérialisé dans l'URL. La carte L0 conserve
les value streams comme quartiers ; la business unit ne déplace pas la géographie.
Décision : D-027. Preuve : `catalog_filters_by_business_unit`,
`catalog_groups_by_business_unit`, `product_has_at_most_one_business_unit`.

---

## D-042 — La business unit reste l'unité d'organisation ; suppression du domaine métier

| | |
|---|---|
| Statut | **Accepté** — remplace la séparation domaine métier / business unit de D-023 §2 et D-027 |
| Date | 4 décembre 2026 |
| Portée | Modèle natif, portail, catalogue, carte, fiches, routes, migration de snapshot |
| Décisions liées | D-023, D-027, D-028, D-029, D-031, D-041 |

### Contexte

D-023 puis D-027 avaient séparé deux notions :

- le **domaine métier** (`BusinessDomain`), classification de connaissance en many-to-many ;
- la **business unit** (`BusinessUnit`), axe d'organisation du portefeuille.

Cette séparation a produit deux objets concurrents pour la même réalité. L'exemple de
démonstration créait ainsi une business unit « Industrialisation » et un domaine métier
« Industrialisation », une business unit « Qualité & Conformité » et un domaine
« Qualité & Homologation ». Le portail affichait en outre un onglet « Domaines » qui
listait les domaines métier, et des tuiles « domaines » codées en dur dans la vue
Capacités. Le mot « domaine » désignait donc encore trois choses différentes.

Le vocabulaire de l'organisation est plus simple : **la business unit est l'unité
d'organisation**. Elle ne doit pas être confondue avec une classification de connaissance.

### Décision

#### 1. Un seul objet d'organisation

`BusinessUnit` reste le nom du modèle et de l'interface. Il conserve son identité, son
nom, sa description, son parent facultatif, sa géographie et son rattachement 0..1 aux
produits.

`BusinessDomain`, `Product.businessDomainIds`, `MapFilter.businessDomainIds`,
`ProductQuery.businessDomainIds` et `CreateKind::BusinessUnit` sont supprimés.
La business unit ne classe plus : elle regroupe, et elle porte l'organisation.

#### 2. Routes et contexte

- Canonique : `#/business-units` (gestion) et `#/business-units/:id` (fiche).
- Alias conservés : `#/domains`, `#/business-domains/:id`,
  `#/library/domains/:id`, `#/view/domains/:id`.
- Le filtre de contexte reste `context_bu`, libellé « Business unit ».
  L'ancienne clé locale `archifier:context_domain` est lue comme repli.
- Les paramètres `bu` et `domain` des liens produits désignent tous deux la business unit.

#### 3. Le domaine historique devient un espace de vues

Le `Domain` historique (`responsible_domain_id`) reste un conteneur interne
d'intégrité pour les vues, éléments et interfaces. Il n'est plus présenté comme un
domaine métier : l'interface l'appelle **espace de vues**. Il ne participe ni au
portail, ni au catalogue, ni aux fiches business unit.

#### 4. Portail et vues

Le portail (**Vue d'ensemble** depuis D-043) expose trois projections : **Capacités**,
**Value streams**, **Organisation** (business units). Les `DOMAIN_LABELS` codés en dur
(« Ingénierie produit », « Matériaux & formulation »…) sont supprimés : la vue Capacités
affiche les capacités réelles, avec leur maturité, leur criticité, leurs produits et leurs
applications.

### Migration

La migration est **additive et idempotente**, exécutée au chargement du snapshot :

1. chaque ancien `map.domains` est fusionné dans `map.business_units` par identifiant
   ou par nom insensible à la casse ;
2. un produit sans business unit reçoit son premier ancien domaine ; un produit qui
   avait déjà une business unit la conserve ;
3. `business_domain_ids` et `domains` sont retirés du snapshot réécrit.

Aucun produit, aucune équipe et aucun historique ne sont supprimés.

### Conséquences

- Un seul mot visible : **business unit**. Le domaine métier séparé n'existe plus.
- Les données existantes sont conservées ; les domaines métier fusionnés restent
  visibles comme business units, rattachés aux produits qui n'avaient pas d'unité.
- Les pages historiques `#/domains` et `#/business-domains/:id` continuent de résoudre.
- Preuves : `legacy_business_domains_are_merged_into_domains`,
  `domain_is_the_business_unit_and_owns_the_product`,
  `business_units_route_is_addressable`, `legacy_domain_routes_still_resolve`.

---

## D-043 — Navigation simplifiée : trois destinations, périmètre et date distincts, organisation

| | |
|---|---|
| Statut | **Accepté** — complète D-028 et D-042 ; **avenant Option B (6/12/2026) : Explorer remplace Portefeuille comme destination** |
| Date | 5 décembre 2026 (avenant 6 décembre 2026) |
| Portée | Coquille, navigation principale, contexte, portail, espace Organisation, documentation |
| Décisions liées | D-023, D-025, D-028, D-029, D-042 |

### Contexte

D-023 avait fait de la Carte le point d'entrée. D-028 l'a remplacée par un portail
Enterprise Landscape. D-042 a conservé la business unit comme unité d'organisation.
La navigation a gardé les sédiments des trois étapes :

- **Landscape**, nom anglais de section, promu destination ;
- **Produits**, **Carte** et **Atelier** au même niveau, alors que l'Atelier est une surface
  d'édition secondaire ;
- **Business units** à la fois filtre de contexte, onglet du portail et page de gestion,
  avec deux liens identiques dans le bandeau ;
- un panneau **Contexte** qui mélangeait business unit, géographie, date et administration
  des sites.

Le résultat était lisible par son auteur, pas par un architecte qui découvre l'outil.

### Décision

#### 1. Trois destinations de lecture

La navigation principale expose exactement :

| Destination | Route | Rôle |
|---|---|---|
| **Vue d'ensemble** | `#/` | Portail de lecture : capacités, value streams, organisation |
| **Explorer** | `#/explore` | Annuaire multi-objets et espace personnel ; la vue Produits est `#/products` (alias) |
| **Carte** | `#/map` | Drill-down spatial L0 → L4 |

L'**Atelier** passe dans le menu secondaire « ⋯ » avec la Bibliothèque, l'Organisation,
le Contrôle, la Recherche et les Réglages. Il reste atteignable depuis les fiches et les
vues, mais n'est plus une destination de lecture.

#### 2. Une destination, une fonction

- Le **contexte** filtre : **Périmètre** (business unit, géographie) et **Date de référence**
  sont deux contrôles distincts, persistés et visibles.
- L'**Organisation** gère : business units (`#/business-units`) et géographies (`#/sites`).
  Le libellé de navigation est « Organisation » ; « Business unit » reste le nom de
  l'objet et du champ de filtre.
- L'**Atelier** édite.
- Le **portail** lit et oriente : ses tuiles ouvrent les fiches, la carte poursuit le
  drill-down.

Aucun objet du modèle n'est promu destination de navigation. Aucun mot ne désigne à la
fois une page, un filtre et un onglet. L'**Explorer** respecte cette règle : il est défini
par sa fonction (trouver, retrouver, revenir), pas par le type Produit ; la vue Produits est
une vue parmi d'autres.

#### 3. Portail et drill-down

Le portail s'appelle **Vue d'ensemble** dans l'interface. Sa section principale est
**Lecture de l'entreprise** et expose trois projections : **Value streams** (ouverture,
D-045), **Capacités**, **Organisation**. Chaque tuile mène à la fiche de l'objet. Le
parcours de référence reste :

```text
Vue d'ensemble → Carte → Produit → Application → Infrastructure
```

#### 4. Libellés et doublons

- « Landscape » disparaît de l'interface ; la route `#/landscape` reste un alias.
- Le lien « Business units » en double dans le bandeau est supprimé.
- L'onglet « Business units » du portail devient « Organisation ».
- La page `#/business-units` s'intitule « Organisation » et donne accès aux géographies.
- Dans la navigation, **« Explorer » désigne l'annuaire multi-objets** (`#/explore`) : le
  catalogue produit en est la **vue Produits** (`#/products`, alias). L'objet natif
  `Portfolio` reste une cible non exposée en v0.4 ; le mot « portefeuille » ne désigne plus
  une destination de lecture.

#### 5. Avenant Option B — Explorer remplace Portefeuille

**Constat.** Une destination nommée « Portefeuille » qui n'est qu'un catalogue de produits
contredit le §2 : elle promeut un type d'objet au rang de destination et glisse vers
l'inventaire. Le produit reste le **pivot de lecture et de responsabilité**, mais il n'a pas
à être **la** destination.

**Décision.**

- Les trois destinations deviennent **Vue d'ensemble** (`#/`), **Explorer** (`#/explore`) et
  **Carte** (`#/map`).
- L'**Explorer** est un annuaire multi-objets : produits, value streams, capacités,
  applications, interfaces, équipes, business units, infrastructure. Le type est un filtre
  de premier rang, pas la page.
- La **vue Produits** (`#/explore?type=product`, alias `#/products`) conserve le catalogue,
  ses cartes, ses filtres et ses liens profonds. Elle n'est plus une destination.
- L'Explorer porte un **espace personnel** : favoris, responsabilités dérivées de
  `Team.memberUserIds`, récents et vues sauvegardées. Ces listes sont locales à l'utilisateur
  et hors du snapshot ; elles ne deviennent pas des faits d'architecture.
- La responsabilité reste portée par l'**équipe** ; l'appartenance utilisateur↔équipe sert
  uniquement à personnaliser la lecture. Aucun objet ne reçoit de propriétaire individuel.

**Conséquences.** Le produit reste un pivot pour la carte, les fiches et les parcours ; il
n'est plus une destination. La recherche, la carte et l'Explorer couvrent la navigation ;
les favoris et responsabilités couvrent le retour au travail. Le vocabulaire « portefeuille »
reste réservé à l'objet natif `Portfolio` (cible non exposée) et au niveau de carte L1.

### Conséquences

- `functional-specifications.md` : FR-055/FR-082/FR-084 corrigées, FR-085 et FR-086 ajoutées.
- `docs/ui-spec.md` : §0, §1, §13.1, §13.1.1 à §13.1.4 et §16 alignés.
- `docs/contracts/C-06-routes.md` : `#/` portail, `#/explore` Explorer, `#/products` alias
  vue Produits, `#/organisation` alias de gestion.
- `docs/contracts/C-10-produit-carte-navigation.md` : `ExplorerQuery`, espace personnel,
  `Team.memberUserIds`.
- La coquille n'a plus qu'un contrôle de périmètre et un contrôle de date.
- `#/explore` est livrée ; `#/products` reste un alias de la vue Produits.

---

## D-044 — Source unique documentaire : contrats normatifs, specs narratives

| | |
|---|---|
| Statut | **Accepté** — complète D-022, D-023, D-028 et D-043 |
| Date | 6 décembre 2026 |
| Portée | Documentation : contrats, specs fonctionnelle/UI/technique, décisions, CI |
| Décisions liées | D-022, D-023, D-028, D-043 |

### Contexte

L'audit `docs/contracts-audit-2026-12-06.md` a montré que les mêmes faits exacts vivaient
souvent dans deux à quatre documents :

- 35 identifiants `PRD-*` / `BU-*` étaient définis à la fois dans la spec fonctionnelle et
  dans C-10, avec 30 textes différents ;
- trois tables de routes coexistaient (C-06, C-10 §9, spec technique §15.2) et la route
  d'accueil avait plusieurs versions ;
- `ViewCommand` et le schéma de layout étaient recopiés dans la spec technique, avec
  l'ancien modèle ;
- `MAP-020` avait désigné successivement l'accueil et une ancre.

La duplication n'était pas théorique : elle avait déjà produit des contradictions
d'implémentation.

### Décision

1. **Un fait normatif a un seul document propriétaire.** Les autres documents le résument
   en trois lignes maximum, avec un lien et un statut « informatif ».
2. Les **contrats** possèdent les faits exacts : types, schémas, routes, paramètres,
   tokens, codes, cardinalités, noms de tests.
3. Les **spécifications** possèdent le récit et l'intention : problème, parcours, écrans,
   gestes, `FR/NFR`, scénarios, architecture.
4. **C-06** est l'unique registre des routes, alias et paramètres d'URL, y compris les
   paramètres de carte et les URIs `arch://`.
5. **C-10** possède le modèle de domaine et la projection ; il ne duplique plus les routes.
6. **C-08** est le registre des codes : il dit qui possède chaque famille et ne recopie
   plus `MM-*`, `BR-*`, `PRD-*` ou `MAP-ERR-*`.
7. La chaîne d'autorité est **décision → contrat → spec dérivée → code/tests**.
8. Un contrôle `npm run check:docs` vérifie les liens, les définitions d'identifiants
   dupliquées et les routes canoniques.

### Conséquences

- `docs/documentation-governance.md` fixe la matrice de propriété et les règles de revue.
- `docs/contracts/C-06-routes.md` 1.9 est aligné sur `crates/ui/src/router.rs` et inclut
  les routes cibles non encore parsées.
- `docs/contracts/C-10-produit-carte-navigation.md` 1.8 renvoie à C-06 pour les routes ;
  `MAP-026` (accueil) est retiré, `MAP-020` reste l'ancre de position.
- `docs/contracts/C-08-codes.md` 1.2 devient un registre.
- `functional-specifications.md` ne redéfinit plus `PRD-*`/`BU-*` ; `docs/ui-spec.md` ne
  redéfinit plus les niveaux, lentilles et tokens ; `technical-specifications.md` ne
  recopie plus `ViewCommand`, le layout ni le plan de routes.
- Les documents historiques (rapports de vagues, addenda de lots) restent informatifs et
  ne sont pas réécrits.

---

## D-045 — Le value stream est l'entrée métier ; la capacité reste le socle partagé

| | |
|---|---|
| Statut | **Accepté** — complète D-024 (lentille par défaut), D-028 et D-043 (portail) |
| Date | 6 décembre 2026 |
| Portée | Portail, carte, capability map, fiches capacité et value stream, C-10, `docs/ui-spec.md` |
| Décisions liées | D-023, D-024, D-028, D-043 |

### Contexte

Le portail exposait trois projections à égalité et s'ouvrait sur les capacités. La
capability map ne permettait pas de lire la couverture d'un value stream : les étapes
restaient globales et les produits n'étaient filtrés que par business unit. Le métier entre
pourtant par la chaîne de valeur, pas par l'inventaire des aptitudes.

### Décision

1. **Le value stream est l'entrée métier.** Le portail **Vue d'ensemble** s'ouvre sur la
   projection **Value streams** ; capacités et organisation restent des projections du même
   référentiel.
2. **La carte s'ouvre en lentille `VALUE` à L0/L1.** `MapLens::default_for` renvoie `VALUE`
   pour `ENTERPRISE` et `PORTFOLIO`, `INTERFACE` pour `PRODUCT`/`APPLICATION` et
   `TECHNOLOGY` pour `INFRASTRUCTURE`. `MapQuery::default()` et `MapQuery::map_default()`
   portent `lenses: vec![MapLens::Value]`. Un lien profond qui précise `lens` reste
   prioritaire.
3. **La capability map accepte un périmètre value stream.**
   `CapabilityHeatmapScope { business_unit, value_stream }` filtre les produits retenus :
   un produit appartient au périmètre s'il a ce value stream comme value stream principal
   ou s'il contribue à l'une de ses étapes. Les étapes prises en compte sont celles du
   value stream ; les applications sont déduites des produits retenus.
4. **La hiérarchie des capacités n'est jamais filtrée.** Une capacité non réalisée dans le
   périmètre reste listée et signalée comme écart : les capacités habilitantes sans étape
   restent visibles.
5. **La fiche value stream expose sa couverture capacitaire.** Elle réutilise la capability
   map dans le périmètre du stream, avec le résumé `capacités · couvertes · écarts ·
   partagées`.
6. **La capacité reste partagée et stable.** Aucun value stream ne possède une capacité ;
   le périmètre est une lecture, jamais un containment.

### Conséquences

- C-10 §4.4 porte `PRD-034` et `PRD-035` ; §7 précise le périmètre de la lentille
  `CAPABILITY` ; §12 nomme les tests de couverture.
- `crates/core/src/map.rs` expose `CapabilityHeatmapScope` et
  `capability_heatmap(data, scope)`.
- `crates/ui/src/landscape.rs` ouvre le portail sur `LandscapeView::ValueStreams`.
- `crates/ui/src/map/pages.rs` ajoute le sélecteur de value stream sur la page capacité et
  la section « Couverture capacitaire » sur la fiche value stream.
- Les tests nommés `map_default_lens_is_value`,
  `capability_heatmap_scopes_to_value_stream` et
  `capability_heatmap_keeps_gaps_in_value_stream_scope` prouvent la décision. Le test
  `map_default_lens_is_product` devient `map_default_lens_is_value`.
