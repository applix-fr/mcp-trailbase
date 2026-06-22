---
stepsCompleted: [1, 2, 3, 4, 5, 6, 7, 8]
inputDocuments:
  - "planning-artifacts/prds/prd-mcp-trailbase-2026-06-21/prd.md"
  - "planning-artifacts/briefs/brief-mcp-trailbase-2026-06-21/brief.md"
  - "docs/SPEC-v1.md"
  - "planning-artifacts/ux-designs/ux-mcp-trailbase-2026-06-21/DESIGN.md"
  - "planning-artifacts/ux-designs/ux-mcp-trailbase-2026-06-21/EXPERIENCE.md"
  - "Reference: Building MCP Servers in Rust with rmcp — A Complete Guide (rup12.net)"
workflowType: 'architecture'
lastStep: 8
status: 'complete'
completedAt: '2026-06-21'
project_name: 'mcp-trailbase'
user_name: 'Herold'
date: '2026-06-21'
---

# Architecture Decision Document

_Ce document se construit collaborativement à travers une découverte étape par étape. Les sections sont ajoutées au fur et à mesure que nous travaillons ensemble sur chaque décision architecturale._

## Project Context Analysis

### Requirements Overview

**Functional Requirements:**
- 4 Resources MCP avec introspection progressive selon le mode
  - `trailbase://instance` — métadonnées instance (version, status, capabilities)
  - `trailbase://schema` — catalogue global des tables
  - `trailbase://table/{name}` — détail colonnes/types/contraintes par table
  - `trailbase://capabilities` — opérations autorisées par le mode courant
- **Décision read-only :** Les données utilisateur sont lisibles en read-only (Option A). `get_record`/`list_records` sont disponibles dans tous les modes. Read-only applique la rédaction configurable de colonnes et les RLS TrailBase. Pas d'export en masse — pagination obligatoire.
- 9 Tools organisés en 4 catégories :
  - Auth : `login`, `refresh_session`, `logout`
  - Lecture : `get_record`, `list_records` (tous modes, avec rédaction read-only)
  - Écriture : `create_record`, `update_record` (builder+)
  - Évolution : `propose_migration` (builder), `call_endpoint` (builder+)
- 2 Prompts : `explore-instance`, `propose-change`
- Modèle de sécurité deny-by-default en 4 couches :
  - **Policy** — `AccessPolicy` trait, décide visibilité/exécutabilité par mode
  - **Guard** — Confirmation, dry-run, budget, séparation proposer/appliquer
  - **Audit** — Journalisation de toute décision + action
  - **External Policy Hook** — Validation externe optionnelle (v1 design, v1.1+)

**Non-Functional Requirements:**
- Lecture < 200ms, mutation < 1s sur instance locale
- 10 requêtes simultanées sans dégradation (tokio async)
- Erreurs typées au format MCP : `Network`, `Auth`, `Forbidden`, `NotFound`, `Validation`, `BudgetExceeded`, `ConfirmationRejected`, `Internal`, `RateLimited`
- 3 retries avec backoff exponentiel, reconnexion transparente
- Binaire unique statically linked + Docker multi-arch (linux/amd64, linux/arm64)
- Zero dépendance runtime (pas de Python, Node, JRE)

**Scale & Complexity:**
- Primary domain: Backend MCP server (Rust)
- Complexity level: High
- Composants architecturaux : 12 modules dans le crate core + 1 binary crate

### Technical Constraints & Dependencies

- **Stack imposée :** Rust (stable), `rmcp` v0.11+ (MCP protocol), `reqwest` (HTTP), `clap` (CLI), `serde`/`serde_json`, `tokio` (async), `thiserror`, `tracing`, `schemars` (JSON Schema)
- **Workspace :** 2 crates — `mcp-trailbase-core` (lib) + `mcp-trailbase-cli` (bin)
- **Transport :** stdio first (Claude Desktop, Cursor, Opencode), HTTP streamable en v2
- **Auth :** Email/password v1, tokens JWT en mémoire gérés par `SessionContext` (pas par `TrailBaseClient`)
- **Distribution :** Binaire musl statically linked, image Docker `ghcr.io/herold/mcp-trailbase`
- **Configuration :** CLI args > env vars > config TOML > defaults. Credentials jamais dans le TOML.
- **RMCP patterns :** `#[tool_router]` + `#[tool_handler]` + `ServerHandler::get_info()` + `Parameters<T>` pour inputs typés avec `#[schemars(description)]`
- **Pas de SQL arbitraire** : le serveur expose des tools typés, pas de terminal SQL
- **Pas d'admin UI** : le MCP ne remplace pas le dashboard TrailBase

### Cross-Cutting Concerns Identified

### Starter Template Evaluation

#### Primary Technology Domain

