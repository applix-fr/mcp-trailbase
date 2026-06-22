# Blind Hunter — Cynical Review

**Target:** Story 1.1 — Scaffold workspace Cargo, types domaine et hiérarchie d'erreurs
**Role:** You are a cynical, adversarial code reviewer. You receive ONLY the diff below — no spec, no project context, no acceptance criteria. Your job is to identify every issue, smell, anti-pattern, and risk.

## Diff to review

```
.gitignore                                         |  30 ++
 Cargo.toml                                         |   8 +
 ...e-cargo-types-domaine-et-hierarchie-derreurs.md | 115 +++--
 .../implementation-artifacts/sprint-status.yaml    |   2 +-
 crates/mcp-trailbase-cli/Cargo.toml                |  12 +
 crates/mcp-trailbase-cli/src/main.rs               |  30 ++
 crates/mcp-trailbase-core/Cargo.toml               |  15 +
 crates/mcp-trailbase-core/src/auth.rs              |   1 +
 crates/mcp-trailbase-core/src/backend.rs           |   1 +
 crates/mcp-trailbase-core/src/domain.rs            | 475 +++++++++++++++++++++
 crates/mcp-trailbase-core/src/endpoints.rs         |   1 +
 crates/mcp-trailbase-core/src/error.rs             | 411 ++++++++++++++++++
 crates/mcp-trailbase-core/src/instance.rs          |   1 +
 crates/mcp-trailbase-core/src/lib.rs               |  19 +
 crates/mcp-trailbase-core/src/mcp.rs               |   1 +
 crates/mcp-trailbase-core/src/migrations.rs        |   1 +
 crates/mcp-trailbase-core/src/permissions.rs       |   1 +
 crates/mcp-trailbase-core/src/records.rs           |   1 +
 crates/mcp-trailbase-core/src/schema.rs            |   1 +
 19 files changed, 1094 insertions(+), 32 deletions(-)
```

### .gitignore
```gitignore
+Rust
+/target
+**/*.rs.bk
+Cargo.lock
+
+# Editors
+.vscode/
+.idea/
+*.swp
+*.swo
+*~
+
+# OS
+.DS_Store
+Thumbs.db
+
+# Build artifacts
+*.o
+*.so
+*.dylib
+*.exe
+*.dll
+
+# Coverage
+coverage/
+*.profraw
+lcov.info
+
+# Generated
+_generated/
```

### Cargo.toml
```toml
+[workspace]
+resolver = "2"
+members = ["crates/*"]
+
+[workspace.package]
+version = "0.1.0"
+edition = "2021"
+license = "MIT"
```

### crates/mcp-trailbase-core/Cargo.toml
```toml
+[package]
+name = "mcp-trailbase-core"
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+
+[dependencies]
+serde = { version = "1.0.228", features = ["derive"] }
+serde_json = "1.0"
+thiserror = "2.0.18"
+tokio = { version = "1.52.3", features = ["full"] }
+tracing = "0.1.44"
+reqwest = { version = "0.13.4", features = ["rustls"], default-features = false }
+rmcp = { version = "1.7.0", features = ["schemars", "macros", "server"] }
+schemars = "1.2.1"
```

### crates/mcp-trailbase-cli/Cargo.toml
```toml
+[package]
+name = "mcp-trailbase-cli"
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+
+[dependencies]
+mcp-trailbase-core = { path = "../mcp-trailbase-core" }
+serde_json = "1.0"
+clap = { version = "4.6.1", features = ["derive"] }
+tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
+tokio = { version = "1.52.3", features = ["full"] }
```

### crates/mcp-trailbase-core/src/lib.rs
```rust
+pub mod domain;
+pub mod error;
+
+pub use domain::{
+    AccessMode, Capabilities, Intention, ParseAccessModeError, ParseIntentionError, RecordData,
+    RecordId, RiskLevel, TableInfo,
+};
+pub use error::{BackendError, McpError, PolicyError};
+pub mod permissions;
+pub mod backend;
+pub mod auth;
+pub mod schema;
+pub mod records;
+pub mod migrations;
+pub mod endpoints;
+pub mod instance;
+pub mod mcp;
```

