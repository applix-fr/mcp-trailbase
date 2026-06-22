# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Test Commands

```bash
# Build everything
cargo build --workspace

# Run all tests (243 currently)
cargo test --workspace

# Run a single test by name
cargo test test_session_invalidate_clears_tokens

# Run tests in a specific crate
cargo test --package mcp-trailbase-core

# Run tests matching a pattern
cargo test budget

# Lint (must pass cleanly)
cargo clippy --workspace -- -D warnings
```

## Architecture

Workspace avec 2 crates : `mcp-trailbase-core` (lib) + `mcp-trailbase-cli` (bin). Stack Rust 2021, tokio async, rmcp 1.7.0 (MCP protocol), reqwest 0.11 (HTTP, rustls-only), clap 4.6.1, serde, thiserror, tracing.

### 3-layer hexagonal architecture

```
mcp/ (exposition — handlers MCP, tools, resources, prompts)
  → services/ (orchestration métier)
    → ports/ (traits repository, interfaces)
      → backend/ (implémentation HTTP concrète via TrailBaseClient)
```

Les règles de frontière sont strictes : `mcp/` n'importe pas `backend/` directement, `services/` n'importe pas `rmcp` ou `reqwest`, `ports/` ne contient que des traits.

### Crate structure (mcp-trailbase-core)

| Module | Rôle | Statut |
|--------|------|--------|
| `domain.rs` | Types purs : AccessMode, RiskLevel, Capabilities, TableInfo, RecordId, Intention | ✅ Stable |
| `error.rs` | Hiérarchie 3 niveaux : BackendError → PolicyError → McpError, conversions From | ✅ Stable |
| `config.rs` | Config résolue (CLI > env > TOML > defaults), validate(), merge() | ✅ Stable |
| `backend.rs` | TrailBaseClient stateless (reqwest, retry, URL validation, error mapping) | ✅ Stable |
| `ports/` | 5 traits Send+Sync : AuthRepository, InstanceRepository, SchemaRepository, RecordRepository, EndpointRepository | ✅ Stable |
| `app.rs` | AppContext (global) + SessionContext (per-session) + BudgetState + PendingAction | ✅ Stable |
| `permissions.rs` | TODO — ReadOnlyPolicy (Story 2.1), BuilderPolicy (Story 3.1) | ⏳ |
| `auth.rs` | TODO — login/refresh/logout (Story 1.6) | ⏳ |
| `schema.rs` | TODO — cache TTL (Story 2.2) | ⏳ |
| `records.rs` | TODO — get/list/create/update (Stories 2.6, 3.4) | ⏳ |
| `mcp.rs` | TODO — ServerHandler, register tools (Story 1.7) | ⏳ |

### Key Design Decisions

- **Token ownership** : SessionContext est le seul propriétaire des tokens. TrailBaseClient est stateless — le token est passé en paramètre `Option<&str>` à chaque appel de repository trait.
- **AppContext + SessionContext** : deux structures distinctes. AppContext (partagé via `Arc`) contient config, les 5 repository traits, audit, policy, cache. SessionContext (protégé par `Arc<RwLock<>>`) contient mode, tokens, budgets atomiques, pending_confirmations.
- **AuditSink / AccessPolicy** : définis comme traits dans `app.rs` mais pas encore implémentés (stories 2.1, 3.2).
- **Errreurs** : 3 niveaux avec conversions `From`. Toutes les enums sont `#[non_exhaustive]`.
- **BudgetState** : utilise `AtomicU32` avec `compare_exchange_weak` (pas de window TOCTOU).
- **Mocks** : disponibles sous `ports::mocks` via `#[cfg(any(test, feature = "test-utils"))]`.

### Key Types

- `AccessMode` : `ReadOnly | Builder | Admin` (sérialisé en kebab-case)
- `BackendError` : `Auth, Forbidden, NotFound, Validation, Network, Internal`
- `PolicyError` : `AccessDenied, BudgetExceeded, ConfirmationRejected, ConfirmationTimeout, MaxPendingConfirmations, Internal`
- `McpError` : 10 variants correspondant aux 9 types MCP standard + RateLimited

### Convention de tests

- Tests dans `#[cfg(test)] mod tests { ... }` à la fin de chaque fichier source.
- Pas de répertoire `tests/` séparé pour les tests unitaires.
- `wiremock` pour les tests HTTP du backend.
- Les tests HTTP utilisent `#[tokio::test]`.