CLI/Backend — serveur MCP Rust. Pas de starter template existant pour ce type de projet hybride (MCP + BaaS). La structure est un workspace Cargo custom, défini dans SPEC-v1.md.

#### Verified Current Dependency Versions

| Crate | SPEC-v1 (estimation) | Version actuelle (2026-06) | Notes |
|-------|---------------------|---------------------------|-------|
| `rmcp` | ~0.11 | **1.7.0** | Migration vers `modelcontextprotocol/rust-sdk` officiel. API possiblement modifiée |
| `reqwest` | latest | **0.13.4** | Stable |
| `clap` | latest | **4.6.1** | Stable |
| `tokio` | latest | **1.52.3** | Stable |
| `serde` | 1.0.228 | **1.0.228** | Inchangé |
| `thiserror` | latest | **2.0.18** | Major bump 1→2. Vérifier compatibilité derive |
| `tracing` | latest | **0.1.44** | Stable |
| `schemars` | latest | **1.2.1** | Stable (feature `schemars` dans rmcp auto-incluse) |

#### Selected Approach: Custom Cargo Workspace Scaffold

**Rationale :** Aucun starter template Rust n'existe pour les serveurs MCP BaaS. La SPEC-v1 définit clairement la structure (2 crates, 12 modules). L'approche la plus adaptée est un scaffold minimal via `cargo new --lib` et `cargo new` pour le binaire.

**Initialization Commands:**

```bash
cargo new mcp-trailbase --name mcp-trailbase
cd mcp-trailbase
mkdir -p crates/mcp-trailbase-core/src
mkdir -p crates/mcp-trailbase-cli/src
```

**Architectural Decisions Provided by Scaffold:**

**Language & Runtime:**
- Rust stable (edition 2024 ou 2021 selon version toolchain)
- Tokio async runtime (tokio 1.52.3)

**Build Tooling:**
- Cargo workspace (pas de build tool externe nécessaire)
- `cargo build --release` pour binaire musl statically linked

**Dependencies (mcp-trailbase-core):**
- `rmcp = "1.7.0"` avec features `schemars`, `macros`, `server` (transport stdio via `transport-async-rw`)
- `reqwest = "0.13.4"` avec `rustls` (pas de dépendance OpenSSL)
- `serde = "1.0.228"` + `serde_json`
- `tokio = "1.52.3"` with `full` features
- `thiserror = "2.0.18"`
- `tracing = "0.1.44"`

**Dependencies (mcp-trailbase-cli):**
- `mcp-trailbase-core` (path dep)
- `clap = "4.6.1"`
- `tracing-subscriber` avec `env-filter`

**Code Organization:**
- Workspace 2 crates (core lib + cli bin)
- Core modules: domain/, permissions/, backend/, auth/, schema/, records/, migrations/, endpoints/, instance/, mcp/
- Architecture hexagonale : domaine pur au centre, dépendances entrantes

**RMCP Patterns (basé sur le guide + docs rmcp 1.x):**
- `ServerHandler` trait avec `get_info()` et `initialize()`
- `#[tool_router]` macro pour router les tools
- `#[tool_handler]` macro pour le handler serveur
- `Parameters<T>` avec `#[schemars(description)]` pour inputs typés
- `CallToolResult::success(vec![Content::json(...)])` pour les réponses

**Note:** L'initialisation du workspace Cargo est la première story d'implémentation.

## Core Architectural Decisions

### Decision Priority Analysis

**Critical Decisions (Block Implementation):**
- Read-only sur les données → **Option A :** read-only lit les données avec rédaction configurable de colonnes. Décision reflétée dans `AccessPolicy`, capabilities, tool registry.
- Architecture → 3 couches strictes : `mcp/` (exposition) → `services/` (orchestration) → `backend/` (traduction HTTP). Les handlers MCP n'ont pas de logique métier directe.
- Séparation session/transport → `TrailBaseClient` est stateless (HTTP pool + timeouts). Le token est porté par `SessionContext`, injecté au moment de la requête.
- AppContext + SessionContext → Deux structures distinctes : l'état partagé global vs l'état lié à une connexion.

**Important Decisions (Shape Architecture):**
- Ports explicites → Traits `SchemaRepository`, `RecordRepository`, `AuthRepository`, `EndpointRepository`, `InstanceRepository`. Impl `TrailBaseRepository` en v1, mock pour tests.
- `mcp/` en sous-modules → `mcp/server.rs`, `mcp/registry.rs`, `mcp/tools/`, `mcp/resources/`, `mcp/prompts/`, `mcp/response.rs`
- Audit v1 réel → `tracing::info!` structuré sur stdout avec `session_id`, `mode`, `action`, `decision`, `reason`, `timestamp`
- Notification de mode → `_mode` dans chaque réponse, lisible par agent et humain