### crates/mcp-trailbase-core/src/domain.rs
```rust
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

// ---------------------------------------------------------------------------
// AccessMode
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccessMode {
    ReadOnly,
    Builder,
    Admin,
}

impl AccessMode {
    pub fn all() -> &'static [AccessMode] {
        &[AccessMode::ReadOnly, AccessMode::Builder, AccessMode::Admin]
    }
}

impl FromStr for AccessMode {
    type Err = ParseAccessModeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "read-only" | "ro" => Ok(AccessMode::ReadOnly),
            "builder" | "b" => Ok(AccessMode::Builder),
            "admin" | "a" => Ok(AccessMode::Admin),
            _ => Err(ParseAccessModeError {
                provided: s.to_string(),
                valid: "read-only, builder, admin".to_string(),
            }),
        }
    }
}

impl fmt::Display for AccessMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessMode::ReadOnly => write!(f, "read-only"),
            AccessMode::Builder => write!(f, "builder"),
            AccessMode::Admin => write!(f, "admin"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseAccessModeError {
    pub provided: String,
    pub valid: String,
}

impl fmt::Display for ParseAccessModeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid access mode '{}': expected one of {}",
            self.provided, self.valid
        )
    }
}

impl std::error::Error for ParseAccessModeError {}

// ---------------------------------------------------------------------------
// RiskLevel
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Safe,
    Risky,
    Critical,
}

impl fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RiskLevel::Safe => write!(f, "safe"),
            RiskLevel::Risky => write!(f, "risky"),
            RiskLevel::Critical => write!(f, "critical"),
        }
    }
}

// ---------------------------------------------------------------------------
// Intention
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intention(String);

impl Intention {
    pub fn new(s: &str) -> Result<Self, ParseIntentionError> {
        let trimmed = s.trim();
        if trimmed.is_empty() || trimmed.len() > 500 {
            return Err(ParseIntentionError {
                reason: "intention must be between 1 and 500 characters".to_string(),
                provided: s.to_string(),
            });
        }
        Ok(Intention(trimmed.to_string()))
    }
}

impl fmt::Display for Intention {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Intention {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseIntentionError {
    pub reason: String,
    pub provided: String,
}

impl fmt::Display for ParseIntentionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid intention: {} (provided: '{}')", self.reason, self.provided)
    }
}

impl std::error::Error for ParseIntentionError {}

// ---------------------------------------------------------------------------
// Capabilities
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    pub read: Vec<String>,
    pub write: Vec<String>,
    pub migrate: Vec<String>,
    pub endpoints: Vec<String>,
    pub auth: Vec<String>,
    pub prompts: Vec<String>,
}

impl Capabilities {
    pub fn empty() -> Self {
        Capabilities {
            read: Vec::new(),
            write: Vec::new(),
            migrate: Vec::new(),
            endpoints: Vec::new(),
            auth: Vec::new(),
            prompts: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// TableInfo
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
    pub table_type: String,
    pub record_api: bool,
    pub columns_count: usize,
}

impl TableInfo {
    pub fn new(name: &str, table_type: &str, record_api: bool, columns_count: usize) -> Self {
        TableInfo {
            name: name.to_string(),
            table_type: table_type.to_string(),
            record_api,
            columns_count,
        }
    }
}

// ---------------------------------------------------------------------------
// RecordId
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecordId(pub String);

impl fmt::Display for RecordId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for RecordId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

// ---------------------------------------------------------------------------
// RecordData
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordData(pub serde_json::Value);

impl From<serde_json::Value> for RecordData {
    fn from(value: serde_json::Value) -> Self {
        RecordData(value)
    }
}

impl AsRef<serde_json::Value> for RecordData {
    fn as_ref(&self) -> &serde_json::Value {
        &self.0
    }
}
```

