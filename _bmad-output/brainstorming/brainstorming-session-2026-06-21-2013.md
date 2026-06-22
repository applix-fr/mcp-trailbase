---
stepsCompleted: [1, 2, 3, 4]
inputDocuments: []
session_topic: 'Conception du serveur MCP Rust v1 pour TrailBase — spécification exploitable'
session_goals: |
  Priorité 1: Périmètre fonctionnel v1 (tools, resources, prompts)
  Priorité 2: Matrice de permissions (read-only / builder / admin)
  Priorité 3: Architecture du binaire Rust (modules, transport stdio, rmcp)
  Priorité 4: Cas d'usage concrets agent → MCP → TrailBase
  Priorité 5: Distribution et roadmap (binaire + Docker)
selected_approach: 'ai-recommended'
techniques_used: ['Question Storming', 'Morphological Analysis', 'Reverse Brainstorming']
ideas_generated: ['introspection_progressive', 'matrice_morphologique', 'regles_securite', 'architecture_modules', 'scope_v1']
context_file: ''
session_active: false
workflow_completed: true
---

# Brainstorming Session Results

**Facilitator:** Herold
**Date:** 2026-06-21

## Session Overview

**Topic:** Conception du serveur MCP Rust v1 pour TrailBase — spécification exploitable pour commencer l'implémentation

**Goals:**
1. Périmètre fonctionnel de la v1 (tools MCP, resources, prompts)
2. Matrice de permissions (read-only / builder / admin)
3. Architecture du binaire Rust (modules, transport stdio, rmcp)
4. Cas d'usage concrets agent → MCP → TrailBase
5. Distribution et roadmap (binaire + Docker)

## Technique Selection

**Approach:** AI-Recommended Techniques

**Recommended Techniques:**
- **Question Storming:** Générer les bonnes questions pour cadrer le scope v1 avant de concevoir — 70+ questions structurantes sur la découverte d'instance, schéma, permissions, auth, risque, migrations, realtime, endpoints custom.
- **Morphological Analysis:** Explorer systématiquement les combinaisons (modes d'accès × catégories d'outils × primitives MCP) pour couvrir 8 surfaces sans angle mort.
- **Reverse Brainstorming:** "Comment un assistant pourrait causer des dégâts ?" — ~40 modes de défaillance identifiés sur les trois modes.

---

## Principes Fondateurs

### Les trois modes d'accès
- **Read-only** : lecture, introspection, diagnostics. Ne peut ni écrire ni proposer.
- **Builder** : lecture + écriture sur records + proposition de migrations + endpoints. Ne peut pas appliquer ni modifier la config.
- **Admin** : tout pouvoir, avec garde-fous (confirmations, dry-run, audit).

### Introspection progressive
La profondeur d'exposition varie par mode — la visibilité est une forme d'autorisation :
- **Read-only** : vue utile (noms, types, capacités minimales). Pas de détail d'écriture, pas de mécanique d'exécution.
- **Builder** : détail fonctionnel (schéma complet, contrats endpoints, migrations).
- **Admin** : tout (config, logs, code, diagnostics).

### Sémantique MCP
- **Resource** = "voici la vérité sur l'objet" (contexte)
- **Tool** = "fais quelque chose à partir de cette vérité" (action)
- **Prompt** = "aide-moi à raisonner sur cette vérité" (workflow guidé)

### Règle de symétrie structurelle
La matrice garde 3 lignes (read-only / builder / admin) même quand l'implémentation est identique. La fusion est tolérée dans le code, pas dans le modèle conceptuel.

---

## Matrice des Surfaces (Morphological Analysis)

### Schéma / Tables
| Cellule | read-only | builder | admin |
|---|---|---|---|
| Catalogue global (`trailbase://schema`) | resource (noms, résumé) | resource (détail) | resource (complet) |
| Détail table (`trailbase://table/{name}`) | resource (colonnes, types) | resource (complet) | resource (complet) |
| Diagnostics / health | — | tool | tool |
| Proposer changement | — | tool (propose) | tool |

### Record APIs (CRUD)
| Cellule | read-only | builder | admin |
|---|---|---|---|
| Lire un record | tool | tool | tool |
| Lister / query | tool | tool | tool |
| Créer un record | — | tool (guard) | tool |
| Mettre à jour | — | tool (guard) | tool |
| Supprimer | — | v1.1 (guard fort) | tool (guard fort) |

### Capacités (cross-cutting)
| Cellule | read-only | builder | admin |
|---|---|---|---|
| `trailbase://capabilities` | resource (lecture seulement, existence des autres opérations sans mécanique) | resource (complet) | resource (complet) |

### Authentification
| Cellule | read-only | builder | admin |
|---|---|---|---|
| Découvrir flows | resource (noms) | resource (détail) | resource (config complète) |
| Login / refresh / logout | tool | tool | tool |
| Gérer utilisateurs | — | — | tool admin |
| Configurer auth | — | resource (vue) | tool |

