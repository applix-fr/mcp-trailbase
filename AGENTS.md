# mcp-trailbase — AGENTS.md

Rust workspace with 2 crates: `mcp-trailbase-core` (lib) + `mcp-trailbase-cli` (bin). Stack: tokio async, rmcp 1.7 (MCP protocol), reqwest 0.11 (rustls-only), clap 4.6, serde, thiserror, tracing.

## Build & Test

```bash
cargo build --workspace
cargo test --workspace                    # currently 243 passed, 1 ignored
cargo test --package mcp-trailbase-core   # single crate
cargo test test_session_invalidate_clears_tokens  # by name
clippy --workspace -- -D warnings
```

No CI workflows, no pre-commit hooks, no codegen.

## Architecture

Hexagonal 3-layer: `mcp/` (exposition) → `services/` (orchestration) → `ports/` (traits) → `backend/` (HTTP).

**Layered boundaries**: `mcp/` never imports `backend/` directly; `services/` never imports `rmcp` or `reqwest`; `ports/` contains only traits.

**Modules are flat** in `src/` (not nested as README shows). The only subdirectory is `src/ports/`:

| File | Status | Story |
|------|--------|-------|
| `domain.rs` — AccessMode, RiskLevel, Capabilities, TableInfo, RecordId, Intention | ✅ Stable | 1.1 |
| `error.rs` — BackendError → PolicyError → McpError (non_exhaustive enums) | ✅ Stable | 1.3 |
| `config.rs` — Resolved via CLI > env > TOML > defaults, validate(), merge() | ✅ Stable | 1.2 |
| `backend.rs` — TrailBaseClient (stateless, reqwest, retry, URL validation) | ✅ Stable | 1.4 |
| `ports/` — 5 traits (Auth, Instance, Schema, Record, Endpoint), all `Send + Sync` | ✅ Stable | 1.4 |
| `app.rs` — AppContext (Arc), SessionContext (Arc<RwLock<>>), BudgetState, PendingAction | ✅ Stable | 1.5 |
| `ports::mocks` — 5 mock repos with atomic counters and configurable results | ✅ Stable | 1.4 |
| `auth.rs` — login/refresh/logout | ⏳ TODO | 1.6 |
| `permissions.rs` — ReadOnlyPolicy / BuilderPolicy / AdminPolicy | ⏳ TODO | 2.1, 3.1 |
| `schema.rs` — cache TTL + introspection | ⏳ TODO | 2.2 |
| `records.rs` — get/list/create/update | ⏳ TODO | 2.6, 3.4 |
| `migrations.rs` — propose_migration | ⏳ TODO | 3.6 |
| `endpoints.rs` — call_endpoint | ⏳ TODO | 3.5 |
| `instance.rs` — trailbase://instance resource | ⏳ TODO | 2.3 |
| `mcp.rs` — ServerHandler, tool/resource/prompt registration | ⏳ TODO | 1.7 |

## Key Design Decisions

- **Token ownership**: `SessionContext` is sole token owner. `TrailBaseClient` is stateless — token passed as `Option<&str>` per call. Manual `Debug` impls mask tokens with `"****"`.
- **AppContext** (`Arc`) holds config, 5 repo traits, audit/policy (wired via `Arc<RwLock<>>` after construction). **SessionContext** (`Arc<RwLock<>>`) holds mode, tokens, AtomicU32 budgets, pending_confirmations.
- **BudgetState** uses `AtomicU32` with `compare_exchange_weak` — no TOCTOU window.
- **Error hierarchy**: `BackendError` → `PolicyError` → `McpError`, all `#[non_exhaustive]`, all have `From` conversions.
- **Mocks** gated behind `#[cfg(any(test, feature = "test-utils"))]`.
- **AccessMode** serialized kebab-case: `"read-only"|"builder"|"admin"`. Accepts aliases `ro|b|a` in both `FromStr` and serde.

## Config Resolution & Quirks

Priority: CLI args > env vars > TOML file > built-in defaults.

- Env vars: `MCP_TRAILBASE_*` prefix (MODE, URL, TRANSPORT, PASSWORD, etc.)
- **Password is NEVER read from TOML** — `validate_toml_source()` rejects it. Use `MCP_TRAILBASE_PASSWORD` env var or `--password` CLI arg only.
- **HTTPS required** for non-local URLs (localhost/127.0.0.1/::1 exempted).
- `Config` uses `#[serde(deny_unknown_fields)]` — unknown TOML fields cause errors.
- `Config::merge()` is a consuming pattern: `defaults.merge(toml).merge(env).merge(cli)`. Only `Some` values override.

## Testing

- Inline `#[cfg(test)] mod tests` at end of each source file. No separate `tests/` directory.
- HTTP tests use wiremock 0.6 with `#[tokio::test]`.
- Use `ports::mocks` (gated by `#[cfg(test)]`) for unit tests without HTTP.
- Mock repositories track call counts via `AtomicUsize` and capture last parameters.
- `ConfigError::IoError` and `ConfigError::ParseError` contain a `path` field.