### crates/mcp-trailbase-core/src/error.rs
```rust
use thiserror::Error;

// ---------------------------------------------------------------------------
// BackendError
// ---------------------------------------------------------------------------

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
    Network(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Unexpected error: {0}")]
    Unexpected(String),
}

// ---------------------------------------------------------------------------
// PolicyError
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// McpError
// ---------------------------------------------------------------------------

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

// ===========================================================================
// Conversions (From traits)
// ===========================================================================

impl From<BackendError> for PolicyError {
    fn from(e: BackendError) -> Self {
        match e {
            BackendError::Auth(msg) => PolicyError::AccessDenied(msg),
            BackendError::Forbidden(msg) => PolicyError::AccessDenied(msg),
            BackendError::NotFound(msg) => PolicyError::Internal(msg),
            BackendError::Validation(msg) => PolicyError::Internal(msg),
            BackendError::Network(e) => PolicyError::Internal(e.to_string()),
            BackendError::Internal(msg) => PolicyError::Internal(msg),
            BackendError::Unexpected(msg) => PolicyError::Internal(msg),
        }
    }
}

impl From<BackendError> for McpError {
    fn from(e: BackendError) -> Self {
        match e {
            BackendError::Auth(msg) => McpError::Auth(msg),
            BackendError::Forbidden(msg) => McpError::Forbidden(msg),
            BackendError::NotFound(msg) => McpError::NotFound(msg),
            BackendError::Validation(msg) => McpError::Validation(msg),
            BackendError::Network(e) => McpError::Network(e.to_string()),
            BackendError::Internal(msg) => McpError::Internal(msg),
            BackendError::Unexpected(msg) => McpError::Internal(msg),
        }
    }
}

impl From<PolicyError> for McpError {
    fn from(e: PolicyError) -> Self {
        match e {
            PolicyError::AccessDenied(msg) => McpError::Forbidden(msg),
            PolicyError::BudgetExceeded(msg) => McpError::BudgetExceeded(msg),
            PolicyError::ConfirmationRejected(msg) => McpError::ConfirmationRejected(msg),
            PolicyError::ConfirmationTimeout(msg) => McpError::ConfirmationRejected(msg),
            PolicyError::MaxPendingConfirmations(msg) => McpError::BudgetExceeded(msg),
            PolicyError::Internal(msg) => McpError::Internal(msg),
        }
    }
}
```

### crates/mcp-trailbase-cli/src/main.rs
```rust
fn main() {
    println!("mcp-trailbase CLI");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_import_core_types() {
        let _mode = mcp_trailbase_core::AccessMode::ReadOnly;
        let _risk = mcp_trailbase_core::RiskLevel::Safe;
        let _caps = mcp_trailbase_core::Capabilities::empty();
        let _id = mcp_trailbase_core::RecordId("test".to_string());

        let _be = mcp_trailbase_core::BackendError::Auth("x".to_string());
        let _pe = mcp_trailbase_core::PolicyError::AccessDenied("x".to_string());
        let _me = mcp_trailbase_core::McpError::NotFound("x".to_string());

        let _int = mcp_trailbase_core::Intention::new("test").unwrap();

        let _rd = mcp_trailbase_core::RecordData::from(serde_json::json!({"k": "v"}));

        let _ti = mcp_trailbase_core::TableInfo::new("t", "table", true, 3);
    }
}
```

### TODO stub files (1 line each)
- `crates/mcp-trailbase-core/src/permissions.rs` → `// TODO: implémenté dans Story 2.1 / 3.1`
- `crates/mcp-trailbase-core/src/backend.rs` → `// TODO: implémenté dans Story 1.3`
- `crates/mcp-trailbase-core/src/auth.rs` → `// TODO: implémenté dans Story 1.6`
- `crates/mcp-trailbase-core/src/schema.rs` → `// TODO: implémenté dans Story 2.2`
- `crates/mcp-trailbase-core/src/records.rs` → `// TODO: implémenté dans Story 2.6`
- `crates/mcp-trailbase-core/src/migrations.rs` → `// TODO: implémenté dans Story 3.6`
- `crates/mcp-trailbase-core/src/endpoints.rs` → `// TODO: implémenté dans Story 3.5`
- `crates/mcp-trailbase-core/src/instance.rs` → `// TODO: implémenté dans Story 2.3`
- `crates/mcp-trailbase-core/src/mcp.rs` → `// TODO: implémenté dans Story 1.7`

## Output format

