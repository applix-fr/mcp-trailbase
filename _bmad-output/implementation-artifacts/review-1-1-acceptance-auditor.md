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

---

## Findings

### Finding 1 — ✅ AC 1: Workspace compile
- **AC violated:** None (PASS)
- **Title:** Workspace builds successfully
- **Evidence:** `cargo build --workspace` → `Finished dev profile [unoptimized + debuginfo] target(s) in 0.93s`
- **Issue:** N/A — criterion satisfied
- **Severity:** PASS

### Finding 2 — ✅ AC 2: Clippy strict
- **AC violated:** None (PASS)
- **Title:** Clippy passes with `-D warnings`
- **Evidence:** `cargo clippy --workspace -- -D warnings` → `cargo clippy: No issues found`
- **Issue:** N/A — criterion satisfied
- **Severity:** PASS

### Finding 3 — ✅ AC 3: Tests pass
- **AC violated:** None (PASS)
- **Title:** All tests pass with ≥1 per crate
- **Evidence:** `cargo test --workspace` → `95 passed, 1 ignored (3 suites, 0.01s)`
  - Core crate: extensive unit tests for AccessMode, RiskLevel, Intention, Capabilities, TableInfo, RecordId, RecordData, + error Display, Error trait bounds, and From conversions
  - CLI crate: `test_can_import_core_types` verifies all core re-exports are accessible
- **Issue:** N/A — criterion satisfied
- **Severity:** PASS

### Finding 4 — ✅ AC 4: Workspace structure
- **AC violated:** None (PASS)
- **Title:** Exactly 2 workspace crates
- **Evidence:** `Cargo.toml` root has `members = ["crates/*"]`. `crates/` contains exactly 2 directories: `mcp-trailbase-core` (lib) and `mcp-trailbase-cli` (bin).
- **Issue:** N/A — criterion satisfied
- **Severity:** PASS

### Finding 5 — ✅ AC 5: Module scaffold
- **AC violated:** None (PASS)
- **Title:** All 11 required modules scaffolded with TODO stubs
- **Evidence:** `crates/mcp-trailbase-core/src/` contains:
  - `domain.rs` — fully implemented (475+ lines)
  - `error.rs` — fully implemented (411+ lines)
  - `permissions.rs` — `// TODO: implemented in Story 2.1`
  - `backend.rs` — `// TODO: implemented in Story 1.3`
  - `auth.rs` — `// TODO: implemented in Story 1.6`
  - `schema.rs` — `// TODO: implemented in Story 2.2`
  - `records.rs` — `// TODO: implemented in Story 2.6`
  - `migrations.rs` — `// TODO: implemented in Story 3.6`
  - `endpoints.rs` — `// TODO: implemented in Story 3.5`
  - `instance.rs` — `// TODO: implemented in Story 2.3`
  - `mcp.rs` — `// TODO: implemented in Story 1.7`
- **Issue:** N/A — all required modules present with TODO stubs. An additional module `config.rs` (from Story 1.2) is also present but does not violate this criterion.
- **Severity:** PASS

### Finding 6 — ✅ AC 6: AccessMode::from_str
- **AC violated:** None (PASS)
- **Title:** AccessMode parsing works for all required inputs
- **Evidence:** `domain.rs` — `FromStr for AccessMode`:
  - `"read-only"` → `AccessMode::ReadOnly`
  - `"builder"` → `AccessMode::Builder`
  - `"admin"` → `AccessMode::Admin`
  - Plus short aliases: `"ro"`, `"b"`, `"a"`
  - Invalid input → `ParseAccessModeError` with clear message listing valid modes
- **Issue:** N/A — criterion satisfied. Aliases are an additive improvement.
- **Severity:** PASS

### Finding 7 — ✅ AC 7: Types agnostiques (no reqwest/rmcp)
- **AC violated:** None (PASS)
- **Title:** Domain types have no reqwest/rmcp imports
- **Evidence:** `domain.rs` only imports: `serde::{Deserialize, Serialize}`, `std::fmt`, `std::str::FromStr`. No `use reqwest` or `use rmcp` anywhere in the file.
  ```
  use serde::{Deserialize, Serialize};
  use std::fmt;
  use std::str::FromStr;
  ```
- **Issue:** N/A — criterion satisfied
- **Severity:** PASS

### Finding 8 — ✅ AC 8: Error hierarchy (Display + Error + From)
- **AC violated:** None (PASS)
- **Title:** Three error types with thiserror derives and From conversions
- **Evidence:** `error.rs`:
  - `BackendError`: 6 variants, `#[derive(thiserror::Error)]`, `Display` via `#[error(...)]`, `std::error::Error` via thiserror
  - `PolicyError`: 6 variants, same
  - `McpError`: 10 variants, same
  - `From<BackendError> for PolicyError` — maps all 6 variants
  - `From<BackendError> for McpError` — maps all 6 variants
  - `From<PolicyError> for McpError` — maps all 6 variants
