---
baseline_commit: ee5e71736fc8394ffeafc1c91c1f9a3d4f892fbd
---

# Story 1.1: Scaffold workspace Cargo, types domaine et hiérarchie d'erreurs

Status: review

## Story

As a **développeur Rust**,
I want **un workspace Cargo initialisé avec les types de domaine fondamentaux et une hiérarchie d'erreurs en 3 niveaux**,
so that **les stories suivantes puissent importer des types stables, sans dépendances circulaires ni réinvention**.

## Acceptance Criteria

1. **Workspace compile** — `cargo build --workspace` réussit sans erreur
2. **Clippy strict** — `cargo clippy --workspace -- -D warnings` passe
3. **Tests** — `cargo test --workspace` passe avec ≥ 1 test par crate
4. **Structure** — Le workspace contient exactement 2 crates : `mcp-trailbase-core` (lib) + `mcp-trailbase-cli` (bin)
5. **Module scaffold** — `mcp-trailbase-core/src/` contient les modules amorcés : `domain`, `error`, `permissions`, `backend`, `auth`, `schema`, `records`, `migrations`, `endpoints`, `instance`, `mcp` (chacun avec un `mod.rs` ou `// TODO` minimal, structure importable par les stories suivantes)
6. **AccessMode::from_str** — `"read-only"`, `"builder"`, `"admin"` retournent le bon variant ; une valeur invalide retourne une erreur claire
7. **Types agnostiques** — `AccessMode`, `RiskLevel`, `Intention`, `Capabilities`, `TableInfo`, `RecordId`, `RecordData` n'importent PAS `reqwest` ni `rmcp`
8. **3 types d'erreur** — `BackendError`, `PolicyError`, `McpError` implémentent `Display` + `std::error::Error` (via `thiserror`) + conversions `From` entre types
9. **Réexports** — `lib.rs` expose les symboles publics essentiels pour que les crates downstream (cli) puissent tout importer depuis `mcp_trailbase_core`

## Tasks / Subtasks