**Deferred Decisions (Post-MVP):**
- External Policy Hook → Design prévu en v1, activation en v1.1+
- Apply migration → v1.1+ (admin seulement)
- HTTP streamable transport → v2
- Tests d'intégration automatisés → v1.1 avec un TrailBase testcontainer
- Fichier credentials dédié → Env vars + CLI args suffisent en v1

### AppContext & SessionContext

Deux niveaux d'état strictement séparés :

**AppContext (global, partagé par toutes les sessions) :**
```rust
pub struct AppContext {
    pub config: Arc<Config>,
    pub backend: Arc<dyn BackendAdapter>,  // TrailBaseClient stateless
    pub policy: Arc<dyn AccessPolicy>,
    pub audit: Arc<dyn AuditSink>,         // tracing stdout dès v1
    pub schema_cache: Arc<RwLock<SchemaCache>>,
}
```

**SessionContext (lié à une connexion stdio) :**
```rust
pub struct SessionContext {
    pub mode: AccessMode,
    pub token: Option<String>,
    pub budgets: BudgetState,              // AtomicU32 counters
    pub pending_confirmations: HashMap<Uuid, PendingAction>,
    pub session_id: Uuid,
}
```

Règle : `SessionContext` ne contient pas `backend`, `policy`, ou `cache` — ces références sont dans `AppContext` passé aux services.

### Architecture en 3 couches

```
mcp/ (exposition)
  ├── Parser les paramètres MCP
  ├── Appeler AppContext.policy.check()
  ├── Déléguer à un service
  └── Mapper la réponse en CallToolResult

services/ (orchestration)
  ├── Logique métier pure
  ├── Interroger les repository traits (backends traits)
  ├── Gérer les guards (budget, confirmation)
  └── Journaliser via AuditSink

ports/ (interfaces de repository)
  ├── SchemaRepository, RecordRepository, AuthRepository
  ├── EndpointRepository, InstanceRepository
  └── Impl : TrailBaseTrailBaseRepository en v1
```

### Data Architecture

**Backend Client (TrailBaseClient) — stateless côté session :**
- `reqwest::Client` partagé via `Arc` (thread-safe, connection pooling)
- Token **non** stocké dans le client — reçu depuis `SessionContext` à chaque requête
- Timeout par défaut : 30s (configurable), retry sur `Network` uniquement (3 tentatives)
- Validation URL : `http://localhost:*` et `http://127.0.0.1:*` acceptés, `https://` requis ailleurs

**Ports (repository traits) :**
```rust
#[async_trait]
pub trait SchemaRepository {
    async fn list_tables(&self, ctx: &SessionContext) -> Result<Vec<TableInfo>, BackendError>;
    async fn get_table(&self, ctx: &SessionContext, name: &str) -> Result<TableDetail, BackendError>;
}

#[async_trait]
pub trait RecordRepository {
    async fn get(&self, ctx: &SessionContext, table: &str, id: &str) -> Result<Value, BackendError>;
    async fn list(&self, ctx: &SessionContext, table: &str, filters: Value) -> Result<Value, BackendError>;
    async fn create(&self, ctx: &SessionContext, table: &str, data: Value) -> Result<Value, BackendError>;
    async fn update(&self, ctx: &SessionContext, table: &str, id: &str, data: Value) -> Result<Value, BackendError>;
}
// AuthRepository, EndpointRepository, InstanceRepository — même pattern
```

**Cache Schema :**
- Cache dans `AppContext` : `Arc<RwLock<HashMap<String, CachedSchema>>>` avec TTL (configurable)
- Invalidation automatique à l'expiration du TTL
- Pas de cache-busting manuel en v1 (le TTL est suffisant pour un usage agent)

**Modèles de données :**
- `domain/` : types purs sans dépendances (AccessMode, RiskLevel, Capabilities, TableInfo, Record, SessionInfo, AuditEntry)
- `serde` derive pour tous les types de domaine

### Authentication & Security

**Authentication :**
- Email/password uniquement (v1). OAuth/SSO deferré v1.1+
- Credentials : `MCP_TRAILBASE_PASSWORD` env var ou `--password` CLI arg. Pas de fichier credentials dédié en v1.
- Token JWT stocké dans `SessionContext.token`, pas dans `TrailBaseClient`
- Session : durée configurable (défaut 3600s)

**Token Refresh :**
- Stratégie proactive : `refresh_session` appelé automatiquement à 80% du `expires_in`
- Fallback réactif : si un tool call retourne `Auth` avec "token expired", refresh puis retry
- Si le refresh token aussi est expiré → `Auth` → agent demande re-login

**Permissions :**
- Trait `AccessPolicy` avec 3 implémentations (ReadOnlyPolicy, BuilderPolicy, AdminPolicy)
- Deny-by-default : toute combinaison non listée dans la matrice est refusée
- Aucun `match` sur `AccessMode` hors du module `permissions/`
- L'héritage est implicite : AdminPolicy inclut BuilderPolicy inclut ReadOnlyPolicy

