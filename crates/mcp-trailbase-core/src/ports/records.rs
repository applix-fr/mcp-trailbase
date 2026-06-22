use async_trait::async_trait;
use serde_json::Value;

use crate::error::BackendError;

/// Port pour les opérations CRUD sur les enregistrements TrailBase.
#[async_trait]
pub trait RecordRepository: Send + Sync {
    /// Récupère un enregistrement par ID.
    async fn get(
        &self,
        table: &str,
        id: &str,
        token: Option<&str>,
    ) -> Result<Value, BackendError>;

    /// Liste les enregistrements avec filtres optionnels.
    /// `filters` peut être un objet JSON avec les critères de filtrage
    /// ou None pour lister sans filtre.
    async fn list(
        &self,
        table: &str,
        filters: Option<Value>,
        token: Option<&str>,
    ) -> Result<Value, BackendError>;

    /// Crée un nouvel enregistrement.
    async fn create(
        &self,
        table: &str,
        data: Value,
        token: Option<&str>,
    ) -> Result<Value, BackendError>;

    /// Met à jour un enregistrement existant.
    async fn update(
        &self,
        table: &str,
        id: &str,
        data: Value,
        token: Option<&str>,
    ) -> Result<Value, BackendError>;

    /// Supprime un enregistrement par ID.
    async fn delete(
        &self,
        table: &str,
        id: &str,
        token: Option<&str>,
    ) -> Result<(), BackendError>;
}