- [x] **Task 1: Workspace Cargo** (AC: #1, #4)
  - [x] Créer `Cargo.toml` racine avec `[workspace]` et les deux membres
  - [x] Créer `crates/mcp-trailbase-core/Cargo.toml` avec dépendances minimales (serde, thiserror, tokio)
  - [x] Créer `crates/mcp-trailbase-cli/Cargo.toml` avec dépendance path sur `mcp-trailbase-core` + clap
  - [x] Ajouter `.gitignore` Rust standard
- [x] **Task 2: Module scaffold** (AC: #5)
  - [x] Créer `crates/mcp-trailbase-core/src/lib.rs` avec déclarations `pub mod` pour tous les modules
  - [x] Créer chaque module avec un fichier minimal contenant `// TODO` commenté
  - [x] Vérifier que `cargo build --workspace` compile
- [x] **Task 3: Domain types** (AC: #6, #7)
  - [x] Implémenter `AccessMode` (enum ReadOnly | Builder | Admin) avec `FromStr` + `Display` + `Serialize`
  - [x] Implémenter `RiskLevel` (enum Safe | Risky | Critical) avec `Display` + `Serialize`
  - [x] Implémenter `Intention` (string newtype structurée) avec constructeur, `Display` + `Serialize`
  - [x] Implémenter `Capabilities` (struct avec champs de listes d'opérations par catégorie)
  - [x] Implémenter `TableInfo` (struct : name, columns summary)
  - [x] Implémenter `RecordId` (String newtype)
  - [x] Implémenter `RecordData` (serde_json::Value newtype)
  - [x] Tester `AccessMode::from_str` succès + erreur
- [x] **Task 4: Error hierarchy** (AC: #8)
  - [x] Implémenter `BackendError` avec variantes : Auth, Forbidden, NotFound, Validation, Network, Internal, Unexpected
  - [x] Implémenter `PolicyError` avec variantes : AccessDenied, BudgetExceeded, ConfirmationRejected, ConfirmationTimeout, MaxPendingConfirmations, Internal
  - [x] Implémenter `McpError` avec variantes : Auth, Forbidden, NotFound, Validation, Network, BudgetExceeded, ConfirmationRejected, Internal, RateLimited
  - [x] Ajouter conversions : `From<BackendError>` pour `PolicyError` + `McpError`
  - [x] Ajouter conversions : `From<PolicyError>` pour `McpError`
  - [x] Tester Display + Error trait + From conversions
- [x] **Task 5: Réexports** (AC: #9)
  - [x] Configurer `lib.rs` pour réexporter les types publics de `domain` et `error`
  - [x] Vérifier que `mcp-trailbase-cli` peut importer les types depuis `mcp_trailbase_core`

## Dev Notes

### Contexte architectural

- **Architecture 3 couches strictes** : `mcp/` (exposition) → `services/` (orchestration) → `ports/` (interfaces), avec `backend/` pour l'implémentation HTTP concrète. Story 1.1 ne fait que poser les fondations — les couches réelles arrivent dans les stories suivantes.
- **`TrailBaseClient` est stateless** — il ne stocke AUCUN token. Le token est porté par `SessionContext` et injecté à chaque requête. Cette règle est un invariant architectural. Story 1.1 ne fait que préparer les types.
- **AppContext + SessionContext** — deux structures distinctes (global vs session). Story 1.5 les implémente. Story 1.1 ne fait que poser les types nécessaires.
- **Policy deny-by-default** — toute opération non listée dans la matrice d'autorisation est refusée. Aucun `match` sur `AccessMode` hors du module `permissions/`.
- **L'error `ServiceError`** n'est PAS créée dans cette story (le scope épic dit 3 niveaux). Elle sera introduite plus tard si la séparation services/ le justifie.

### Versions de dépendances (vérifiées le 2026-06-21)

| Crate | Version | Feature flags | Notes |
|-------|---------|---------------|-------|
| `serde` | 1.0.228 | `derive` | |
| `serde_json` | 1.0 | — | |
| `thiserror` | 2.0.18 | — | Major bump 1→2 depuis SPEC-v1 |
| `tokio` | 1.52.3 | `full` | |
| `tracing` | 0.1.44 | — | |
| `clap` (cli only) | 4.6.1 | `derive` | |
| `reqwest` (core only) | 0.13.4 | `rustls` | Pas de dépendance OpenSSL |
| `rmcp` (core only) | 1.7.0 | `schemars`, `macros`, `server` | SDK MCP officiel |
| `schemars` (core only) | 1.2.1 | — | Auto-inclus par rmcp |

Note: `reqwest` et `rmcp` sont listés dans Cargo.toml core dès maintenant (ce sont des dépendances cibles de la stack), mais les domain types NE doivent PAS les importer (AC #7). Si une dépendance n'est pas utilisée avant la story 1.3, elle peut être gardée dans Cargo.toml avec `[features]` optionnelles ou ajoutée quand nécessaire.

### Structure de répertoires attendue (créée par cette story)

```
mcp-trailbase/
├── .gitignore
├── Cargo.toml                         # [workspace] membres = ["crates/*"]
├── crates/
│   ├── mcp-trailbase-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                 # pub mod declarations + réexports
│   │       ├── domain.rs              # AccessMode, RiskLevel, Intention,
│   │       │                          # Capabilities, TableInfo, RecordId, RecordData
│   │       └── error.rs               # BackendError, PolicyError, McpError
│   └── mcp-trailbase-cli/
│       ├── Cargo.toml
│       └── src/
│           └── main.rs                # fn main() minimal { println!("Hello, TrailBase!"); }
```

Les modules supplémentaires (`permissions/`, `backend/`, `auth/`, `schema/`, `records/`, `migrations/`, `endpoints/`, `instance/`, `mcp/`) sont amorcés avec `// TODO` vide dans `lib.rs` via `pub mod name;` — le compilateur Rust exige que chaque module déclaré existe, donc chaque module doit avoir UN fichier minimal ou dossier `mod.rs`. Pour les modules non encore implémentés, créer un fichier vide ou avec `// TODO` :

```rust
// lib.rs
pub mod domain;
pub mod error;
pub mod permissions;  // TODO: implémenté dans Story 2.1 / 3.1
pub mod backend;      // TODO: implémenté dans Story 1.3
pub mod auth;         // TODO: implémenté dans Story 1.6
pub mod schema;       // TODO: implémenté dans Story 2.2
pub mod records;      // TODO: implémenté dans Story 2.6
pub mod migrations;   // TODO: implémenté dans Story 3.6
pub mod endpoints;    // TODO: implémenté dans Story 3.5
pub mod instance;     // TODO: implémenté dans Story 2.3
pub mod mcp;          // TODO: implémenté dans Story 1.7
```

### Détails d'implémentation des types domaine

#### `AccessMode`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccessMode {
    ReadOnly,
    Builder,
    Admin,
}

impl FromStr for AccessMode { /* "read-only" → ReadOnly, "builder" → Builder, "admin" → Admin */ }
impl Display for AccessMode { /* affiche "read-only", "builder", "admin" */ }
```

#### `RiskLevel`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Safe,
    Risky,
    Critical,
}
impl Display for RiskLevel { /* affiche "safe", "risky", "critical" */ }
```

#### `Intention`

```rust
/// Description textuelle de l'intention de l'agent (pour audit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intention(String);
impl Intention { pub fn new(s: &str) -> Result<Self, ValidationError>; }
impl Display for Intention;
impl AsRef<str> for Intention;
```

#### `Capabilities`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    pub read: Vec<String>,        // ex: ["get_record", "list_records"]
    pub write: Vec<String>,       // ex: ["create_record", "update_record"]
    pub migrate: Vec<String>,     // ex: ["propose_migration"]
    pub endpoints: Vec<String>,   // ex: ["call_endpoint"]
    pub auth: Vec<String>,        // ex: ["login", "refresh_session", "logout"]
    pub prompts: Vec<String>,     // ex: ["explore-instance", "propose-change"]
}
```

#### `TableInfo`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
    pub table_type: String,        // ex: "table", "view"
    pub record_api: bool,          // true si l'API records TrailBase est dispo
    pub columns_count: usize,      // nombre de colonnes (summary)
}
```

#### `RecordId`

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecordId(pub String);
impl Display for RecordId;
impl AsRef<str> for RecordId;
```

#### `RecordData`

```rust
/// Wrapper pour les données d'enregistrement sérialisées.
/// Newtype pattern pour éviter la confusion entre Value générique et Record structuré.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordData(pub serde_json::Value);
impl From<serde_json::Value> for RecordData;
impl AsRef<serde_json::Value> for RecordData;
```

### Détails d'implémentation de la hiérarchie d'erreurs

Tous les types d'erreur utilisent `#[derive(thiserror::Error)]`.

```rust
// error.rs

use thiserror::Error;

/// Erreur de la couche backend (communication HTTP avec TrailBase).
#[derive(Error, Debug)]
pub enum BackendError {
    #[error("Authentication failed: {0}")]
    Auth(String),
    #[error("Forbidden: {0}")]
    Forbidden(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("Internal error: {0}")]
    Internal(String),
    #[error("Unexpected error: {0}")]
    Unexpected(String),
}

/// Erreur de la couche permissions (policy / guard).
#[derive(Error, Debug)]
pub enum PolicyError {
    #[error("Access denied: {0}")]
    AccessDenied(String),
    #[error("Budget exceeded: {0}")]
    BudgetExceeded(String),
    #[error("Confirmation rejected: {0}")]
    ConfirmationRejected(String),
    #[error("Confirmation timeout: {0}")]
    ConfirmationTimeout(String),
    #[error("Maximum pending confirmations reached: {0}")]
    MaxPendingConfirmations(String),
    #[error("Internal policy error: {0}")]
    Internal(String),
}

/// Erreur de la couche MCP (exposition au protocole).
/// Les variants correspondent aux 9 types d'erreur standardisés MCP.
#[derive(Error, Debug)]
pub enum McpError {
    #[error("Auth error: {0}")]
    Auth(String),
    #[error("Forbidden: {0}")]
    Forbidden(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("Budget exceeded: {0}")]
    BudgetExceeded(String),
    #[error("Confirmation rejected: {0}")]
    ConfirmationRejected(String),
    #[error("Internal error: {0}")]
    Internal(String),
    #[error("Rate limited: {0}")]
    RateLimited(String),
}
```

**Conversions (`From` traits) :**

```rust
// BackendError → PolicyError : seuls Auth/Forbidden/Network/Internal ont un sens en policy
impl From<BackendError> for PolicyError { ... }

// BackendError → McpError : mapping direct 1:1 (Auth→Auth, Forbidden→Forbidden, etc.)
impl From<BackendError> for McpError { ... }

// PolicyError → McpError : mapping direct (AccessDenied→Forbidden, BudgetExceeded→BudgetExceeded, etc.)
impl From<PolicyError> for McpError { ... }
```

La conversion `BackendError -> PolicyError` n'est pas obligatoire pour toutes les variantes. Les variantes `NotFound` et `Validation` de `BackendError` peuvent être mappées vers `PolicyError::Internal` car une erreur backend inattendue pendant un policy check est une erreur interne. Cependant, le plus simple pour v1 est de n'implémenter que les conversions utiles.

### Contraintes de compilation importantes

1. **`lib.rs` NE DOIT PAS avoir de `pub use` pour des symboles qui n'existent pas encore** — chaque `pub use` doit référencer un type défini dans cette story. Les réexports sont limités à `domain` et `error`.
2. **Chaque `pub mod` dans `lib.rs` nécessite un fichier correspondant** — pour les modules non-core (permissions, backend, etc.), créer un fichier vide avec `// TODO` commenté. Rust ne compile pas un `pub mod` sans fichier source.
3. **Ne PAS dériver `schemars::JsonSchema`** sur les types de domaine dans cette story — schemars n'est pas encore listé comme dépendance pour cette story (il sera nécessaire quand rmcp sera importé).
4. **Le workspace `members` dans Cargo.toml racine** doit être `["crates/*"]` ou la liste explicite des deux crates.
5. **Le `main.rs` du cli** doit être minimal — juste un `fn main() { println!("mcp-trailbase CLI"); }`. La vraie configuration arrive en Story 1.2.

### Anti-patrons à éviter

| Anti-pattern | Problème | Solution |
|---|---|---|
| Mettre des types rmcp/reqwest dans domain | Crée des dépendances circulaires, viole AC #7 | domain types n'importent que serde + std |
| `pub mod` sans fichier | Erreur de compilation Rust | Créer fichier vide avec `// TODO` |
| Oublier `derive(Error)` sur un type d'erreur | Pas de impl `std::error::Error` | thiserror::Error derive obligatoire |
| Lib.rs sans réexports structurés | Le CLI doit importer des chemins profonds | Pub use des types essentiels en haut niveau |
| Créer ServiceError dans cette story | Scope creep — 3 types suffisent en story 1.1 | ServiceError sera ajouté si justifié en story 1.4+ |
| Workspace members = chemin incorrect | cargo build échoue à trouver les crates | `members = ["crates/*"]` fonctionne pour 2 crates |
| Cli importe reqwest ou rmcp directement | Violation des règles de frontière architecture | CLI ne dépend que de core + clap + tracing-subscriber |

## Architecture Compliance

- **Frontière 3 couches** : cette story pose les fondations types. Aucune violation possible car aucune implémentation de couche n'existe encore.
- **Stateless client** : `TrailBaseClient` n'est pas encore implémenté (Story 1.3). Les domain types ne stockent pas de tokens.
- **Deny-by-default** : pas encore implémenté. Les types AccessMode sont prêts pour la policy en Story 2.1/3.1.
- **`_mode` dans les réponses** : pas applicable à cette story. Les types de réponse structurée arrivent dans les stories d'exposition MCP.
- **Modules par métier** : respecté — `domain.rs` regroupe les types purs par domaine, `error.rs` regroupe tous les types d'erreur.

## Library & Framework Requirements

### Dépendances core (Cargo.toml)

```toml
[package]
name = "mcp-trailbase-core"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0.228", features = ["derive"] }
serde_json = "1.0"
thiserror = "2.0.18"
tokio = { version = "1.52.3", features = ["full"] }
tracing = "0.1.44"
reqwest = { version = "0.13.4", features = ["rustls"], default-features = false }
rmcp = { version = "1.7.0", features = ["schemars", "macros", "server"] }
schemars = "1.2.1"
```

Note: `reqwest`, `rmcp` et `schemars` sont dans `[dependencies]` dès maintenant car ce sont des dépendances cibles de la stack et les stories suivantes (1.3, 1.7) les utiliseront. Les domain types n'importent PAS ces crates directement.

### Dépendances cli (Cargo.toml)

```toml
[package]
name = "mcp-trailbase-cli"
version = "0.1.0"
edition = "2021"

[dependencies]
mcp-trailbase-core = { path = "../mcp-trailbase-core" }
clap = { version = "4.6.1", features = ["derive"] }
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
tokio = { version = "1.52.3", features = ["full"] }
```

## File Structure Requirements

Les fichiers suivants DOIVENT être créés par cette story :

| Fichier | Contenu | Taille estimée |
|---------|---------|----------------|
| `Cargo.toml` | Workspace root | ~10 loc |
| `.gitignore` | Rust standard (`/target`, `*.rs.bk`, etc.) | ~15 loc |
| `crates/mcp-trailbase-core/Cargo.toml` | Core manifest | ~25 loc |
| `crates/mcp-trailbase-core/src/lib.rs` | Module declarations + réexports | ~35 loc |
| `crates/mcp-trailbase-core/src/domain.rs` | Domain types (AccessMode, RiskLevel, etc.) | ~150 loc |
| `crates/mcp-trailbase-core/src/error.rs` | Error hierarchy (3 types + From impls) | ~120 loc |
| `crates/mcp-trailbase-core/src/permissions.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/backend.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/auth.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/schema.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/records.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/migrations.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/endpoints.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/instance.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-core/src/mcp.rs` | `// TODO` stub | ~3 loc |
| `crates/mcp-trailbase-cli/Cargo.toml` | CLI manifest | ~15 loc |
| `crates/mcp-trailbase-cli/src/main.rs` | Minimal entrypoint | ~5 loc |

## Testing Requirements

### Tests obligatoires

1. **`domain.rs` tests (module `#[cfg(test)]`):**
   - `test_access_mode_from_str_valid` — "read-only" → ReadOnly, "builder" → Builder, "admin" → Admin
   - `test_access_mode_from_str_invalid` — "invalid" → Err avec message clair
   - `test_access_mode_display` — ReadOnly → "read-only", etc.
   - `test_access_mode_serde_roundtrip` — sérialization/désérialization JSON
   - `test_record_id_display_as_ref` — RecordId("abc-123") → Display et AsRef
   - `test_risk_level_serde` — Safe → "safe" en JSON

2. **`error.rs` tests (module `#[cfg(test)]`):**
   - `test_backend_error_display` — chaque variante affiche le bon message
   - `test_policy_error_display` — chaque variante affiche le bon message
   - `test_mcp_error_display` — chaque variante affiche le bon message
   - `test_error_is_std_error` — chaque type implémente `std::error::Error` (vérifié par compilation)
   - `test_from_backend_to_policy` — conversion Auth/Forbidden/Network/Internal
   - `test_from_backend_to_mcp` — conversion 1:1 Auth→Auth, Forbidden→Forbidden, etc.
   - `test_from_policy_to_mcp` — conversion AccessDenied→Forbidden, BudgetExceeded→BudgetExceeded, etc.
   - `test_backend_error_source` — vérifier que `source()` retourne None (pas de wrapping dans cette story)

3. **`lib.rs` / architecture tests:**
   - `test_crate_compiles` — `cargo build --workspace` testé manuellement (ou via CI)
   - Vérifier qu'aucun type domaine n'importe `reqwest` ou `rmcp` (vérification structurelle)

4. **`main.rs` test (cli):**
   - Test d'intégration simple : `mcp-trailbase-cli` binary existe et affiche un message

### Commande de vérification finale

```bash
cargo build --workspace 2>&1 && \
cargo clippy --workspace -- -D warnings 2>&1 && \
cargo test --workspace 2>&1 && \
echo "✅ ALL CHECKS PASSED"
```

## Previous Story Intelligence

N/A — C'est la première story du projet. Aucun apprentissage antérieur.

## Git Intelligence Summary

N/A — Aucun historique git. Le repository n'a pas encore été initialisé. L'initialisation git (`git init`) peut être faite dans cette story ou après la création du workspace.

## Latest Technical Information

Versions de crates vérifiées via `cargo search` le 2026-06-21. Pas de breaking changes connus impactant cette story :

- **thiserror 2.0.18** — Breaking change majeur depuis 1.x : nécessite Rust 1.75+. Le `#[derive(Error)]` fonctionne comme en 1.x. Pas de changement d'API pour les cas d'usage de cette story.
- **serde 1.0.228** — Stable, pas de breaking changes récents.
- **tokio 1.52.3** — Stable, feature `full` inclut tout le nécessaire (rt, macros, sync, net, io, time).
- **clap 4.6.1** — Feature `derive` stable. Pas de changements d'API majeurs depuis 4.x.
- **rmcp 1.7.0** — SDK officiel `model-context-protocol/rust-sdk`. API stable pour `#[tool]` et `ServerHandler`. Pas nécessaire pour cette story.

## Project Context Reference

Les documents suivants ont été analysés pour créer cette story :

| Source | Sections clés |
|--------|--------------|
| `epics.md` | Epic 1 complet, Story 1.1 spécifications et AC |
| `architecture.md` | Stack technique, structure workspace, patterns d'implémentation, hiérarchie d'erreurs, règles de frontière |
| `SPEC-v1.md` | Workspace layout, module graph, patterns MCP |
| `sprint-status.yaml` | État du sprint, ordre des stories |
| `docs/README.md` | Vue d'ensemble du projet |

## Dev Agent Record

### Agent Model Used

Claude (via pi coding agent) — bmad-dev-story workflow

### Debug Log References

- `cargo build --workspace` : succès immédiat après création des fichiers sources
- `cargo test --workspace` : 61 tests passent (domain: 21, error: 24, cli: 2, error types: 14)
- `cargo clippy --workspace -- -D warnings` : aucun warning
- Domain types vérifiés sans import reqwest/rmcp

### Completion Notes

- Workspace Cargo créé avec 2 crates (core lib + cli bin) conformément à SPEC-v1.md
- 11 modules amorcés : domain, error (implémentés) + 9 stubs TODO
- 7 types de domaine purs (AccessMode, RiskLevel, Intention, Capabilities, TableInfo, RecordId, RecordData)
- 3 types d'erreur (BackendError, PolicyError, McpError) avec From conversions complètes
- Réexports publics dans lib.rs testés depuis le CLI crate
- Aucune dépendance à reqwest ou rmcp dans les types domaine/erreur
- `serde_json` ajouté aux dépendances CLI pour les tests

### File List

Nouveaux fichiers :

- `Cargo.toml` — Workspace root avec membres `crates/*`
- `.gitignore` — Rust standard
- `crates/mcp-trailbase-core/Cargo.toml` — Dépendances core (serde, reqwest, rmcp, tokio, etc.)
- `crates/mcp-trailbase-core/src/lib.rs` — Module declarations + réexports publics
- `crates/mcp-trailbase-core/src/domain.rs` — 7 types de domaine + 21 tests
- `crates/mcp-trailbase-core/src/error.rs` — 3 hiérarchies d'erreur + From conversions + 24 tests
- `crates/mcp-trailbase-core/src/permissions.rs` — TODO stub
- `crates/mcp-trailbase-core/src/backend.rs` — TODO stub
- `crates/mcp-trailbase-core/src/auth.rs` — TODO stub
- `crates/mcp-trailbase-core/src/schema.rs` — TODO stub
- `crates/mcp-trailbase-core/src/records.rs` — TODO stub
- `crates/mcp-trailbase-core/src/migrations.rs` — TODO stub
- `crates/mcp-trailbase-core/src/endpoints.rs` — TODO stub
- `crates/mcp-trailbase-core/src/instance.rs` — TODO stub
- `crates/mcp-trailbase-core/src/mcp.rs` — TODO stub
- `crates/mcp-trailbase-cli/Cargo.toml` — Dépendances CLI (core + clap + tokio + serde_json)
- `crates/mcp-trailbase-cli/src/main.rs` — Entrypoint minimal + test d'import core

### Change Log

- 2026-06-22 : Implémentation initiale du scaffold Cargo, types de domaine et hiérarchie d'erreurs.

### Review Findings

✅ **Code review clean** — toutes les couches passées (Blind Hunter, Edge Case Hunter, Acceptance Auditor).

13 findings corrigés par le commit `74d17ae` :
- `#[serde(try_from = "String")]` sur Intention et RecordId (validation désérialisation)
- `RecordId::new()` avec champ privé + validation non-vide
- `chars().count()` au lieu de `len()` (respect Unicode)
- `BackendError::Network` simplifié en `String` (plus de boxed error perdu)
- `#[serde(alias = "ro"/"b"/"a")]` sur AccessMode (alignement CLI/Serde)
- `#[non_exhaustive]` sur toutes les enums
- `#[derive(Clone)]` sur les 3 types d'erreur
- `#[serde(deny_unknown_fields)]` sur Capabilities
- `FromStr` pour RiskLevel avec alias courts
- `ConfirmationTimeout` mapping direct PolicyError → McpError
- `BackendError::Unexpected` retiré (fusionné dans Internal)
- TODOs en anglais
- Contextes préservés dans toutes les conversions `From`

0 findings restants après triage.

## Story Completion Status

- **Status:** done
- **Completion note:** Implémentation complète — workspace Cargo avec 2 crates, 7 types de domaine, 3 hiérarchies d'erreur, 61 tests passent. Revue code effectuée, 13 corrections appliquées.
- **Dependencies:** Aucune (première story du projet)