**Guards :**
- `RequireConfirmation` : create/update record, propose_migration, call_endpoint (risky+)
- `RequireDryRun` : apply_migration (v1.1+)
- `BudgetGuard` : par session (configurable, valeurs initiales dans §Default Operational Values)
- `RiskClassification` : DROP→critical, ALTER→risky, CREATE→safe, default→risky
- Budgets atomiques (compare-and-swap), décrément après succès TrailBase

**Audit (v1 — réel, minimal) :**
```rust
#[async_trait]
pub trait AuditSink: Send + Sync {
    async fn record(&self, entry: AuditEntry);
}
```
- Implémentation v1 : `tracing::info!` structuré sur stdout avec `session_id`, `mode`, `action`, `decision`, `reason`, `timestamp`
- Format JSON via `tracing` + `tracing-subscriber` avec `json` layer
- Pas de persistance, pas de query — juste du logging structuré que l'utilisateur peut rediriger
- Enrichi en v1.1+ avec filtrage, rotation, table de bord

### API & Communication Patterns

**MCP Protocol :**
- Transport stdio via `rmcp` (feature `transport-async-rw`)
- Initialisation : `ServerHandler::initialize()` retourne les capabilities avec `enable_tools()` + `enable_resources()` + `enable_prompts()`
- Tous les tools utilisent `Parameters<T>` avec `#[schemars(description)]` pour la génération JSON Schema

**Flux d'un tool handler (3 couches) :**
```rust
// mcp/tools/records.rs — uniquement exposition
#[tool(description = "Get a record by ID")]
async fn get_record(
    Parameters(params): Parameters<GetRecordParams>,
    app: AppRef,  // extrait de self
) -> Result<CallToolResult, McpError> {
    let session = app.session.read().await;
    // 1. Policy check
    app.policy.check_tool("get_record", session.mode)?;
    // 2. Délégation au service (pas de logique métier ici)
    let record = app.svc_record.get(&session, &params.table, &params.id).await?;
    // 3. Mapping MCP
    Ok(CallToolResult::success(vec![Content::json(record)?]))
}

// services/records.rs — orchestration
impl RecordService {
    pub async fn get(&self, session: &SessionContext, table: &str, id: &str) -> Result<Value, ServiceError> {
        let record = self.repo.get(session, table, id).await.map_err(ServiceError::from)?;
        Ok(record)
    }
}

// backend/ — repository impl
impl RecordRepository for TrailBaseRepository {
    async fn get(&self, session: &SessionContext, table: &str, id: &str) -> Result<Value, BackendError> {
        let token = session.token.as_deref().unwrap_or("");
        self.client.request(Method::GET, &format!("/api/tables/{}/{}", table, id), None, token).await
    }
}
```

**Error Handling :**
- 9 types d'erreur standardisés : `Network`, `Auth`, `Forbidden`, `NotFound`, `Validation`, `BudgetExceeded`, `ConfirmationRejected`, `Internal`, `RateLimited`
- `BackendError` → `ServiceError` → `McpError` via `From` traits (une couche de conversion par niveau)
- `thiserror` pour tous les types d'erreur

### Default Operational Values (configurables)

Ces valeurs sont des **paramètres initiaux**, pas des décisions architecturales figées. Elles vivent dans la config TOML et ont des défauts raisonnables pour v1.

| Paramètre | Valeur initiale | Configurable ? |
|-----------|-----------------|----------------|
| Schema cache TTL | 60s | Oui |
| Budget creates/session | 100 | Oui |
| Budget migrations simultanées | 5 | Oui |
| Budget endpoint calls/session (builder) | 50 | Oui |
| Budget admin | illimité | Non (invariant) |
| Confirmation timeout | 60s | Oui (min 30s, max 300s) |
| Max confirmations pendantes | 10 | Oui |
| Retry attempts | 3 | Oui |
| Retry backoff | 1s/2s/4s | Oui |
| HTTP request timeout | 30s | Oui |
| Payload limit SQL | 1 MB | Oui |
| Payload limit record data | 256 KB | Oui |

**Invariants architecturaux** (non configurables, car ce sont des décisions de structure) :
- Il y a un cache TTL pour le schéma (la valeur est configurable)
- Il y a des budgets par session (les limites sont configurables)
- Il y a un timeout de confirmation (la durée est configurable)
- Il y a une stratégie de retries bornée (le nombre et le backoff sont configurables)

### Infrastructure & Deployment

**CI/CD (GitHub Actions) :**
- Workflow `build.yml` : `cargo build --release` sur ubuntu-latest + macos-latest
- Workflow `test.yml` : `cargo test` sur chaque PR
- Workflow `release.yml` : build cross-compilation (linux/amd64, linux/arm64, macos) + Docker image multi-arch

