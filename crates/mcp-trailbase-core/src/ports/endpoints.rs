use async_trait::async_trait;
use serde_json::Value;

use crate::error::BackendError;

/// Port pour l'appel aux endpoints custom TrailBase.
#[async_trait]
pub trait EndpointRepository: Send + Sync {
    /// Appelle un endpoint custom.
    /// Retourne la réponse de l'endpoint.
    async fn call(
        &self,
        name: &str,
        payload: Option<Value>,
        token: Option<&str>,
    ) -> Result<Value, BackendError>;
}
