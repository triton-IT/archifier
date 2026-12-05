# E2E — chaîne de conception

Ces tests dérivent de `functional-specifications.md` (FR-040..054, Gherkin), de
`docs/ui-spec.md` et de `docs/technical-specifications-decisions.md` (D-023/024/025/028)
pour l'accueil (portail Enterprise Architecture, portefeuille de produits sur `#/products`,
carte sur `#/map`, Atelier sur `#/atelier`). Ils ne corrigent jamais le produit : un échec
est un signalement.

## Prérequis

```powershell
.\scripts\build.cmd
npm ci
npx playwright install chromium
npm run test:e2e
```

Le serveur statique est démarré automatiquement par `playwright.config.ts`
(`webServer`). En local, un serveur déjà lancé sur `4173` est réutilisé.

## Scénarios couverts

| Scénario | Fichier | Points |
|---|---|---|
| `/` ouvre le portail Enterprise Architecture, `#/products` le portefeuille | `design-chain.spec.ts`, `landscape.spec.ts` | D-028 |
| Charger l'exemple, lire le paysage, ouvrir le portefeuille | `landscape.spec.ts` | D-028 |
| Contexte Domaine / date persisté après rechargement | `landscape.spec.ts` | D-029 / D-042 |
| Géographie créée et proposée dans le contexte | `landscape.spec.ts` | D-029 |
| État d'architecture porté par une vue authored | `landscape.spec.ts` | D-029 |
| Filtres de carte et superposition de lentilles | `landscape.spec.ts` | C-10, `MAP-016` |
| Analyse d'impact depuis l'inspecteur | `landscape.spec.ts` | FR-072 |
| Déposer, nommer, formaliser, publier (chaîne Atelier historique) | `design-chain.spec.ts` | **fixme** — à réécrire |
| `DSG-001` : formalisation incomplète | `design-chain.spec.ts` | VD-07 |
| `DSG-003` : publication avec croquis | `design-chain.spec.ts` | C-04 |
| Routes `arch://` non cassées | `design-chain.spec.ts` | VD-01 |

## Exécution manuelle équivalente (vérifiée le 18/11/2026)

1. Ouvrir `http://127.0.0.1:4173/` : l'Atelier s'affiche.
2. Choisir « Paysage applicatif », un sujet facultatif (ou « Vue libre »), « Créer cette vue ».
3. Cliquer un composant dans la palette : le croquis est sélectionné, l'inspecteur
   propose type et domaine.
4. `F2` / double-clic : renommer sur place.
5. « Formaliser » : le croquis devient un nœud `VALIDÉ`.
6. Outil Relation, cliquer deux nœuds : la barre ne propose que les relations
   autorisées ; « Relier » crée l'arête.
7. « Zone de domaine », sélectionner la zone, choisir une interface, « Rattacher ».
8. Champ date `2027-08-01` : le port passe « Expirée » sans déplacement.
9. « Publier » avec un croquis : `DSG-003` ; retirer le croquis, publier : succès.
10. « Copier le lien », le rouvrir : posture lecture, zoom et curseur restitués.
11. Bibliothèque : couvertures ; Contrôle : anomalies et inventaire, aucune création.
12. Recharger : la vue, le cadrage et les croquis sont restaurés.

## Limite connue

La chaîne complète de l'Atelier (`chaîne de conception`) est marquée `fixme` :
ses sélecteurs historiques ne correspondent plus au comportement actuel de
l'éditeur. Les tests `DSG-001`, `DSG-003`, les routes `arch://` et les parcours
portail / contexte / carte / impact sont exécutés en CI.

Les scénarios manuels ci-dessus restent la référence fonctionnelle de l'Atelier
jusqu'à la réécriture de ce test.
