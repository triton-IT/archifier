# Gouvernance documentaire — une source par fait normatif

| | |
|---|---|
| **Document** | Règles de propriété entre contrats, spécifications et décisions |
| **Date** | 6 décembre 2026 |
| **Statut** | **Normatif** (D-044) |
| **Portée** | `docs/contracts/`, `functional-specifications.md`, `docs/ui-spec.md`, `technical-specifications*.md`, `docs/technical-specifications-decisions.md` |
| **Vérification** | `npm run check:docs` (CI) |

## 1. Règle

> **Un fait normatif = un document propriétaire.**  
> Les autres documents peuvent le résumer en trois lignes maximum, avec un lien explicite et la mention « informatif ».

Un fait normatif est une valeur exacte qu'un test, un validateur ou une revue peut contredire : type, champ, schéma, route, paramètre, token, code, cardinalité, règle de validation, nom de test.

Les récits, intentions, parcours, écrans, gestes et critères d'acceptation restent dans les spécifications. Ils ne sont pas des faits exacts au sens de cette règle.

## 2. Statut des documents

Chaque document porte un statut en en-tête :

| Statut | Sens | En cas de contradiction |
|---|---|---|
| **Normatif** | Le fait est opposable ; un écart est un défaut. | Le contrat gagne. |
| **Informatif** | Le document raconte, illustre ou résume. | Le document propriétaire gagne. |
| **Dérivé** | Le document est généré ou recopié ; il cite sa source. | La source gagne ; le dérivé est régénéré. |

Un document peut être **normatif pour un sujet et informatif pour un autre**. La matrice §3 tranche sujet par sujet.

Les contrats `C-01..C-10` sont **normatifs par construction** ; le registre
[`docs/contracts/README.md`](contracts/README.md) porte le statut du dossier et la règle de
gel. Les specs portent leur propre statut en en-tête.

## 3. Matrice de propriété

| Sujet | Autorité normative | Documents dérivés / informatifs |
|---|---|---|
| Types, commandes, idempotence, plan d'effets | **C-01** | `technical-specifications.md` §14.4 (résumé), `docs/ui-spec.md` §11 (gestes) |
| Layout schéma 2, champs, migration | **C-02** | `technical-specifications.md` §14.1 (schéma 1 historique) et §14.4.1 (lien) |
| Intentions authored | **C-03** | `docs/ui-spec.md` §10.1, `technical-specifications.md` §14.4.1 |
| Croquis / brouillon / validé | **C-04** | `docs/ui-spec.md` §9, C-01 |
| Modèles de vue JSON | **C-05** | `assets/view-templates/` |
| Routes, alias, paramètres d'URL | **C-06** | `docs/ui-spec.md` §13 (noms d'écran), `technical-specifications.md` §15.2 (lien), C-10 §9 (lien) |
| Tokens et valeurs visuelles | **C-07** | `docs/ui-spec.md` (noms de tokens uniquement) |
| Registre des codes | **C-08** | `technical-specifications.md` §8, `functional-specifications.md` §Atelier, C-10 §11 |
| Surface `Repository` | **C-09** | `technical-specifications.md` §15.3 |
| Domaine `Product`, `Team`, etc. | **C-10 §2–5** | `functional-specifications.md` §4 (résumé + `FR-*`) |
| Projection, lentilles, ancres | **C-10 §6–8/§10** | `functional-specifications.md` §5 (parcours), `docs/ui-spec.md` §4–7 (rendu) |
| Décisions et justifications | **`docs/technical-specifications-decisions.md`** | Contrats (journal de révision), specs (contexte) |

## 4. Chaîne d'autorité

```text
Décision (D-xxx)  →  Contrat (C-xx)  →  Spécification dérivée  →  Code / tests
```

La source racine est la **décision**, pas le document qui la raconte. Un contrat cite les décisions qu'il applique ; une spec cite les contrats qu'elle résume. Une spec ne doit pas être citée comme « source » d'un contrat si elle-même renvoie au contrat.

## 5. Règles d'écriture

1. Une spec ne recopie pas un bloc Rust, JSON Schema ou une table de valeurs exactes d'un contrat.
2. Une spec peut citer un identifiant (`PRD-001`, `MAP-020`, `DSG-002`) pour expliquer un parcours ; elle ne le redéfinit pas.
3. Un contrat ne recopie pas une route déjà définie par C-06 ; il renvoie à C-06.
4. Un code (`DSG-*`, `MAP-*`, `PRD-*`, etc.) a un seul propriétaire de définition ; C-08 en tient le registre.
5. Un test nommé est défini une seule fois, dans le contrat propriétaire du comportement.
6. Toute suppression de contenu dans un contrat est une révision mineure documentée dans le journal de gel.

## 6. Revue de porte

Une porte documentaire est **NO-GO** si :

- `npm run check:docs` échoue ;
- un fait exact est défini dans deux documents ;
- une route est décrite hors de C-06 ;
- un identifiant de règle a deux textes différents ;
- un document n'a pas de statut ;
- un lien relatif est cassé ;
- une spec technique recopie un type de C-01/C-02.

## 7. Exceptions

Les documents historiques (`docs/technical-specifications-lot1..3.md`, rapports de vagues, journal de décisions) peuvent contenir des états anciens. Ils sont **informatifs** et ne participent pas à la vérification de cohérence. Le présent document ne réécrit pas l'histoire ; il fixe la règle pour les documents courants.