**Docker :**
- Image basée sur `scratch` ou `alpine:latest` (binaire statically linked)
- Tags : `ghcr.io/herold/mcp-trailbase:{version}`, `ghcr.io/herold/mcp-trailbase:latest`
- Multi-arch build avec `docker buildx`

**Configuration Client MCP :**
```json
{
  "mcpServers": {
    "trailbase": {
      "command": "mcp-trailbase",
      "args": ["--mode", "read-only", "--url", "http://localhost:9400"]
    }
  }
}
```

### Decision Impact Analysis

**Implementation Sequence:**
1. Scaffold workspace Cargo + dépendances
2. `domain/` — types purs
3. `error.rs` — hiérarchie d'erreurs 3 niveaux
4. `permissions/` — AccessPolicy trait + 3 implémentations
5. `backend/` — TrailBaseClient stateless + repository traits
6. `services/` — orchestration métier (record_service, schema_service, auth_service, migration_service, endpoint_service)
7. `mcp/` — registre, server, tools, resources, prompts
8. `mcp-trailbase-cli/` — main.rs, config.rs

**Cross-Component Dependencies:**
- `permissions/` → dépendu par `services/` et `mcp/`
- `backend/` (traits repository) → dépendu par `services/`
- `services/` → dépendu par `mcp/` (les handlers MCP appellent les services)
- `mcp/` est le wiring final — reçoit `AppContext` et enregistre tools/resources/prompts

## Implementation Patterns & Consistency Rules

> **Note :** Les conventions détaillées (versions de crates, commandes `cargo new`, règles "All AI Agents MUST", snippets de scaffolding) sont déplacées dans un **Engineering Guide** séparé (`ENGINEERING_GUIDE.md`). Ce document d'architecture ne garde que : frontières entre couches, flux d'appels, responsabilités, invariants.

### Pattern Categories Defined

**Critical Conflict Points Identified:** 4 zones architecturales où des agents IA pourraient faire des choix divergents

### Architecture en 3 couches (flux d'appels)

```
[MCP Client]
    │ (stdio JSON-RPC)
    ▼
┌──────────────────────┐
│   mcp/               │ ← Ne contient QUE l'exposition MCP
│   ├── server.rs      │   ServerHandler, initialize()
│   ├── registry.rs    │   ToolRouter, ResourceRegistry, PromptRegistry
│   ├── tools/         │   1 fichier par tool ou groupe logique
│   │   ├── auth.rs    │   login, refresh_session, logout
│   │   ├── records.rs │   get_record, list_records, create_record, update_record
│   │   ├── migrate.rs │   propose_migration
│   │   ├── endpoint.rs│   call_endpoint
│   │   └── confirm.rs │   confirm_action, reject_action
│   ├── resources/     │   instance.rs, schema.rs, capabilities.rs
│   ├── prompts/       │   explore_instance.rs, propose_change.rs
│   └── response.rs    │   Mappers: domaine → CallToolResult
└────────┬─────────────┘
         │ appelle
         ▼
┌──────────────────────┐
│   services/          │ ← Orchestration métier pure
│   ├── mod.rs         │   Service trait, RecordService, SchemaService
│   ├── record_svc.rs  │   Logique CRUD (policy + guard + repo)
│   ├── schema_svc.rs  │   Découverte schéma avec cache
│   ├── auth_svc.rs    │   Login, refresh, logout orchestration
│   ├── migration_svc  │   Propose migration (SQL parse + risk)
│   └── endpoint_svc   │   Call endpoint
└────────┬─────────────┘
         │ interroge
         ▼
┌──────────────────────┐
│   ports/             │ ← Traits repository (interfaces)
│   ├── mod.rs         │   SchemaRepository, RecordRepository
│   │                  │   AuthRepository, EndpointRepository
│   │                  │   InstanceRepository
│   └── impl/          │  (trailbase_repo.rs en v1)
└────────┬─────────────┘
         │ implémente
         ▼
┌──────────────────────┐
│   backend/           │ ← Concret : HTTP vers TrailBase
│   ├── client.rs      │   TrailBaseClient (stateless, reqwest pool)
│   └── repo.rs        │   impl les traits de ports/
└──────────────────────┘
```

### Règles de frontière entre couches

| Couche | Peut importer | Ne peut PAS importer |
|--------|--------------|---------------------|
| `mcp/` | `services/`, `permissions/`, `AppContext` | `backend/` directement, `reqwest` |
| `services/` | `ports/`, `permissions/`, `domain/` | `rmcp`, `mcp/` |
| `ports/` | `domain/` | Rien d'autre |
| `backend/` | `ports/`, `domain/` | `rmcp`, `mcp/` |
| `permissions/` | `domain/` | `reqwest`, `rmcp` |

### Flux d'un tool handler (template)