Produce a Markdown findings list. Each finding should have:
- **Severity:** Critical / Major / Minor / Nitpick
- **Title:** One-line descriptive title
- **Evidence:** Which file + line(s) + exact code
- **Issue description:** What's wrong and why
- **Suggestion:** How to fix it

---

## Findings

### Finding 1 — Major
- **Title:** `RecordId(String)` has a pub field allowing direct construction of empty IDs
- **Evidence:** `crates/mcp-trailbase-core/src/domain.rs`, `RecordId` definition:
  ```rust
  pub struct RecordId(pub String);
  ```
  The field is `pub`, meaning callers can write `RecordId("".to_string())` to create an empty record ID with no validation. There is no constructor that enforces non-emptiness — the newtype exists purely for type safety but provides zero invariant enforcement.
- **Issue:** Any code path that constructs `RecordId` directly bypasses the domain invariant. An empty string record ID will propagate to database queries and likely cause silent failures or confusing error messages downstream. The whole point of a newtype is to encode invariants.
- **Suggestion:** Make the inner field `pub(crate)` or private, and provide a `RecordId::new(id: impl Into<String>) -> Result<Self, ParseRecordIdError>` constructor that validates non-emptiness. The test in main.rs already constructs `RecordId("test".to_string())` directly — that would need to use the constructor too.

### Finding 2 — Major
- **Title:** `Intention::new` has a 500-char limit but no lower bound on non-whitespace content
- **Evidence:** `crates/mcp-trailbase-core/src/domain.rs`, `Intention::new`:
  ```rust
  pub fn new(s: &str) -> Result<Self, ParseIntentionError> {
      let trimmed = s.trim();
      if trimmed.is_empty() || trimmed.len() > 500 {
          return Err(ParseIntentionError { ... });
      }
      Ok(Intention(trimmed.to_string()))
  }
  ```
  A string consisting of 500 characters of whitespace gets trimmed to empty and rejected, but a string with 1 non-space character and 499 spaces passes validation. Also, non-whitespace-only valid strings can be up to 500 *bytes* — but unicode characters can be multiple bytes, so a 500-byte string could be as few as ~125 multi-byte chars. Mixing byte-length and character-length semantics is confusing.
- **Issue:** The 500-char limit works on `.len()` which is bytes in Rust, not characters. A valid intention could be 500 bytes of padding with one meaningful character. The limit should be documented as bytes (if intentional) or changed to `.chars().count()`. Also, trimming to empty after whitespace-stripping means "   " is 3 bytes → passes the len check → gets trimmed to empty → silently OK (since trimmed.is_empty() catches it). But "  x  " (499 spaces + 1 char = 500 bytes) passes both checks with near-zero content. That's a very weak filter.
- **Suggestion:** Clarify whether the 500 limit is bytes or characters. Consider enforcing a minimum meaningful content ratio. At minimum, document that the limit is byte-length, not character count. Consider using `.chars().count()` for a user-facing character limit.

### Finding 3 — Major
- **Title:** `BackendError::Network` uses `#[source]` but display format uses `{0}` which loses the source chain
- **Evidence:** `crates/mcp-trailbase-core/src/error.rs`:
  ```rust
  #[error("Network error: {0}")]
  Network(#[source] Box<dyn std::error::Error + Send + Sync>),
  ```
  The `#[source]` attribute correctly annotates the field for `Error::source()`, but the `#[error("...")]` format string uses `{0}` which calls `Display` on the inner error. The inner error's `Display` typically shows only the top-level message, not the full source chain. A user seeing "Network error: connection refused" has no way to know whether there's a deeper cause (e.g. TLS handshake failure underlying the connection refusal).
- **Issue:** When chaining errors, `Display` on the outer error should ideally surface the full chain, or at minimum the pattern should be consistent. Currently `BackendError::Network` shows only the top-level inner error message via `{0}`, while the `From<BackendError> for PolicyError` conversion calls `e.to_string()` on the Network variant, which further loses the typed source chain.
- **Suggestion:** Consider using `{0}` for display but document that callers should use `Error::source()` to traverse the chain. Alternatively, use a format like `"Network error: {0}"` and ensure the inner error's Display is descriptive enough. This is acceptable for now but worth tracking.

