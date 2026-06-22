# Acceptance Auditor — Spec compliance review

**Target:** Story 1.1 — Scaffold workspace Cargo, types domaine et hiérarchie d'erreurs
**Role:** You are an Acceptance Auditor. Review this diff against the spec/story file and context docs. Check for: violations of acceptance criteria, deviations from spec intent, missing implementation of specified behavior, contradictions between spec constraints and actual code.

## Diff to review

(Same diff as Blind Hunter — see `review-1-1-blind-hunter.md` for the full diff content.)

## Spec / Story file

The story file is at `_bmad-output/implementation-artifacts/1-1-scaffold-workspace-cargo-types-domaine-et-hierarchie-derreurs.md`.

### Acceptance Criteria

1. **Workspace compile** — `cargo build --workspace` réussit sans erreur
2. **Clippy strict** — `cargo clippy --workspace -- -D warnings` passe
3. **Tests** — `cargo test --workspace` passe avec ≥ 1 test par crate
4. **Structure** — Le workspace contient exactement 2 crates : `mcp-trailbase-core` (lib) + `mcp-trailbase-cli` (bin)
5. **Module scaffold** — `mcp-trailbase-core/src/` contient les modules amorcés : `domain`, `error`, `permissions`, `backend`, `auth`, `schema`, `records`, `migrations`, `endpoints`, `instance`, `mcp` (chacun avec un `mod.rs` ou `// TODO` minimal, structure importable par les stories suivantes)
6. **AccessMode::from_str** — `"read-only"`, `"builder"`, `"admin"` retournent le bon variant ; une valeur invalide retourne une erreur claire
7. **Types agnostiques** — `AccessMode`, `RiskLevel`, `Intention`, `Capabilities`, `TableInfo`, `RecordId`, `RecordData` n'importent PAS `reqwest` ni `rmcp`
8. **3 types d'erreur** — `BackendError`, `PolicyError`, `McpError` implémentent `Display` + `std::error::Error` (via `thiserror`) + conversions `From` entre types
9. **Réexports** — `lib.rs` expose les symboles publics essentiels pour que les crates downstream (cli) puissent tout importer depuis `mcp_trailbase_core`

### Key constraints from story details

- Domain types must NOT import reqwest or rmcp (AC #7)
- lib.rs must NOT have `pub use` for symbols that don't exist yet
- Each `pub mod` in lib.rs must have a corresponding file
- No `schemars::JsonSchema` derive on domain types in this story
- Workspace members must be `["crates/*"]` or explicit list of both crates
- CLI main.rs must be minimal
- `BackendError::Network` wraps `Box<dyn std::error::Error + Send + Sync>` (using `#[source]`)
- ServiceError must NOT be created in this story
- All 3 error types use `#[derive(thiserror::Error)]`

## Output format

Produce a Markdown findings list. Each finding should have:
- **AC violated:** Which acceptance criterion or spec constraint
- **Title:** One-line descriptive title
- **Evidence:** From the diff — file, line, code snippet
- **Issue:** Description of the deviation
- **Severity:** Violation / Warning / Observation