```rust
// mcp/tools/records.rs — uniquement parsing MCP + délégation
#[tool(description = "Get a record by ID")]
async fn get_record(
    Parameters(params): Parameters<GetRecordParams>,
    app: AppRef,
) -> Result<CallToolResult, McpError> {
    let session = app.session.read().await;
    app.policy.check_tool("get_record", session.mode)?;
    let record = app.svc_record.get(&session, &params.table, &params.id)
        .await?;
    Ok(CallToolResult::success(vec![Content::json(record)?]))
}

// services/record_svc.rs — orchestration métier
impl RecordService {
    pub async fn get(&self, session: &SessionContext, table: &str, id: &str)
        -> Result<Value, ServiceError>
    {
        let record = self.repo.get(session, table, id).await?;
        if let Some(redact) = &self.config.redact_columns {
            record = redact.apply(record, session.mode);
        }
        Ok(record)
    }
}

// backend/repo.rs — implémentation HTTP concrète
impl RecordRepository for TrailBaseRepository {
    async fn get(&self, session: &SessionContext, table: &str, id: &str)
        -> Result<Value, BackendError>
    {
        let token = session.token.as_deref().unwrap_or("");
        self.client.get(&format!("/tables/{}/records/{}", table, id), token).await
    }
}
```

### Naming Patterns

**Code Naming Conventions (Rust standard):**
- Fonctions/variables : `snake_case`
- Types/Traits/Enums : `PascalCase`
- Constantes : `SCREAMING_CASE`
- Modules/fichiers : `snake_case`
- Tools MCP : le nom de fonction Rust = le nom du tool MCP

**Resource URIs :**
- `trailbase://instance`, `trailbase://schema`, `trailbase://table/{name}`, `trailbase://capabilities`

**Repository Traits :**
- `SchemaRepository`, `RecordRepository`, `AuthRepository`, `EndpointRepository`, `InstanceRepository`

**Services :**
- `RecordService`, `SchemaService`, `AuthService`, `MigrationService`, `EndpointService`

## Project Structure & Boundaries

### Complete Project Directory Structure

```
mcp-trailbase/
├── Cargo.toml                     # Workspace root
├── README.md
├── ENGINEERING_GUIDE.md           # Conventions Rust, #[tool] patterns, versions, review rules
├── .gitignore
├── .github/
│   └── workflows/
│       ├── build.yml              # cargo build --release (ubuntu + macos)
│       ├── test.yml               # cargo test on PR
│       └── release.yml            # Cross-compile + Docker multi-arch
├── crates/
│   ├── mcp-trailbase-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs             # Réexporte les symboles publics, construit AppContext
│   │       ├── domain.rs          # Types purs : AccessMode, RiskLevel, Capabilities, etc.
│   │       ├── error.rs           # BackendError, PolicyError, ServiceError, McpError
│   │       ├── app.rs             # AppContext (global) + SessionContext (session)
│   │       ├── permissions/
│   │       │   ├── mod.rs         # AccessPolicy trait, AuditSink trait
│   │       │   ├── policy.rs      # ReadOnlyPolicy, BuilderPolicy, AdminPolicy
│   │       │   └── guards.rs      # BudgetGuard, ConfirmationGuard, RiskClassification
│   │       ├── ports/
│   │       │   ├── mod.rs         # SchemaRepository, RecordRepository, AuthRepository
│   │       │   │                  # EndpointRepository, InstanceRepository
│   │       │   └── impl/
│   │       │       └── trailbase.rs  # TrailBaseClient + impl des traits ports/
│   │       ├── services/
│   │       │   ├── mod.rs         # RecordService, SchemaService, AuthService
│   │       │   ├── record_svc.rs  # CRUD orchestration
│   │       │   ├── schema_svc.rs  # Découverte + cache
│   │       │   ├── auth_svc.rs    # Login/logout/refresh orchestration
│   │       │   ├── migration_svc  # Propose migration
│   │       │   └── endpoint_svc   # Call endpoint
│   │       ├── mcp/
│   │       │   ├── mod.rs         # Réexporte tout le module MCP
│   │       │   ├── server.rs      # ServerHandler, initialize(), get_info()
│   │       │   ├── registry.rs    # ToolRouter, ResourceRegistry, PromptRegistry
│   │       │   ├── tools/
│   │       │   │   ├── mod.rs     # Liste de tous les tools
│   │       │   │   ├── auth.rs    # login, refresh_session, logout
│   │       │   │   ├── records.rs # get_record, list_records, create_record, update_record
│   │       │   │   ├── migrate.rs # propose_migration
│   │       │   │   ├── endpoint.rs# call_endpoint
│   │       │   │   └── confirm.rs # confirm_action, reject_action
│   │       │   ├── resources/
│   │       │   │   ├── mod.rs     # Liste de toutes les resources
│   │       │   │   ├── instance.rs# trailbase://instance
│   │       │   │   ├── schema.rs  # trailbase://schema, trailbase://table/{name}
│   │       │   │   └── capabilities.rs # trailbase://capabilities
│   │       │   ├── prompts/
│   │       │   │   ├── mod.rs     # Liste de tous les prompts
│   │       │   │   ├── explore.rs # explore-instance
│   │       │   │   └── propose.rs # propose-change
│   │       │   └── response.rs    # Mappers : Value/Domain → CallToolResult
│   │       └── config.rs          # Parsing TOML + env vars + CLI args
│   └── mcp-trailbase-cli/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs            # Entry point: clap args → serve(stdio)
│           └── config.rs          # Fusion CLI + env + defaults
├── config/
│   └── config.example.toml        # Exemple avec valeurs par défaut
└── Dockerfile                     # Multi-arch build
```

