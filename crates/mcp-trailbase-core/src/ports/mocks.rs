//! Mocks pour les 5 repository traits — utilisables dans les tests
//! des couches supérieures sans dépendre de TrailBase ni HTTP.
//!
//! Chaque mock expose :
//! - Des compteurs atomiques `*_call_count` par méthode
//! - Une valeur `*_result` configurable via Mutex
//! - Les derniers paramètres reçus (pour assertions dans les tests)
//!
//! # Notes
//!
//! - Le mot de passe n'est PAS capturé dans `MockAuthRepository` (sécurité).
//!   Les tests qui doivent vérifier la propagation du mot de passe doivent
//!   utiliser l'implémentation réelle ou un mock manuel.
//! - Les champs `last_*` sont partagés entre méthodes (ex: `last_table` est
//!   utilisé par get/list/create/update). Seul le dernier appel est conservé.
//!   Pour des assertions multi-appels, configurez `*_result` avec un compteur
//!   interne ou utilisez un mock dédié.
//! - `Some(Value::Null)` est normalisé à `None` dans les captures de paramètres
//!   pour éviter l'ambiguïté avec l'absence de paramètre.

use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::domain::TableInfo;
use crate::error::BackendError;
use super::{
    AuthRepository, EndpointRepository, InstanceRepository, RecordRepository,
    SchemaRepository,
};

// ---------------------------------------------------------------------------
// MockAuthRepository
// ---------------------------------------------------------------------------

/// Mock pour [`AuthRepository`].
///
/// Note de sécurité : le mot de passe n'est pas stocké dans ce mock.
/// Utilisez `login_result` pour configurer la réponse, mais la vérification
/// du mot de passe passé doit être faite dans un test d'intégration.
pub struct MockAuthRepository {
    pub login_call_count: AtomicUsize,
    pub refresh_call_count: AtomicUsize,
    pub logout_call_count: AtomicUsize,
    pub last_email: Mutex<Option<String>>,
    pub last_refresh_token: Mutex<Option<String>>,
    pub last_logout_token: Mutex<Option<String>>,
    pub login_result: Mutex<Result<Value, BackendError>>,
    pub refresh_result: Mutex<Result<Value, BackendError>>,
    pub logout_result: Mutex<Result<(), BackendError>>,
}

impl MockAuthRepository {
    pub fn new() -> Self {
        MockAuthRepository {
            login_call_count: AtomicUsize::new(0),
            refresh_call_count: AtomicUsize::new(0),
            logout_call_count: AtomicUsize::new(0),
            last_email: Mutex::new(None),
            last_refresh_token: Mutex::new(None),
            last_logout_token: Mutex::new(None),
            login_result: Mutex::new(Ok(json!({
                "token": "mock-auth-token",
                "refresh_token": "mock-refresh-token",
                "csrf_token": "mock-csrf-token",
                "expires_in": 3600
            }))),
            refresh_result: Mutex::new(Ok(json!({
                "token": "mock-refreshed-token",
                "refresh_token": "mock-new-refresh-token",
                "expires_in": 3600
            }))),
            logout_result: Mutex::new(Ok(())),
        }
    }
}