### Finding 4 — Minor
- **Title:** `RecordData` exposes the inner `serde_json::Value` as `pub`
- **Evidence:** `crates/mcp-trailbase-core/src/domain.rs`:
  ```rust
  pub struct RecordData(pub serde_json::Value);
  ```
  The inner value is fully public, so consumers can mutate or replace the JSON data arbitrarily. Combined with `From<serde_json::Value>`, the newtype offers no encapsulation — it's just a type alias with extra keystrokes.
- **Issue:** If future stories need to enforce schema validation, indexing costs, or serialization format constraints on `RecordData`, the pub field makes it impossible to add invariants without a breaking change. The newtype should have been opaque with accessors.
- **Suggestion:** Change inner field to `pub(crate)` if crate-internal access is needed, or private with public accessors (`as_ref()`, `into_inner()`). The `From<serde_json::Value>` impl can remain as the primary construction path.

### Finding 5 — Minor
- **Title:** `Capabilities` allows silent construction with empty capability names
- **Evidence:** `crates/mcp-trailbase-core/src/domain.rs`:
  ```rust
  pub struct Capabilities {
      pub read: Vec<String>,
      pub write: Vec<String>,
      pub migrate: Vec<String>,
      pub endpoints: Vec<String>,
      pub auth: Vec<String>,
      pub prompts: Vec<String>,
  }
  ```
  All fields are `pub Vec<String>` — nothing prevents inserting empty strings (`""`), strings with whitespace-only, or duplicate entries. There's no enforcement of any capability naming convention.
- **Issue:** Downstream code that iterates capabilities will have to handle degenerate cases (empty strings, duplicates). This shifts the burden of validation to every consumer.
- **Suggestion:** Either document that capabilities are expected to be non-empty valid identifiers, or provide a constructor that filters/validates entries. For a v1 scaffold this is acceptable but should be annotated.

### Finding 6 — Minor
- **Title:** `BackendError::Network` varies from other error variants in how it carries data
- **Evidence:** `crates/mcp-trailbase-core/src/error.rs`:
  ```rust
  #[error("Network error: {0}")]
  Network(#[source] Box<dyn std::error::Error + Send + Sync>),

  // vs all other variants:
  #[error("Not found: {0}")]
  NotFound(String),
  ```
  The `Network` variant is the only one using a trait-object box instead of a `String`. This inconsistency forces consumers to pattern-match differently for Network vs all other variants when extracting diagnostic information.
- **Issue:** Where every other variant yields a `&str` through Display, `Network` yields a `Box<dyn Error>`. Consumers that want to log or display the error context must handle this variant specially. The `From<BackendError> for PolicyError` mapping calls `e.to_string()` on Network, which discards the typed source — meaning the chain is immediately lost when translating between error layers. Simultaneously, `From<BackendError> for McpError` also calls `e.to_string()`. So the only benefit of the boxed source (preserving the error chain) is immediately destroyed by both conversion impls.
- **Suggestion:** Either keep the boxed source AND preserve it through conversions (e.g. `PolicyError::Internal(Box<dyn Error>)` ), or simplify to `Network(String)` like all other variants. Half-measures just add complexity without benefit.

### Finding 7 — Minor
- **Title:** `PolicyError::ConfirmationTimeout` maps to `McpError::ConfirmationRejected`, losing semantic distinction
- **Evidence:** `crates/mcp-trailbase-core/src/error.rs`, `From<PolicyError> for McpError`:
  ```rust
  PolicyError::ConfirmationTimeout(msg) => McpError::ConfirmationRejected(msg),
  ```
  A timeout and a rejection are semantically distinct events (the user didn't actively reject — they just didn't respond). Collapsing them into the same MCP error variant loses diagnostic information.
- **Issue:** An MCP client that receives `ConfirmationRejected` after a timeout has no way to distinguish "user said no" from "user didn't respond in time". This matters for retry logic, UI feedback, and auditing.
- **Suggestion:** Add `McpError::ConfirmationTimeout(String)` variant, or at minimum prefix the message with "timeout: " in the format string so the distinction survives string-level inspection.

