pub mod config;
pub mod domain;
pub mod error;

// Réexports publics — les crates downstream (cli) peuvent importer
// les symboles essentiels depuis `mcp_trailbase_core::` directement.
pub use config::{Config, ConfigError};
pub use domain::{
    AccessMode, Capabilities, Intention, ParseAccessModeError, ParseIntentionError, RecordData,
    RecordId, RiskLevel, TableInfo,
};
pub use error::{BackendError, McpError, PolicyError};
pub mod permissions; // TODO: implémenté dans Story 2.1 / 3.1
pub mod backend; // TODO: implémenté dans Story 1.3
pub mod auth; // TODO: implémenté dans Story 1.6
pub mod schema; // TODO: implémenté dans Story 2.2
pub mod records; // TODO: implémenté dans Story 2.6
pub mod migrations; // TODO: implémenté dans Story 3.6
pub mod endpoints; // TODO: implémenté dans Story 3.5
pub mod instance; // TODO: implémenté dans Story 2.3
pub mod mcp; // TODO: implémenté dans Story 1.7