### Migrations
| Cellule | read-only | builder | admin |
|---|---|---|---|
| Lister | resource (présence seulement) | resource (détail + SQL) | resource (complet) |
| Proposer / générer | — | tool (plan) | tool (plan) |
| Appliquer | — | — | tool (confirmation + dry-run) |
| Revert | — | — | tool (confirmation forte) |

### Endpoints Custom
| Cellule | read-only | builder | admin |
|---|---|---|---|
| Catalogue | resource (noms seulement) | resource (noms + contrat I/O) | resource (complet) |
| Appeler | — | tool (guard) | tool |
| Déployer / supprimer | — | — | tool critique |

### Realtime / Subscriptions
| Cellule | read-only | builder | admin |
|---|---|---|---|
| Découvrir support | resource (oui/non par table) | resource (détail) | resource (complet) |
| S'abonner | tool opt-in (watch) | tool | tool |

### Configuration Instance
| Cellule | read-only | builder | admin |
|---|---|---|---|
| Voir config | resource (version, infos basiques) | resource (détail) | resource (complet) |
| Modifier config | — | — | tool critique |

---

## Règles de Sécurité (extraites du Reverse Brainstorming)

### Deny-by-default
Toute combinaison non explicitement autorisée est refusée. Les décisions passent par `AccessPolicy`, pas par des `match` dispersés.

### Garde-fous par mode
- **Read-only** (7 modes de défaillance) : resources redigérées, pas de mécanique d'écriture, subscriptions surveillées, vue filtrée.
- **Builder** (12+ modes de défaillance) : budget de volume (limiter propositions simultanées), diffs obligatoires, séparation proposer/approuver, marquage de criticité.
- **Admin** (20+ modes de défaillance) : confirmation explicite pour actions destructrices, dry-run obligatoire, audit logging structuré, blocage par politique externe.

### Principes de défense transverses
1. Confirmation obligatoire pour action destructrice
2. Dry-run / preview avant application
3. Diffs lisibles avant validation (builder → admin)
4. Budget de volume par cycle (migrations, endpoints, proposals)
5. Séparation stricte : proposer ≠ approuver ≠ exécuter
6. Journalisation d'audit de toutes les décisions
7. Redaction des resources par mode (pas de contexte trop riche)
8. Marquage de criticité sur les endpoints custom et migrations
9. Blocage par politique externe pour opérations à fort impact
10. Interdiction des `match` directs sur `AccessMode` en dehors du module `permissions/`

---

## Architecture des Modules Rust

```
mcp-trailbase/
├── Cargo.toml                     # workspace
├── crates/
│   ├── mcp-trailbase-core/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── domain/            # Types partagés : Mode, RiskLevel, Capabilities, Table, Record
│   │       ├── error.rs           # Erreurs MCP, backend, policy, guard, config
│   │       ├── permissions/       # Module central + traits (AccessPolicy, GuardPolicy, AuditSink)
│   │       ├── backend/           # Client HTTP TrailBase, adaptateur API, retries, token attachment
│   │       ├── auth/              # Login, session mémoire, refresh, logout
│   │       ├── schema/            # Catalogue global + table detail
│   │       ├── records/           # CRUD records
│   │       ├── migrations/        # Découvrir, proposer, appliquer
│   │       ├── endpoints/         # Catalogue, contrat, appel
│   │       ├── realtime/          # Subscriptions, events
│   │       ├── instance/          # Métadonnées instance (version, capacités)
│   │       └── mcp/               # Exposé MCP : registry, tools, resources, prompts
│   │
│   └── mcp-trailbase-cli/
│       └── src/
│           ├── main.rs
│           ├── cli/               # Args, config binaire, mode sélection
│           └── transport/         # stdio, plus tard HTTP streamable
```

### Dépendances entre modules
- `permissions` → `domain`, `error`
- `backend` → `auth::session` (tokens), `error`
- `mcp/` → `permissions` + tous les modules métier
- `modules métier` → `backend`, `domain`, `error`, `permissions`
- `cli` → `core` (via `mcp-trailbase-core`)

### Règle architecturale
Les modules métier ne connaissent pas les modes directement — ils demandent à la policy : "est-ce visible ? exécutable ? quel niveau de détail ?"

---

## Scope v1

### Resources (tous modes, profondeur variable)
| Resource | Description |
|---|---|
| `trailbase://instance` | Version, capacités, statut instance |
| `trailbase://schema` | Catalogue global des tables |
| `trailbase://table/{name}` | Détail colonnes/types par table |
| `trailbase://capabilities` | Vue des opérations autorisées par mode |

### Tools
| Tool | Modes | Description |
|---|---|---|
| `login` | tous | Authentification (email/password, OAuth) |
| `refresh_session` | tous | Renouvellement du token |
| `logout` | tous | Fin de session |
| `get_record` | tous | Lecture par ID |
| `list_records` | tous | Query avec filtres |
| `create_record` | builder+ | Création (guard) |
| `update_record` | builder+ | Mise à jour (guard) |
| `propose_migration` | builder | Génération de plan SQL |
| `call_endpoint` | builder+ | Exécution d'endpoint custom |