- **Issue:** N/A — criterion satisfied
- **Severity:** PASS

### Finding 9 — ✅ AC 9: Réexports
- **AC violated:** None (PASS)
- **Title:** lib.rs re-exports essential symbols
- **Evidence:** `lib.rs`:
  ```rust
  pub use domain::{
      AccessMode, Capabilities, Intention, ParseAccessModeError, ParseIntentionError,
      ParseRecordIdError, ParseRiskLevelError, RecordData, RecordId, RiskLevel, TableInfo,
  };
  pub use error::{BackendError, McpError, PolicyError};
  ```
  CLI crate test `test_can_import_core_types` confirms all types are accessible from `mcp_trailbase_core::`.
- **Issue:** N/A — criterion satisfied
- **Severity:** PASS

---

### Finding 10 — ⚠️ Constraint: BackendError removed `Unexpected` variant
- **AC violated:** Constraint deviation (Task 4 variant list)
- **Title:** BackendError has 6 variants instead of the 7 specified in tasks
- **Evidence:** `error.rs` — `BackendError` has: `Auth`, `Forbidden`, `NotFound`, `Validation`, `Network(#[source] Box<dyn std::error::Error + Send + Sync>)`, `Internal`. The `Unexpected(String)` variant present in the original diff was removed.
- **Issue:** The story's Task 4 lists `Unexpected` as one of the 7 variants. It was removed in a later iteration. The acceptance criteria (#8) does not enumerate variants, so this is not an AC violation, but it deviates from the detailed task specification.
- **Severity:** Observation

### Finding 11 — ⚠️ Constraint: Dependency version drift from spec
- **AC violated:** Constraint deviation (Dev notes dependency versions)
- **Title:** `thiserror` pinned to v1 instead of v2.0.18 per spec
- **Evidence:** `crates/mcp-trailbase-core/Cargo.toml` line 10:
  ```toml
  thiserror = "1"
  ```
  Story dev notes specify: `thiserror = "2.0.18"`. Also `reqwest = "0.11"` instead of `"0.13.4"`, and `tokio` uses explicit features instead of `features = ["full"]`.
- **Issue:** The dev notes explicitly list checked dependency versions. The actual `Cargo.toml` uses older major versions for `thiserror` (1 vs 2) and `reqwest` (0.11 vs 0.13), and a more restrictive `tokio` feature set. These do not break any acceptance criterion but represent spec drift.
- **Severity:** Observation

### Finding 12 — ⚠️ Constraint: CLI main.rs exceeds "minimal"
- **AC violated:** Constraint deviation
- **Title:** main.rs has full CLI arg parsing with Config loading
- **Evidence:** `crates/mcp-trailbase-cli/src/main.rs` — 80+ lines including `CliArgs` struct with `#[derive(Parser)]`, config file loading, env var merging, CLI override logic, and `#[tokio::main]` async entrypoint.
- **Issue:** The constraint says "CLI main.rs must be minimal." The original story 1.1 diff had `fn main() { println!("mcp-trailbase CLI"); }` which was minimal. The current expanded version includes Story 1.2 additions (config, clap args). This does not violate the story 1.1 AC since the additional code came from a later story, but the constraint is noted.
- **Severity:** Observation

---

## Summary

| Acceptance Criterion | Status |
|---|---|
| AC 1 — Workspace compile | ✅ PASS |
| AC 2 — Clippy strict | ✅ PASS |
| AC 3 — Tests (≥1 per crate) | ✅ PASS (95 tests) |
| AC 4 — Exactly 2 crates | ✅ PASS |
| AC 5 — Module scaffold (11 modules) | ✅ PASS |
| AC 6 — AccessMode::from_str | ✅ PASS |
| AC 7 — Types agnostiques (no reqwest/rmcp) | ✅ PASS |
| AC 8 — 3 error types + Display + Error + From | ✅ PASS |
| AC 9 — Re-exports | ✅ PASS |

**All 9 acceptance criteria are satisfied.** No violations found.

**Observations (3):**
1. `BackendError::Unexpected` variant removed from the task-level spec (not an AC requirement)
2. Dependency version drift: `thiserror = "1"` vs specified `"2.0.18"`, `reqwest = "0.11"` vs `"0.13.4"`
3. CLI main.rs expanded beyond "minimal" by later story additions (Story 1.2)

**Verdict: SPEC COMPLIANT** ✅ — The implementation meets all acceptance criteria for Story 1.1. The observations above are non-blocking and reflect normal iteration/maintenance across story boundaries.