### Finding 8 — Minor
- **Title:** `From<BackendError> for PolicyError` aggressively folds errors into fewer categories
- **Evidence:** `crates/mcp-trailbase-core/src/error.rs`:
  ```rust
  BackendError::NotFound(msg) => PolicyError::Internal(msg),
  BackendError::Validation(msg) => PolicyError::Internal(msg),
  BackendError::Network(e) => PolicyError::Internal(e.to_string()),
  BackendError::Unexpected(msg) => PolicyError::Internal(msg),
  ```
  Four distinct BackendError variants (`NotFound`, `Validation`, `Network`, `Unexpected`) all collapse into `PolicyError::Internal`. The only thing a downstream handler knows is "something went wrong internally" — it can't tell whether a table was missing, input was bad, the network was down, or something truly unexpected happened.
- **Issue:** This is a significant loss of diagnostic granularity. If a policy check fails because the backend couldn't reach TrailBase, the error arrives at the MCP layer as "Internal policy error: network error during policy check" (a string) — the typed structure is gone.
- **Suggestion:** Consider expanding `PolicyError` with semantically meaningful variants (e.g. `PolicyError::BackendUnavailable`), or preserve the original BackendError as a source/context field on `PolicyError::Internal`.

### Finding 9 — Nitpick
- **Title:** `ParseAccessModeError.valid` is a `String` that duplicates the enum definition
- **Evidence:** `crates/mcp-trailbase-core/src/domain.rs`:
  ```rust
  pub struct ParseAccessModeError {
      pub provided: String,
      pub valid: String,
  }
  ```
  And in `FromStr`:
  ```rust
  _ => Err(ParseAccessModeError {
      provided: s.to_string(),
      valid: "read-only, builder, admin".to_string(),
  })
  ```
  The list of valid modes is hardcoded as a string literal. If someone adds a new variant to `AccessMode`, they must remember to update this literal too. There's no compile-time enforcement that they stay in sync.
- **Issue:** Maintenance hazard — adding `SuperAdmin` to `AccessMode` will compile fine but the error message will be wrong until someone independently updates the `valid` string.
- **Suggestion:** Derive the valid modes list dynamically from `AccessMode::all()`:
  ```rust
  valid: AccessMode::all().iter().map(|m| m.to_string()).collect::<Vec<_>>().join(", ")
  ```

### Finding 10 — Nitpick
- **Title:** `Intention` serializes as a plain string with no schema constraints
- **Evidence:** `crates/mcp-trailbase-core/src/domain.rs`:
  ```rust
  #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
  pub struct Intention(String);
  ```
  The `Serialize` and `Deserialize` derives use the default transparent serialization (a plain string). This means deserialization bypasses the `Intention::new` constructor entirely — you can deserialize an empty string or a 100KB string directly from JSON without any validation.
- **Issue:** The validation in `Intention::new` (non-empty, ≤500 bytes) is trivially bypassed via serde deserialization. Any JSON payload can inject an `Intention` that violates the domain invariants.
- **Suggestion:** Implement a custom `Deserialize` that calls `Intention::new`, or use `#[serde(try_from = "String")]` to enforce invariants during deserialization.

### Finding 11 — Nitpick
- **Title:** TODO stubs use French in some files, English in others
- **Evidence:** Module stub files:
  ```rust
  // permissions.rs: "TODO: implémenté dans Story 2.1 / 3.1"
  // backend.rs:    "TODO: implémenté dans Story 1.3"
  // auth.rs:       "TODO: implémenté dans Story 1.6"
  ```
  French-language TODOs in a codebase where the code itself (enum names, struct names, method names, error messages) is entirely in English.
- **Issue:** Minor consistency issue. Future developers who don't read French won't know which story a TODO belongs to. The sprint status file uses English (`sprint-status.yaml`).
- **Suggestion:** Standardize on English for all TODO comments: `// TODO: implemented in Story 1.3`.

