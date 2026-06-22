pub mod config;
pub mod domain;
pub mod error;

// Réexports publics — les crates downstream (cli) peuvent importer
// les symboles essentiels depuis `mcp_trailbase_core::` directement.
pub use config::{Config, ConfigError};
pub use domain::{
    AccessMode, Capabilities, Intention, ParseAccessModeError, ParseIntentionError,
    ParseRecordIdError, ParseRiskLevelError, RecordData, RecordId, RiskLevel, TableInfo,
};
pub use error::{BackendError, McpError, PolicyError};

// Déclaration et réexport des ports (repository traits)
pub mod ports;
pub use ports::{
    AuthRepository, EndpointRepository, InstanceRepository, RecordRepository,
    SchemaRepository,
};

// AppContext (global shared state) + SessionContext (per-session state)
pub mod app;
pub use app::{AppContext, AuditEntry, AuditSink, BudgetState, CachedSchema, PendingAction, SessionContext, AccessPolicy};
pub mod permissions; // TODO: implemented in Story 2.1 (ReadOnlyPolicy) / 3.1 (BuilderPolicy, AdminPolicy)
pub mod backend;
pub mod auth; // TODO: implemented in Story 1.6 (login, refresh_session, logout)
pub mod schema; // TODO: implemented in Story 2.2 (schema TTL cache + introspection repository)
pub mod records; // TODO: implemented in Story 2.6 (get_record, list_records)
pub mod migrations; // TODO: implemented in Story 3.6 (propose_migration)
pub mod endpoints; // TODO: implemented in Story 3.5 (call_endpoint)
pub mod instance; // TODO: implemented in Story 2.3 (resource trailbase://instance)
pub mod mcp; // TODO: implemented in Story 1.7 (MCP server + stdio transport)
