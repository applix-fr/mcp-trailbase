use async_trait::async_trait;
use serde_json::Value;

use crate::domain::TableInfo;
use crate::error::BackendError;

/// Port pour l'introspection du schéma TrailBase.
#[async_trait]
pub trait SchemaRepository: Send + Sync {
    /// Liste toutes les tables accessibles.
    async fn list_tables(&self, token: Option<&str>) -> Result<Vec<TableInfo>, BackendError>;

    /// Retourne le détail d'une table (colonnes, types, contraintes).
    async fn get_table(&self, name: &str, token: Option<&str>) -> Result<Value, BackendError>;
}