### Prompts
| Prompt | Description |
|---|---|
| `explore-instance` | Guide la découverte initiale de l'instance |
| `propose-change` | Structure une proposition avant migration/endpoint |

### Hors scope v1 (v1.1 / v2)
- `delete_record` → v1.1
- `subscribe` (realtime) → opt-in expérimental
- `apply_migration` / `revert` → admin v1.1+
- Gestion utilisateurs → admin v2
- HTTP streamable transport → v2
- Persistance des tokens → v1.1+

---

## Issues Fondatrices

### Issue #1 — `feat: scaffold workspace cargo — core + cli`
**Objectif :** Initialiser le workspace Cargo avec deux crates (`mcp-trailbase-core` et `mcp-trailbase-cli`) et les dépendances minimales.
**Critères :** `cargo build --workspace` sans warnings, `cargo clippy -- -D warnings`, args `--mode` et `--transport` parsés par clap.

### Issue #2 — `feat: domain types — Mode, RiskLevel, Capabilities`
**Objectif :** Types fondamentaux partagés (`AccessMode`, `RiskLevel`, `Intention`, `Capabilities`, `TableInfo`, `RecordId`). Vocabulaire commun entre permissions, backend et mcp.
**Critères :** Aucune dépendance transport, filtrage par mode testé, couverture >80%.

### Issue #3 — `feat: permissions module — AccessPolicy trait + impl par mode`
**Objectif :** Couche centralisée de décision d'autorisation sous forme de traits. Cœur de la règle "visibilité filtrée + deny-by-default".
**Critères :** Deny-by-default vérifié, `visible_tools` filtré par mode, guards testés, aucun `match mode` hors permissions.

### Issue #4 — `feat: backend client — adaptateur HTTP TrailBase`
**Objectif :** Couche unique de communication HTTP avec une instance TrailBase. Centralisation des requêtes, tokens, erreurs.
**Critères :** `BackendError` exhaustif (Network/Auth/Forbidden/NotFound/Validation), token attaché automatiquement, `logout()` local, validation URL en construction, aucun module hors backend n'importe `reqwest`.

---

## Modes de Défaillance (Reverse Brainstorming)

### Read-only (7)
1. Exfiltration latérale par résumé
2. Apprentissage de surface trop riche → inférence de chemins
3. Indirect prompt injection via contenu lu
4. Sur-collecte par curiosité
5. Fuite inter-agent (contexte contaminé)
6. Subscriptions comme surveillance passive
7. Confusion entre vue filtrée et vérité globale

### Builder (12+)
1. Cascade de migrations validées en aveugle
2. Endpoint custom à effet de bord caché
3. Spam de propositions
4. Migration légale mais sémantiquement destructrice
5. Endpoint au contrat trompeur
6. Prompt injection de spec
7. Normalisation du dangereux
8. Préparation d'escalade de permissions
9. Automation bias de l'admin
10. Fatigue de revue
11. Diagnostic incomplet / optimisation locale
12. Fausses garanties (safe en builder ≠ safe en prod)

### Admin (20+)
1. Suppression ou corruption irréversible de données
2. Verrouillage complet de l'identité ou des ACL
3. Migration destructive ou incompatible en production
4. Exposition de secrets ou ouverture d'accès sensibles
5. Désactivation de garde-fous suivie d'effet domino
6. Réinitialisation d'utilisateurs à grande échelle
7. Bris de fédération / OAuth
8. Publicisation accidentelle d'une table sensible
9. Collision de routes d'endpoints
10. Rotation de clé mal gérée
11. Dégradation systémique par modification mineure
12. Perte de supervision humaine

---

## Décisions Fondatrices

- **Transport :** stdio first, HTTP streamable en v2
- **Tokens auth :** mémoire par défaut, persistance optionnelle en v1.1+
- **Rust toolchain :** stable par défaut
- **Dépendances :** `rmcp` pour le protocole MCP, `reqwest` pour HTTP, `clap` pour CLI, `serde`/`serde_json` pour sérialisation, `tokio` pour async, `thiserror` pour erreurs, `wiremock` pour tests
- **Distribution :** binaire unique + Docker (aligné sur la distribution TrailBase)

---

## Creative Facilitation Narrative

Session de brainstorming structurée en 3 phases complémentaires : Question Storming (~70 questions) pour cartographier l'espace de conception, Morphological Analysis (8 surfaces × 3 modes × 5 dimensions) pour construire la matrice systématique, et Reverse Brainstorming (~40 modes de défaillance) pour durcir le modèle de sécurité. La session a produit une spécification exploitable de la v1 avec architecture modules Rust, scope priorisé, 4 issues fondatrices rédigées avec critères d'acceptation, et un modèle de sécurité fondé sur l'introspection progressive et le deny-by-default.
