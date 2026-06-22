use async_trait::async_trait;
use serde_json::Value;

use crate::error::BackendError;

/// Port pour les métadonnées de l'instance TrailBase.
#[async_trait]
pub trait InstanceRepository: Send + Sync {
    /// Récupère les métadonnées de l'instance.
    /// Retourne version, status, capabilities, etc.
    async fn get_instance(&self, token: Option<&str>) -> Result<Value, BackendError>;
}