#[async_trait]
impl AuthRepository for MockAuthRepository {
    async fn login(&self, email: &str, _password: &str) -> Result<Value, BackendError> {
        self.login_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_email.lock().unwrap_or_else(|e| e.into_inner()) = Some(email.to_string());
        self.login_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    async fn refresh_session(&self, refresh_token: &str) -> Result<Value, BackendError> {
        self.refresh_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_refresh_token.lock().unwrap_or_else(|e| e.into_inner()) = Some(refresh_token.to_string());
        self.refresh_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    async fn logout(&self, token: &str) -> Result<(), BackendError> {
        self.logout_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_logout_token.lock().unwrap_or_else(|e| e.into_inner()) = Some(token.to_string());
        self.logout_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

// ---------------------------------------------------------------------------
// MockInstanceRepository
// ---------------------------------------------------------------------------

/// Mock pour [`InstanceRepository`].
pub struct MockInstanceRepository {
    pub get_instance_call_count: AtomicUsize,
    pub last_token: Mutex<Option<String>>,
    pub get_instance_result: Mutex<Result<Value, BackendError>>,
}

impl MockInstanceRepository {
    pub fn new() -> Self {
        MockInstanceRepository {
            get_instance_call_count: AtomicUsize::new(0),
            last_token: Mutex::new(None),
            get_instance_result: Mutex::new(Ok(json!({
                "version": "mock-0.1.0",
                "status": "running",
                "name": "mock-instance",
                "capabilities": ["read", "write"],
                "mode": "read-only"
            }))),
        }
    }
}

#[async_trait]
impl InstanceRepository for MockInstanceRepository {
    async fn get_instance(&self, token: Option<&str>) -> Result<Value, BackendError> {
        self.get_instance_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.get_instance_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

// ---------------------------------------------------------------------------
// MockSchemaRepository
// ---------------------------------------------------------------------------

/// Mock pour [`SchemaRepository`].
pub struct MockSchemaRepository {
    pub list_tables_call_count: AtomicUsize,
    pub get_table_call_count: AtomicUsize,
    pub last_table_name: Mutex<Option<String>>,
    pub last_token: Mutex<Option<String>>,
    pub list_tables_result: Mutex<Result<Vec<TableInfo>, BackendError>>,
    pub get_table_result: Mutex<Result<Value, BackendError>>,
}

/// TableInfo par défaut pour les tests.
fn default_table_infos() -> Vec<TableInfo> {
    vec![
        TableInfo::new("users", "table", true, 5),
        TableInfo::new("products", "table", true, 8),
        TableInfo::new("audit_log", "view", false, 3),
    ]
}

impl MockSchemaRepository {
    pub fn new() -> Self {
        MockSchemaRepository {
            list_tables_call_count: AtomicUsize::new(0),
            get_table_call_count: AtomicUsize::new(0),
            last_table_name: Mutex::new(None),
            last_token: Mutex::new(None),
            list_tables_result: Mutex::new(Ok(default_table_infos())),
            // Par défaut, retourne NotFound pour éviter un comportement
            // silencieux où la table "users" est toujours retournée.
            // Les tests configurent get_table_result explicitement.
            get_table_result: Mutex::new(
                Err(BackendError::NotFound("table not found in mock".into())),
            ),
        }
    }
}

#[async_trait]
impl SchemaRepository for MockSchemaRepository {
    async fn list_tables(&self, token: Option<&str>) -> Result<Vec<TableInfo>, BackendError> {
        self.list_tables_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.list_tables_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    async fn get_table(&self, name: &str, token: Option<&str>) -> Result<Value, BackendError> {
        self.get_table_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_table_name.lock().unwrap_or_else(|e| e.into_inner()) = Some(name.to_string());
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.get_table_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

// ---------------------------------------------------------------------------
// MockRecordRepository
// ---------------------------------------------------------------------------

/// Mock pour [`RecordRepository`].
///
/// # Champs partagés
/// Les champs `last_table`, `last_id`, `last_data` sont partagés entre
/// les méthodes (get/list/create/update/delete). Seul le dernier appel
/// est conservé. Pour des assertions multi-appels, utilisez `*_result`
/// configurable ou un mock dédié.
pub struct MockRecordRepository {
    pub get_call_count: AtomicUsize,
    pub list_call_count: AtomicUsize,
    pub create_call_count: AtomicUsize,
    pub update_call_count: AtomicUsize,
    pub delete_call_count: AtomicUsize,
    pub last_table: Mutex<Option<String>>,
    pub last_id: Mutex<Option<String>>,
    pub last_filters: Mutex<Option<Value>>,
    pub last_data: Mutex<Option<Value>>,
    pub last_token: Mutex<Option<String>>,
    pub get_result: Mutex<Result<Value, BackendError>>,
    pub list_result: Mutex<Result<Value, BackendError>>,
    pub create_result: Mutex<Result<Value, BackendError>>,
    pub update_result: Mutex<Result<Value, BackendError>>,
    pub delete_result: Mutex<Result<(), BackendError>>,
}

impl MockRecordRepository {
    pub fn new() -> Self {
        MockRecordRepository {
            get_call_count: AtomicUsize::new(0),
            list_call_count: AtomicUsize::new(0),
            create_call_count: AtomicUsize::new(0),
            update_call_count: AtomicUsize::new(0),
            delete_call_count: AtomicUsize::new(0),
            last_table: Mutex::new(None),
            last_id: Mutex::new(None),
            last_filters: Mutex::new(None),
            last_data: Mutex::new(None),
            last_token: Mutex::new(None),
            get_result: Mutex::new(Ok(json!({
                "id": "mock-id-123",
                "email": "test@example.com",
                "name": "Test User",
                "created_at": "2026-01-01T00:00:00Z"
            }))),
            list_result: Mutex::new(Ok(json!({
                "records": [
                    {"id": "1", "name": "Item 1"},
                    {"id": "2", "name": "Item 2"}
                ],
                "total": 2,
                "offset": 0,
                "limit": 100
            }))),
            create_result: Mutex::new(Ok(json!({
                "id": "mock-new-id-456",
                "email": "new@example.com",
                "name": "New User",
                "created_at": "2026-06-22T00:00:00Z"
            }))),
            update_result: Mutex::new(Ok(json!({
                "id": "mock-id-123",
                "email": "updated@example.com",
                "name": "Updated User",
                "updated_at": "2026-06-22T00:00:00Z"
            }))),
            delete_result: Mutex::new(Ok(())),
        }
    }
}

#[async_trait]
impl RecordRepository for MockRecordRepository {
    async fn get(
        &self,
        table: &str,
        id: &str,
        token: Option<&str>,
    ) -> Result<Value, BackendError> {
        self.get_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_table.lock().unwrap_or_else(|e| e.into_inner()) = Some(table.to_string());
        *self.last_id.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.to_string());
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.get_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    async fn list(
        &self,
        table: &str,
        filters: Option<Value>,
        token: Option<&str>,
    ) -> Result<Value, BackendError> {
        self.list_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_table.lock().unwrap_or_else(|e| e.into_inner()) = Some(table.to_string());
        // Normaliser Some(Value::Null) en None
        *self.last_filters.lock().unwrap_or_else(|e| e.into_inner()) = filters.filter(|v| !v.is_null());
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.list_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    async fn create(
        &self,
        table: &str,
        data: Value,
        token: Option<&str>,
    ) -> Result<Value, BackendError> {
        self.create_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_table.lock().unwrap_or_else(|e| e.into_inner()) = Some(table.to_string());
        *self.last_data.lock().unwrap_or_else(|e| e.into_inner()) = Some(data);
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.create_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    async fn update(
        &self,
        table: &str,
        id: &str,
        data: Value,
        token: Option<&str>,
    ) -> Result<Value, BackendError> {
        self.update_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_table.lock().unwrap_or_else(|e| e.into_inner()) = Some(table.to_string());
        *self.last_id.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.to_string());
        *self.last_data.lock().unwrap_or_else(|e| e.into_inner()) = Some(data);
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.update_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    async fn delete(
        &self,
        table: &str,
        id: &str,
        token: Option<&str>,
    ) -> Result<(), BackendError> {
        self.delete_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_table.lock().unwrap_or_else(|e| e.into_inner()) = Some(table.to_string());
        *self.last_id.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.to_string());
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.delete_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

// ---------------------------------------------------------------------------
// MockEndpointRepository
// ---------------------------------------------------------------------------

/// Mock pour [`EndpointRepository`].
pub struct MockEndpointRepository {
    pub call_call_count: AtomicUsize,
    pub last_endpoint_name: Mutex<Option<String>>,
    pub last_payload: Mutex<Option<Value>>,
    pub last_token: Mutex<Option<String>>,
    pub call_result: Mutex<Result<Value, BackendError>>,
}

impl MockEndpointRepository {
    pub fn new() -> Self {
        MockEndpointRepository {
            call_call_count: AtomicUsize::new(0),
            last_endpoint_name: Mutex::new(None),
            last_payload: Mutex::new(None),
            last_token: Mutex::new(None),
            call_result: Mutex::new(Ok(json!({
                "result": "ok",
                "data": {"message": "mock endpoint response"},
                "duration_ms": 42
            }))),
        }
    }
}

#[async_trait]
impl EndpointRepository for MockEndpointRepository {
    async fn call(
        &self,
        name: &str,
        payload: Option<Value>,
        token: Option<&str>,
    ) -> Result<Value, BackendError> {
        self.call_call_count.fetch_add(1, Ordering::Relaxed);
        *self.last_endpoint_name.lock().unwrap_or_else(|e| e.into_inner()) = Some(name.to_string());
        // Normaliser Some(Value::Null) en None
        *self.last_payload.lock().unwrap_or_else(|e| e.into_inner()) = payload.filter(|v| !v.is_null());
        *self.last_token.lock().unwrap_or_else(|e| e.into_inner()) = token.map(|s| s.to_string());
        self.call_result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // --- AuthRepository mock tests ---

    #[tokio::test]
    async fn test_mock_auth_login_returns_tokens() {
        let mock = MockAuthRepository::new();
        let result = mock.login("alice@example.com", "secret").await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["token"], "mock-auth-token");
        assert_eq!(val["refresh_token"], "mock-refresh-token");
    }

    #[tokio::test]
    async fn test_mock_auth_login_increments_call_count() {
        let mock = MockAuthRepository::new();
        let _ = mock.login("a@b.com", "pwd").await;
        assert_eq!(mock.login_call_count.load(Ordering::Relaxed), 1);
        let _ = mock.login("c@d.com", "pwd2").await;
        assert_eq!(mock.login_call_count.load(Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn test_mock_auth_login_stores_last_email() {
        let mock = MockAuthRepository::new();
        let _ = mock.login("alice@example.com", "s3cret").await;
        assert_eq!(
            mock.last_email.lock().unwrap_or_else(|e| e.into_inner()).as_deref(),
            Some("alice@example.com")
        );
    }

    #[tokio::test]
    async fn test_mock_auth_logout_returns_ok() {
        let mock = MockAuthRepository::new();
        let result = mock.logout("some-token").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_auth_login_error() {
        let mock = MockAuthRepository::new();
        *mock.login_result.lock().unwrap_or_else(|e| e.into_inner()) =
            Err(BackendError::Auth("invalid credentials".into()));
        let result = mock.login("bad@user.com", "wrong").await;
        assert!(result.is_err());
        match result {
            Err(BackendError::Auth(msg)) => assert_eq!(msg, "invalid credentials"),
            _ => panic!("Expected Auth error"),
        }
    }

    #[tokio::test]
    async fn test_mock_auth_refresh_session_returns_tokens() {
        let mock = MockAuthRepository::new();
        let result = mock.refresh_session("old-refresh-token").await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap()["token"], "mock-refreshed-token");
        assert_eq!(mock.refresh_call_count.load(Ordering::Relaxed), 1);
        assert_eq!(
            mock.last_refresh_token.lock().unwrap_or_else(|e| e.into_inner()).as_deref(),
            Some("old-refresh-token")
        );
    }

    // --- InstanceRepository mock tests ---

    #[tokio::test]
    async fn test_mock_instance_get_returns_fixture() {
        let mock = MockInstanceRepository::new();
        let result = mock.get_instance(None).await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["version"], "mock-0.1.0");
        assert_eq!(val["status"], "running");
    }

    #[tokio::test]
    async fn test_mock_instance_call_count() {
        let mock = MockInstanceRepository::new();
        let _ = mock.get_instance(None).await;
        let _ = mock.get_instance(Some("token")).await;
        assert_eq!(mock.get_instance_call_count.load(Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn test_mock_instance_captures_token() {
        let mock = MockInstanceRepository::new();
        let _ = mock.get_instance(Some("my-token")).await;
        assert_eq!(
            mock.last_token.lock().unwrap_or_else(|e| e.into_inner()).as_deref(),
            Some("my-token")
        );
    }

    #[tokio::test]
    async fn test_mock_instance_error() {
        let mock = MockInstanceRepository::new();
        *mock.get_instance_result.lock().unwrap_or_else(|e| e.into_inner()) =
            Err(BackendError::Network("connection refused".into()));
        let result = mock.get_instance(None).await;
        assert!(result.is_err());
        match result {
            Err(BackendError::Network(msg)) => assert_eq!(msg, "connection refused"),
            _ => panic!("Expected Network error"),
        }
    }

    // --- SchemaRepository mock tests ---

    #[tokio::test]
    async fn test_mock_schema_list_tables_returns_table_infos() {
        let mock = MockSchemaRepository::new();
        let result = mock.list_tables(None).await;
        assert!(result.is_ok());
        let tables = result.unwrap();
        assert_eq!(tables.len(), 3);
        assert_eq!(tables[0].name, "users");
        assert_eq!(tables[2].table_type, "view");
    }

    #[tokio::test]
    async fn test_mock_schema_get_table_returns_detail() {
        let mock = MockSchemaRepository::new();
        let detail = json!({
            "name": "users",
            "table_type": "table",
            "record_api": true,
            "columns_count": 5,
            "columns": [
                {"name": "id", "type": "uuid", "primary_key": true},
                {"name": "email", "type": "text", "nullable": false}
            ]
        });
        *mock.get_table_result.lock().unwrap_or_else(|e| e.into_inner()) = Ok(detail.clone());
        let result = mock.get_table("users", None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap()["name"], "users");
    }

    #[tokio::test]
    async fn test_mock_schema_get_table_default_not_found() {
        let mock = MockSchemaRepository::new();
        let result = mock.get_table("nonexistent", None).await;
        assert!(result.is_err());
        match result {
            Err(BackendError::NotFound(_)) => {} // comportement par défaut attendu
            _ => panic!("Expected NotFound by default"),
        }
    }

    #[tokio::test]
    async fn test_mock_schema_get_table_not_found() {
        let mock = MockSchemaRepository::new();
        *mock.get_table_result.lock().unwrap_or_else(|e| e.into_inner()) =
            Err(BackendError::NotFound("table 'nonexistent' not found".into()));
        let result = mock.get_table("nonexistent", None).await;
        assert!(result.is_err());
        match result {
            Err(BackendError::NotFound(msg)) => assert_eq!(msg, "table 'nonexistent' not found"),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[tokio::test]
    async fn test_mock_schema_call_counts() {
        let mock = MockSchemaRepository::new();
        let _ = mock.list_tables(None).await;
        let _ = mock.get_table("a", None).await;
        let _ = mock.get_table("b", None).await;
        let _ = mock.list_tables(None).await;
        assert_eq!(mock.list_tables_call_count.load(Ordering::Relaxed), 2);
        assert_eq!(mock.get_table_call_count.load(Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn test_mock_schema_captures_token() {
        let mock = MockSchemaRepository::new();
        let _ = mock.get_table("users", Some("admin-token")).await;
        assert_eq!(
            mock.last_token.lock().unwrap_or_else(|e| e.into_inner()).as_deref(),
            Some("admin-token")
        );
    }

    // --- RecordRepository mock tests ---

    #[tokio::test]
    async fn test_mock_record_get_returns_record() {
        let mock = MockRecordRepository::new();
        let result = mock.get("users", "mock-id-123", None).await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["email"], "test@example.com");
        assert_eq!(val["name"], "Test User");
    }

    #[tokio::test]
    async fn test_mock_record_list_returns_records() {
        let mock = MockRecordRepository::new();
        let result = mock.list("users", None, None).await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let records = val["records"].as_array().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["name"], "Item 1");
    }

    #[tokio::test]
    async fn test_mock_record_create_returns_created() {
        let mock = MockRecordRepository::new();
        let data = json!({"email": "new@example.com", "name": "New User"});
        let result = mock.create("users", data, None).await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["id"], "mock-new-id-456");
        assert_eq!(val["email"], "new@example.com");
    }

    #[tokio::test]
    async fn test_mock_record_update_returns_updated() {
        let mock = MockRecordRepository::new();
        let data = json!({"name": "Updated User"});
        let result = mock.update("users", "mock-id-123", data, None).await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["name"], "Updated User");
    }

    #[tokio::test]
    async fn test_mock_record_delete_returns_ok() {
        let mock = MockRecordRepository::new();
        let result = mock.delete("users", "delete-me-123", None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_record_delete_call_count() {
        let mock = MockRecordRepository::new();
        let _ = mock.delete("t", "id-1", None).await;
        let _ = mock.delete("t", "id-2", None).await;
        assert_eq!(mock.delete_call_count.load(Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn test_mock_record_delete_error() {
        let mock = MockRecordRepository::new();
        *mock.delete_result.lock().unwrap_or_else(|e| e.into_inner()) =
            Err(BackendError::Internal("delete failed".into()));
        let result = mock.delete("t", "id-1", None).await;
        assert!(result.is_err());
        match result {
            Err(BackendError::Internal(msg)) => assert_eq!(msg, "delete failed"),
            _ => panic!("Expected Internal error"),
        }
    }

    #[tokio::test]
    async fn test_mock_record_not_found() {
        let mock = MockRecordRepository::new();
        *mock.get_result.lock().unwrap_or_else(|e| e.into_inner()) =
            Err(BackendError::NotFound("record not found".into()));
        let result = mock.get("users", "nonexistent-id", None).await;
        assert!(result.is_err());
        match result {
            Err(BackendError::NotFound(msg)) => assert_eq!(msg, "record not found"),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[tokio::test]
    async fn test_mock_record_call_counts() {
        let mock = MockRecordRepository::new();
        let _ = mock.get("t", "1", None).await;
        let _ = mock.list("t", None, None).await;
        let _ = mock.create("t", json!({}), None).await;
        let _ = mock.update("t", "1", json!({}), None).await;
        let _ = mock.delete("t", "1", None).await;
        assert_eq!(mock.get_call_count.load(Ordering::Relaxed), 1);
        assert_eq!(mock.list_call_count.load(Ordering::Relaxed), 1);
        assert_eq!(mock.create_call_count.load(Ordering::Relaxed), 1);
        assert_eq!(mock.update_call_count.load(Ordering::Relaxed), 1);
        assert_eq!(mock.delete_call_count.load(Ordering::Relaxed), 1);
    }

    #[tokio::test]
    async fn test_mock_record_captures_token() {
        let mock = MockRecordRepository::new();
        let _ = mock.get("t", "1", Some("my-token")).await;
        assert_eq!(
            mock.last_token.lock().unwrap_or_else(|e| e.into_inner()).as_deref(),
            Some("my-token")
        );
    }

    #[tokio::test]
    async fn test_mock_record_filters_null_normalized() {
        let mock = MockRecordRepository::new();
        let _ = mock.list("t", Some(Value::Null), None).await;
        // Some(Value::Null) doit être normalisé à None
        assert!(mock.last_filters.lock().unwrap_or_else(|e| e.into_inner()).is_none());
    }

    // --- EndpointRepository mock tests ---

    #[tokio::test]
    async fn test_mock_endpoint_call_returns_result() {
        let mock = MockEndpointRepository::new();
        let result = mock.call("my-endpoint", None, None).await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["result"], "ok");
        assert_eq!(val["data"]["message"], "mock endpoint response");
    }

    #[tokio::test]
    async fn test_mock_endpoint_call_count() {
        let mock = MockEndpointRepository::new();
        let _ = mock.call("ep1", None, None).await;
        let _ = mock.call("ep2", None, None).await;
        let _ = mock.call("ep3", None, None).await;
        assert_eq!(mock.call_call_count.load(Ordering::Relaxed), 3);
    }

    #[tokio::test]
    async fn test_mock_endpoint_error() {
        let mock = MockEndpointRepository::new();
        *mock.call_result.lock().unwrap_or_else(|e| e.into_inner()) =
            Err(BackendError::Internal("endpoint crashed".into()));
        let result = mock.call("crash", None, None).await;
        assert!(result.is_err());
        match result {
            Err(BackendError::Internal(msg)) => assert_eq!(msg, "endpoint crashed"),
            _ => panic!("Expected Internal error"),
        }
    }

    #[tokio::test]
    async fn test_mock_endpoint_captures_token() {
        let mock = MockEndpointRepository::new();
        let _ = mock.call("ep", None, Some("endpoint-token")).await;
        assert_eq!(
            mock.last_token.lock().unwrap_or_else(|e| e.into_inner()).as_deref(),
            Some("endpoint-token")
        );
    }

    #[tokio::test]
    async fn test_mock_endpoint_payload_null_normalized() {
        let mock = MockEndpointRepository::new();
        let _ = mock.call("ep", Some(Value::Null), None).await;
        assert!(mock.last_payload.lock().unwrap_or_else(|e| e.into_inner()).is_none());
    }

    // --- Trait bound tests ---

    /// Vérifie que tous les traits sont object-safe et peuvent être
    /// utilisés comme `dyn Trait` dans un Arc.
    #[test]
    fn test_traits_are_object_safe_and_send_sync() {
        fn check_auth(_: &dyn AuthRepository) {}
        fn check_instance(_: &dyn InstanceRepository) {}
        fn check_schema(_: &dyn SchemaRepository) {}
        fn check_record(_: &dyn RecordRepository) {}
        fn check_endpoint(_: &dyn EndpointRepository) {}

        fn check_send_sync<T: Send + Sync>(_: &T) {}

        let auth = MockAuthRepository::new();
        let instance = MockInstanceRepository::new();
        let schema = MockSchemaRepository::new();
        let record = MockRecordRepository::new();
        let endpoint = MockEndpointRepository::new();

        check_auth(&auth);
        check_instance(&instance);
        check_schema(&schema);
        check_record(&record);
        check_endpoint(&endpoint);

        check_send_sync(&auth);
        check_send_sync(&instance);
        check_send_sync(&schema);
        check_send_sync(&record);
        check_send_sync(&endpoint);
    }
}
