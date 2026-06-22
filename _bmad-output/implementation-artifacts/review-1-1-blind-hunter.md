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