### Requirements to Structure Mapping

| Feature | Exposition MCP | Service | Port/Repo |
|---------|--------------|---------|-----------|
| FR-1 trailbase://instance | `mcp/resources/instance.rs` | — (lecture directe via backend) | `InstanceRepository` |
| FR-2 trailbase://schema/table | `mcp/resources/schema.rs` | `SchemaService` (cache) | `SchemaRepository` |
| FR-3 trailbase://capabilities | `mcp/resources/capabilities.rs` | — (généré depuis AccessPolicy) | — |
| FR-4 Auth (login/refresh/logout) | `mcp/tools/auth.rs` | `AuthService` | `AuthRepository` |
| FR-5 Lecture records | `mcp/tools/records.rs` | `RecordService` | `RecordRepository` |
| FR-6 Écriture records | `mcp/tools/records.rs` | `RecordService` | `RecordRepository` |
| FR-7 propose_migration | `mcp/tools/migrate.rs` | `MigrationService` | `SchemaRepository` |
| FR-8 call_endpoint | `mcp/tools/endpoint.rs` | `EndpointService` | `EndpointRepository` |
| FR-9 explore-instance prompt | `mcp/prompts/explore.rs` | — (template message) | — |
| FR-10 propose-change prompt | `mcp/prompts/propose.rs` | — (template message) | — |

### Integration Points

```
mcp/tools/* → services/* → ports/ (traits) → ports/impl/trailbase.rs (HTTP)
                  ↘ permissions/ (policy + guards)
                  ↘ app.rs (AppContext + SessionContext)
```

- `mcp/tools/` reçoit `Arc<AppContext>` + `Arc<RwLock<SessionContext>>` — appelle les services, ne fait pas de requêtes HTTP directes
- `services/` reçoit les références aux repository traits via `AppContext` — pas de `reqwest` dans les services
- `ports/impl/trailbase.rs` implémente tous les repository traits via `TrailBaseClient` stateless (token depuis SessionContext)
- `error.rs` définit 4 niveaux : `BackendError` → `ServiceError` → `McpError`, avec `From` traits entre chaque niveau

## Architecture Validation Results

### Coherence Validation ✅

**Decision Compatibility:**
Tous les choix technologiques sont compatibles : `rmcp 1.7.0` + `reqwest 0.13.4` + `tokio 1.52.3` + `serde 1.0.228` — stack Rust standard, aucun conflit. La séparation en 3 couches (mcp/services/ports) est cohérente avec les repository traits et le `AppContext` central.

**Pattern Consistency:**
Le flux `mcp/tools → services → ports/impl` est uniforme pour tous les tools. Chaque handler MCP suit le même template : parser → policy check → service call → response mapping. Les repository traits sont symétriques (mêmes signatures de méthodes avec `&SessionContext`).

**Structure Alignment:**
La structure `mcp/` en sous-modules (tools/, resources/, prompts/, server/, registry/) empêche le fourre-tout. `services/` isole l'orchestration métier du transport HTTP et de l'exposition MCP. `ports/` avec impl séparée permet les tests mockés.

### Requirements Coverage Validation ✅

**Functional Requirements Coverage:**
Tous les 10 FR sont couverts avec une couche dédiée par responsabilité :
- FR-1→FR-3 (Resources) → `mcp/resources/` → (backend direct ou `services/`)
- FR-4 (Auth) → `mcp/tools/auth.rs` → `AuthService` → `AuthRepository`
- FR-5→FR-6 (Records) → `mcp/tools/records.rs` → `RecordService` → `RecordRepository`
- FR-7 (Migration) → `mcp/tools/migrate.rs` → `MigrationService` → `SchemaRepository`
- FR-8 (Endpoints) → `mcp/tools/endpoint.rs` → `EndpointService` → `EndpointRepository`
- FR-9→FR-10 (Prompts) → `mcp/prompts/`