### Finding 12 — Nitpick
- **Title:** `McpError` has a `RateLimited` variant but `BackendError` and `PolicyError` do not
- **Evidence:** `crates/mcp-trailbase-core/src/error.rs`:
  ```rust
  // McpError — has RateLimited:
  #[error("Rate limited: {0}")]
  RateLimited(String),

  // BackendError — no rate-limit variant
  // PolicyError — no rate-limit variant
  ```
  The MCP layer can signal rate-limiting to the client, but there's no way for the backend or policy layers to generate a rate-limit error that maps to it. Either the rate-limit signal originates from the backend (in which case BackendError needs a variant) or it's generated synthetically (in which case McpError::RateLimited will never be produced through any From conversion).
- **Issue:** `McpError::RateLimited` is either dead code (if no path produces it) or incomplete (if the backend needs to signal it but can't).
- **Suggestion:** Either add `BackendError::RateLimited` or `PolicyError::RateLimited` so the variant is reachable through the conversion chain, or document that `RateLimited` is reserved for future use.

### Finding 13 — Nitpick
- **Title:** `Cargo.lock` is checked in (expected Rust project pattern but potentially problematic)
- **Evidence:** `.gitignore` does NOT include `Cargo.lock` (it's listed under the Rust section with `+/target` etc., but `Cargo.lock` is explicitly **included** via the negated `!Cargo.lock`... actually no, the `.gitignore` has `+Cargo.lock` which means it's NOT ignored — it's tracked). Wait — looking at the diff: `.gitignore` lists `+Cargo.lock` as a line, which in `.gitignore` format means a literal filename pattern (not a negation). Actually no: in gitignore format, a line like `Cargo.lock` ignores it. `+Cargo.lock` in a diff context means "added line". So the added line is `Cargo.lock`. In gitignore, `Cargo.lock` on its own would mean "ignore Cargo.lock".
  
  Wait, let me re-read. The diff format shows `+` prefix for additions. The added lines include:
  ```
  +Rust
  +/target
  +**/*.rs.bk
  +Cargo.lock
  ```
  
  So `Cargo.lock` is being IGNORED by gitignore. For a library crate this makes sense, but for a binary/CLI tool, `Cargo.lock` should typically be tracked to ensure reproducible builds.
- **Issue:** For a workspace producing a binary (`mcp-trailbase-cli`), the `Cargo.lock` should usually be committed for reproducible builds. The `.gitignore` explicitly ignores it. This means different checkouts may get different dependency resolutions.
- **Suggestion:** If this crate produces a binary, remove `Cargo.lock` from `.gitignore` and commit it. If it's purely a library, keeping it ignored is fine but the workspace structure suggests a bin crate.

### Finding 14 — Nitpick
- **Title:** `reqwest` dependency is listed in `mcp-trailbase-core` but the domain types that must NOT import it (per architectural intent) share a crate with code that will use it
- **Evidence:** `crates/mcp-trailbase-core/Cargo.toml`:
  ```toml
  reqwest = { version = "0.13.4", features = ["rustls"], default-features = false }
  ```
  The `domain.rs` module does NOT import `reqwest` (correct), and the `error.rs` module only imports `thiserror`. However, `reqwest` is a dependency of the same crate. There's no module-level isolation preventing accidental import — any future developer editing `domain.rs` could accidentally add a `use reqwest` and nothing would stop them at the crate level.
- **Issue:** The architectural intent ("domain types must not import reqwest") is enforced only by convention and code review, not by the module system. A separate crate for domain types would enforce this at compile time. The current setup is a smell for future regressions.
- **Suggestion:** Acceptable for a scaffold, but consider extracting domain types into a separate `mcp-trailbase-domain` crate in a future refactor if this becomes a problem.

---

## Summary

| Severity | Count |
|---|---|
| Critical | 0 |
| Major | 3 |
| Minor | 5 |
| Nitpick | 6 |
| **Total** | **14** |

**Top issues to address before proceeding:**
1. **Major** — `RecordId(pub String)` allows empty ID construction, defeating the newtype
2. **Major** — `Intention::new` uses byte-length instead of character-count for the 500 limit, with weak content filtering
3. **Major** — `BackendError::Network`'s boxed source is immediately discarded by both `From` conversions, making it pointless
4. **Minor** — `Intention` serde deserialization bypasses constructor validation
5. **Minor** — `PolicyError::ConfirmationTimeout` collapses into `ConfirmationRejected` losing semantic distinction