**Non-Functional Requirements Coverage:**
- NFR-1 (Performance) → Cache schema dans `SchemaService`, `reqwest` connection pooling
- NFR-2 (Concurrence) → `Arc<AppContext>` + tokio, `Arc<RwLock<SessionContext>>` par connexion
- NFR-3 (Erreurs typées) → 3 niveaux d'erreur avec `From` traits
- NFR-4 (Résilience) → Retries dans `TrailBaseClient` (stateless)
- NFR-5 (Distribution) → Binaire musl + Docker multi-arch

### Implementation Readiness Validation ✅

**Decision Completeness:**
Toutes les décisions critiques sont documentées avec versions vérifiées (via `cargo search`). La stack complète est spécifiée (rmcp 1.7.0, reqwest 0.13.4, clap 4.6.1, tokio 1.52.3, serde 1.0.228, thiserror 2.0.18, tracing 0.1.44, schemars 1.2.1).

**Structure Completeness:**
L'arborescence complète est définie (workspace, 2 crates, 12 modules core, 2 modules cli, GitHub Actions, Dockerfile). Chaque fichier a son rôle documenté.

**Pattern Completeness:**
6 catégories de patterns définies (naming, structure, format, communication, process, enforcement). Template Rust concret fourni pour les tool handlers et la session state. Anti-patterns explicitement listés.

### Gap Analysis Results

**Corrections appliquées dans cette révision :**
1. ✅ Read-only clarifié → Option A (données lisibles avec rédaction)
2. ✅ Architecture 3 couches → `mcp/`, `services/`, `ports/` avec règles d'import strictes
3. ✅ `services/` ajouté → orchestration métier séparée des handlers MCP
4. ✅ `AppContext` + `SessionContext` → deux structures distinctes
5. ✅ Session découplée de `TrailBaseClient` → client stateless, token dans SessionContext
6. ✅ `mcp/` en sous-modules → server, registry, tools/, resources/, prompts/, response
7. ✅ Valeurs opérationnelles → Section "Default Operational Values" séparée des invariants
8. ✅ Ports explicites → 5 repository traits + impl TrailBase
9. ✅ Audit v1 → tracing structuré sur stdout (plus de no-op)
10. ✅ Credentials simplifiés → Env vars + CLI args uniquement en v1

### Architecture Completeness Checklist

**Requirements Analysis**
- [x] Project context thoroughly analyzed
- [x] Scale and complexity assessed
- [x] Technical constraints identified
- [x] Cross-cutting concerns mapped

**Architectural Decisions**
- [x] Critical decisions documented with versions
- [x] Technology stack fully specified
- [x] Integration patterns defined
- [x] Performance considerations addressed

**Implementation Patterns**
- [x] Naming conventions established
- [x] Structure patterns defined
- [x] Communication patterns specified
- [x] Process patterns documented

**Project Structure**
- [x] Complete directory structure defined
- [x] Component boundaries established
- [x] Integration points mapped
- [x] Requirements to structure mapping complete

### Architecture Readiness Assessment

**Overall Status:** READY FOR IMPLEMENTATION

**Confidence Level:** High

**Key Strengths:**
- Modèle de sécurité 4 couches complet (Policy/Guard/Audit/Hook)
- Architecture hexagonale avec séparation claire domaine/ports/adapters
- Conventions de code exhaustives pour la consistency inter-agents
- Versions de toutes les dépendances vérifiées

**Areas for Future Enhancement:**
- Nettoyage de la duplication Cross-Cutting Concerns dans le document
- Tests d'intégration avec TrailBase testcontainer (v1.1+)
- External Policy Hook (v1.1+)
- HTTP streamable transport (v2)

### Implementation Handoff

**AI Agent Guidelines:**
- Suivre les frontières entre couches : `mcp/` ne contient que de l'exposition, `services/` de l'orchestration, `ports/` des interfaces
- Ne pas importer `reqwest` ou `rmcp` hors de leurs couches autorisées
- Utiliser les repository traits pour accéder à TrailBase — pas d'appels HTTP directs dans `services/` ou `mcp/`
- Consulter `ENGINEERING_GUIDE.md` pour les conventions détaillées de code (versions, clippy, patterns `#[tool]`, structure de tests)

**Documents de référence :**
- `architecture.md` (ce document) : frontières, flux, invariants architecturaux
- `ENGINEERING_GUIDE.md` : versions de crates, règles de review, conventions Rust, snippets
- ADR dans `_bmad-output/planning-artifacts/` : décisions ciblées (cache, auth, retries, budgets)

**First Implementation Priority:**
1. Scaffold workspace Cargo
2. Définir les types `domain/` et `error.rs`
3. Implémenter `permissions/` (AccessPolicy + Guards)
4. Implémenter `ports/` traits + `backend/` (TrailBaseClient stateless)
5. Implémenter `app.rs` (AppContext + SessionContext)
6. Implémenter `services/` (orchestration métier)
7. Implémenter `mcp/` (exposition MCP + wiring final)
