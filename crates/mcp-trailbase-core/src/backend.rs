use reqwest::{Client, Method, StatusCode};
use serde_json::Value;
use std::time::Duration;
use url::Url;

// ---------------------------------------------------------------------------
// ClientConfig
// ---------------------------------------------------------------------------

/// Configuration du client HTTP TrailBase.
///
/// Extrait les champs pertinents de `Config` (Story 1.2) pour éviter
/// de dépendre de toute la structure de configuration.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    /// Timeout HTTP en secondes par requête (défaut: 30)
    pub http_timeout_secs: u64,

    /// Nombre de tentatives de retry (défaut: 3)
    pub retry_attempts: u32,

    /// Base du backoff exponentiel en ms (défaut: 1000 → 1s, 2s, 4s)
    pub retry_backoff_base_ms: u64,
}

impl Default for ClientConfig {
    fn default() -> Self {
        ClientConfig {
            http_timeout_secs: 30,
            retry_attempts: 3,
            retry_backoff_base_ms: 1000,
        }
    }
}

impl From<&crate::config::Config> for ClientConfig {
    fn from(config: &crate::config::Config) -> Self {
        ClientConfig {
            http_timeout_secs: config.http_timeout_secs.unwrap_or(30),
            retry_attempts: config.retry_attempts.unwrap_or(3),
            retry_backoff_base_ms: config.retry_backoff_base_ms.unwrap_or(1000),
        }
    }
}

// ---------------------------------------------------------------------------
// TrailBaseClient
// ---------------------------------------------------------------------------

/// Client HTTP **stateless** pour communiquer avec une instance TrailBase.
///
/// # Stateless
/// Ce client ne stocke **aucun token** — l'authentification est fournie
/// à chaque appel via le paramètre `token`. Voir `SessionContext` (Story 1.5).
///
/// # Retry
/// Les erreurs réseau (timeout, connection refused) et les réponses 5xx
/// sont automatiquement retryées avec backoff exponentiel.
/// Les erreurs 4xx ne sont **pas** retryées.
#[derive(Debug, Clone)]
pub struct TrailBaseClient {
    /// URL de base de l'instance TrailBase (ex: http://localhost:4000)
    base_url: Url,

    /// Client HTTP partagé (connection pool + timeouts)
    client: Client,

    /// Nombre de tentatives de retry (défaut: 3)
    retry_attempts: u32,

    /// Base du backoff exponentiel en ms (défaut: 1000)
    retry_backoff_ms: u64,
}

impl TrailBaseClient {
    /// Crée un nouveau client TrailBase.
    ///
    /// # URL validation
    /// - `http://localhost:*`, `http://127.0.0.1:*`, `http://[::1]:*` → acceptés
    /// - `http://` pour toute autre adresse → erreur
    /// - `https://` pour n'importe quelle adresse → accepté
    /// - URL syntaxiquement invalide → `BackendError::Validation`
    pub fn new(base_url: &str, config: &ClientConfig) -> Result<Self, crate::error::BackendError> {
        let parsed = Url::parse(base_url).map_err(|e| {
            crate::error::BackendError::Validation(format!("Invalid URL '{base_url}': {e}"))
        })?;

        // Vérifier : localhost/127.0.0.1/::1 acceptés en http, https requis ailleurs
        let host = parsed.host_str().unwrap_or("");
        let is_local = host == "localhost"
            || host == "127.0.0.1"
            || matches!(parsed.host(), Some(url::Host::Ipv6(ip)) if ip.is_loopback())
            || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        if !is_local && parsed.scheme() != "https" {
            return Err(crate::error::BackendError::Validation(format!(
                "HTTPS is required for non-local URLs (got '{base_url}')"
            )));
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(config.http_timeout_secs))
            .build()
            .map_err(|e| {
                crate::error::BackendError::Internal(format!("Failed to build HTTP client: {e}"))
            })?;

        Ok(TrailBaseClient {
            base_url: parsed,
            client,
            retry_attempts: config.retry_attempts,
            retry_backoff_ms: config.retry_backoff_base_ms,
        })
    }

    /// Crée un client à partir d'une URL et d'une `Config` résolue.
    pub fn from_config(base_url: &str, config: &crate::config::Config) -> Result<Self, crate::error::BackendError> {
        let client_config = ClientConfig::from(config);
        Self::new(base_url, &client_config)
    }

    /// Requête GET.
    pub async fn get(
        &self,
        path: &str,
        token: Option<&str>,
    ) -> Result<Value, crate::error::BackendError> {
        self.request(Method::GET, path, None, token).await
    }

    /// Requête POST avec body JSON.
    pub async fn post(
        &self,
        path: &str,
        body: Value,
        token: Option<&str>,
    ) -> Result<Value, crate::error::BackendError> {
        self.request(Method::POST, path, Some(body), token).await
    }
}

// ---------------------------------------------------------------------------
// Implémentation interne
// ---------------------------------------------------------------------------

impl TrailBaseClient {
    /// Exécute une requête HTTP avec retry sur erreurs réseau / 5xx.
    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        token: Option<&str>,
    ) -> Result<Value, crate::error::BackendError> {
        if path.starts_with("//") {
            return Err(crate::error::BackendError::Validation(format!(
                "Invalid URL path '{path}': path must not start with '//'"
            )));
        }
        let url = self.base_url.join(path).map_err(|e| {
            crate::error::BackendError::Internal(format!("Invalid URL path '{path}': {e}"))
        })?;

        let max_attempts = self.retry_attempts.max(1);

        for attempt in 1..=max_attempts {
            let mut req = self.client.request(method.clone(), url.clone());

            if let Some(t) = token.filter(|t| !t.is_empty()) {
                req = req.header("Authorization", format!("Bearer {t}"));
            }

            if let Some(ref b) = body {
                req = req.header("Content-Type", "application/json").json(b);
            }

            match req.send().await {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        return Self::parse_body(response).await;
                    }

                    // Extraire le body d'erreur avant de consommer la réponse
                    let body_text = Self::extract_error_body(response).await;
                    let error = Self::map_status(status, body_text);

                    if (status.is_server_error() || status.as_u16() == 429)
                        && attempt < max_attempts {
                        let delay_ms = self.backoff_delay(attempt).as_millis();
                        tracing::warn!(
                            "Request failed (attempt {attempt}/{max_attempts}), retrying in {delay_ms}ms: {error}",
                        );
                        tokio::time::sleep(self.backoff_delay(attempt)).await;
                        continue;
                    }

                    return Err(error);
                }
                Err(e) => {
                    if attempt < max_attempts {
                        let delay_ms = self.backoff_delay(attempt).as_millis();
                        tracing::warn!(
                            "Request failed (attempt {attempt}/{max_attempts}), retrying in {delay_ms}ms: {e}",
                        );
                        tokio::time::sleep(self.backoff_delay(attempt)).await;
                        continue;
                    }
                    let error_kind = if e.is_timeout() {
                        "timeout"
                    } else if e.is_connect() {
                        "connection refused"
                    } else if e.is_decode() {
                        "decode error"
                    } else {
                        "network error"
                    };
                    return Err(crate::error::BackendError::Network(format!(
                        "Request failed after {max_attempts} attempts ({error_kind}): {e}"
                    )));
                }
            }
        }

        Err(crate::error::BackendError::Internal(
            "unreachable retry state".into(),
        ))
    }

    /// Mappe un status code HTTP et un body text optionnel en BackendError.
    fn map_status(status: StatusCode, body_text: Option<String>) -> crate::error::BackendError {
        match status.as_u16() {
            401 => crate::error::BackendError::Auth(
                body_text.unwrap_or_else(|| "Authentication failed".into()),
            ),
            403 => crate::error::BackendError::Forbidden(
                body_text.unwrap_or_else(|| "Forbidden".into()),
            ),
            404 => crate::error::BackendError::NotFound(
                body_text.unwrap_or_else(|| "Not found".into()),
            ),
            400 | 409 | 422 => crate::error::BackendError::Validation(
                body_text.unwrap_or_else(|| format!("Validation error (HTTP {status})")),
            ),
            429 => crate::error::BackendError::Internal(
                body_text.unwrap_or_else(|| "Rate limited (HTTP 429)".into()),
            ),
            s if s >= 500 => crate::error::BackendError::Internal(
                body_text.unwrap_or_else(|| format!("Server error (HTTP {s})")),
            ),
            other => crate::error::BackendError::Internal(format!("Unexpected HTTP status: {other}")),
        }
    }

    /// Extrait le body text d'une réponse d'erreur si disponible et non-vide.
    /// Limité à 1KB pour éviter de charger des bodies énormes.
    async fn extract_error_body(response: reqwest::Response) -> Option<String> {
        let bytes = response.bytes().await.ok()?;
        if bytes.is_empty() {
            return None;
        }
        let text = String::from_utf8_lossy(&bytes);
        let truncated: String = text.chars().take(1024).collect();
        Some(truncated.to_string())
    }

    /// Parse le body d'une réponse de succès en JSON.
    /// Limite la lecture à 10 Mo pour éviter les OOM.
    const MAX_RESPONSE_BYTES: u64 = 10 * 1024 * 1024; // 10 MB

    async fn parse_body(response: reqwest::Response) -> Result<Value, crate::error::BackendError> {
        // Vérifier le Content-Length avant de lire le body
        if let Some(content_length) = response.content_length() {
            if content_length > Self::MAX_RESPONSE_BYTES {
                return Err(crate::error::BackendError::Internal(format!(
                    "Response body too large: {content_length} bytes (max: {})",
                    Self::MAX_RESPONSE_BYTES
                )));
            }
        }
        let bytes = response.bytes().await.map_err(|e| {
            crate::error::BackendError::Network(format!("Failed to read response body: {e}"))
        })?;

        // Gérer les réponses vides (204 No Content, etc.)
        if bytes.is_empty() {
            return Ok(Value::Null);
        }

        serde_json::from_slice(&bytes).map_err(|e| {
            crate::error::BackendError::Internal(format!(
                "Failed to parse response as JSON: {e}"
            ))
        })
    }

    /// Calcule le délai de backoff pour la i-ème tentative.
    /// `attempt` est 1-indexé : base × 2^(attempt-1).
    /// Le délai est plafonné à 60 secondes pour éviter les débordements.
    fn backoff_delay(&self, attempt: u32) -> Duration {
        let exponent = (attempt.saturating_sub(1)).min(63); // 0, 1, 2... max 63 pour éviter shift overflow
        let delay_ms = self
            .retry_backoff_ms
            .saturating_mul(1u64 << exponent)  // base * 2^exponent
            .min(60_000); // plafonné à 60s
        Duration::from_millis(delay_ms)
    }

    /// Retourne l'URL de base (utile pour les tests).
    #[cfg(test)]
    fn base_url(&self) -> &Url {
        &self.base_url
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::BackendError;
    use serde_json::json;
    use std::time::Duration;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    // -----------------------------------------------------------------------
    // URL validation (construction)
    // -----------------------------------------------------------------------

    #[test]
    fn test_new_localhost_http_ok() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("http://localhost:4000", &config);
        assert!(client.is_ok());
        assert_eq!(
            client.unwrap().base_url().as_str(),
            "http://localhost:4000/"
        );
    }

    #[test]
    fn test_new_127_0_0_1_http_ok() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("http://127.0.0.1:4000", &config);
        assert!(client.is_ok());
    }

    #[test]
    fn test_new_loopback_ipv6_http_ok() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("http://[::1]:4000", &config);
        assert!(client.is_ok());
    }

    #[test]
    fn test_new_non_local_http_rejected() {
        let config = ClientConfig::default();
        let err = TrailBaseClient::new("http://example.com", &config).unwrap_err();
        assert!(matches!(err, BackendError::Validation(_)));
        assert!(err.to_string().contains("HTTPS"));
    }

    #[test]
    fn test_new_https_anywhere_ok() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("https://example.com", &config);
        assert!(client.is_ok());
    }

    #[test]
    fn test_new_https_localhost_ok() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("https://localhost:4000", &config);
        assert!(client.is_ok());
    }

    #[test]
    fn test_new_invalid_url() {
        let config = ClientConfig::default();
        let err = TrailBaseClient::new("not a url", &config).unwrap_err();
        assert!(matches!(err, BackendError::Validation(_)));
    }

    #[test]
    fn test_new_empty_host() {
        let config = ClientConfig::default();
        let err = TrailBaseClient::new("http:///path", &config).unwrap_err();
        assert!(matches!(err, BackendError::Validation(_)));
    }

    // -----------------------------------------------------------------------
    // Backoff delay calculation
    // -----------------------------------------------------------------------

    #[test]
    fn test_backoff_delay_attempt_1() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("http://localhost:4000", &config).unwrap();
        assert_eq!(client.backoff_delay(1), Duration::from_millis(1000));
    }

    #[test]
    fn test_backoff_delay_attempt_2() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("http://localhost:4000", &config).unwrap();
        assert_eq!(client.backoff_delay(2), Duration::from_millis(2000));
    }

    #[test]
    fn test_backoff_delay_attempt_3() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("http://localhost:4000", &config).unwrap();
        assert_eq!(client.backoff_delay(3), Duration::from_millis(4000));
    }

    #[test]
    fn test_backoff_zero_attempt_handling() {
        let config = ClientConfig::default();
        let client = TrailBaseClient::new("http://localhost:4000", &config).unwrap();
        // attempt=0 → exponent = 0.saturating_sub(1) = 0 → base * 1 = 1000ms
        assert_eq!(client.backoff_delay(0), Duration::from_millis(1000));
    }

    #[test]
    fn test_backoff_uses_configured_base() {
        let config = ClientConfig {
            retry_backoff_base_ms: 500,
            ..ClientConfig::default()
        };
        let client = TrailBaseClient::new("http://localhost:4000", &config).unwrap();
        assert_eq!(client.backoff_delay(1), Duration::from_millis(500));
        assert_eq!(client.backoff_delay(2), Duration::from_millis(1000));
        assert_eq!(client.backoff_delay(3), Duration::from_millis(2000));
    }

    // -----------------------------------------------------------------------
    // Helpers
    // -----------------------------------------------------------------------

    #[test]
    fn test_client_config_default() {
        let cfg = ClientConfig::default();
        assert_eq!(cfg.http_timeout_secs, 30);
        assert_eq!(cfg.retry_attempts, 3);
        assert_eq!(cfg.retry_backoff_base_ms, 1000);
    }

    #[test]
    fn test_client_config_from_config() {
        use crate::config::Config;
        let full = Config {
            http_timeout_secs: Some(15),
            retry_attempts: Some(5),
            retry_backoff_base_ms: Some(2000),
            ..Config::default()
        };
        let cfg = ClientConfig::from(&full);
        assert_eq!(cfg.http_timeout_secs, 15);
        assert_eq!(cfg.retry_attempts, 5);
        assert_eq!(cfg.retry_backoff_base_ms, 2000);
    }

    #[test]
    fn test_client_config_from_config_defaults() {
        use crate::config::Config;
        let full = Config::default();
        let cfg = ClientConfig::from(&full);
        assert_eq!(cfg.http_timeout_secs, 30);
        assert_eq!(cfg.retry_attempts, 3);
        assert_eq!(cfg.retry_backoff_base_ms, 1000);
    }

    // -----------------------------------------------------------------------
    // Mapping HTTP → BackendError (via wiremock)
    // -----------------------------------------------------------------------

    #[tokio::test]
    async fn test_get_200_returns_json() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/test"))
            .respond_with(
                ResponseTemplate::new(200).set_body_string(r#"{"key": "value"}"#),
            )
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client =
            TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let result = client.get("/api/test", None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json!({"key": "value"}));
    }

    #[tokio::test]
    async fn test_get_200_empty_body() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/empty"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let result = client.get("/api/empty", None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Value::Null);
    }

    #[tokio::test]
    async fn test_get_401_returns_auth_error() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/secured"))
            .respond_with(ResponseTemplate::new(401).set_body_string("invalid token"))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/secured", Some("bad_token")).await.unwrap_err();
        assert!(matches!(err, BackendError::Auth(_)));
        assert!(err.to_string().contains("invalid token"));
    }

    #[tokio::test]
    async fn test_get_403_returns_forbidden() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/admin"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/admin", Some("token")).await.unwrap_err();
        assert!(matches!(err, BackendError::Forbidden(_)));
    }

    #[tokio::test]
    async fn test_get_404_returns_not_found() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/nonexistent"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/nonexistent", None).await.unwrap_err();
        assert!(matches!(err, BackendError::NotFound(_)));
    }

    #[tokio::test]
    async fn test_post_400_returns_validation() {
        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/data"))
            .respond_with(ResponseTemplate::new(400))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client
            .post("/api/data", json!({"bad": "input"}), None)
            .await
            .unwrap_err();
        assert!(matches!(err, BackendError::Validation(_)));
    }

    #[tokio::test]
    async fn test_post_409_returns_validation() {
        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/conflict"))
            .respond_with(ResponseTemplate::new(409))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client
            .post("/api/conflict", json!({"dup": "key"}), None)
            .await
            .unwrap_err();
        assert!(matches!(err, BackendError::Validation(_)));
    }

    #[tokio::test]
    async fn test_post_422_returns_validation() {
        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/validate"))
            .respond_with(ResponseTemplate::new(422))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client
            .post("/api/validate", json!({"bad": "type"}), None)
            .await
            .unwrap_err();
        assert!(matches!(err, BackendError::Validation(_)));
    }

    #[tokio::test]
    async fn test_get_500_returns_internal() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/error"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/error", None).await.unwrap_err();
        assert!(matches!(err, BackendError::Internal(_)));
    }

    #[tokio::test]
    async fn test_unexpected_status_code() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/teapot"))
            .respond_with(ResponseTemplate::new(418))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/teapot", None).await.unwrap_err();
        assert!(matches!(err, BackendError::Internal(_)));
        assert!(err.to_string().contains("418"));
    }

    // -----------------------------------------------------------------------
    // Authorization header
    // -----------------------------------------------------------------------

    #[tokio::test]
    async fn test_authorization_header_sent() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/secured"))
            .and(header("Authorization", "Bearer mytoken"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok": true}"#))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let result = client.get("/api/secured", Some("mytoken")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_no_authorization_when_token_none() {
        // Vérifie qu'un appel sans token ne plante pas
        // (l'absence du header Authorization ne peut pas être testée
        // directement avec wiremock 0.6, mais le test fonctionnel
        // dans test_token_is_not_stored couvre les deux cas)
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/public"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"public": true}"#))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let result = client.get("/api/public", None).await;
        assert!(result.is_ok());
    }

    // -----------------------------------------------------------------------
    // Retry
    // -----------------------------------------------------------------------

    #[tokio::test]
    async fn test_retry_client_reusable_after_failure() {
        // Vérifie que le client est réutilisable après une erreur
        let mock_server = MockServer::start().await;

        // Requête qui échoue
        Mock::given(method("GET"))
            .and(path("/api/broken"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        // Requête qui réussit après
        Mock::given(method("GET"))
            .and(path("/api/working"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok": true}"#))
            .mount(&mock_server)
            .await;

        let config = ClientConfig {
            retry_attempts: 1,
            retry_backoff_base_ms: 5,
            ..ClientConfig::default()
        };
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();

        // La première requête échoue (500)
        let err = client.get("/api/broken", None).await.unwrap_err();
        assert!(matches!(err, BackendError::Internal(_)));

        // La deuxième requête réussit — prouve que le client est réutilisable
        let result = client.get("/api/working", None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json!({"ok": true}));
    }

    #[tokio::test]
    async fn test_no_retry_on_401() {
        let mock_server = MockServer::start().await;

        // Un seul mock : 401. Pas de retry sur 4xx.
        Mock::given(method("GET"))
            .and(path("/api/protected"))
            .respond_with(
                ResponseTemplate::new(401).set_body_string("unauthorized"),
            )
            .expect(1)  // exactement 1 appel — prouve pas de retry
            .mount(&mock_server)
            .await;

        let config = ClientConfig {
            retry_attempts: 3,
            retry_backoff_base_ms: 10,
            ..ClientConfig::default()
        };
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/protected", Some("bad")).await.unwrap_err();
        assert!(matches!(err, BackendError::Auth(_)));
    }

    #[tokio::test]
    async fn test_no_retry_on_404() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/missing"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)  // exactement 1 appel — prouve pas de retry
            .mount(&mock_server)
            .await;

        let config = ClientConfig {
            retry_attempts: 3,
            retry_backoff_base_ms: 10,
            ..ClientConfig::default()
        };
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/missing", None).await.unwrap_err();
        assert!(matches!(err, BackendError::NotFound(_)));
    }

    #[tokio::test]
    async fn test_all_retries_exhausted() {
        // Un mock qui répond toujours 500, avec retry=3
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/broken"))
            .respond_with(
                ResponseTemplate::new(500).set_delay(Duration::from_millis(5)),
            )
            .mount(&mock_server)
            .await;

        let config = ClientConfig {
            retry_attempts: 3,
            retry_backoff_base_ms: 5,
            ..ClientConfig::default()
        };
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/broken", None).await.unwrap_err();
        assert!(matches!(err, BackendError::Internal(_)));
        assert!(err.to_string().contains("500"), "error should mention HTTP 500, got: {err}");
    }

    #[tokio::test]
    async fn test_retry_one_attempt_minimum() {
        // retry_attempts = 0 → doit faire au moins 1 tentative
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/ping"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok": true}"#))
            .mount(&mock_server)
            .await;

        let config = ClientConfig {
            retry_attempts: 0,
            ..ClientConfig::default()
        };
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let result = client.get("/api/ping", None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_timeout_returns_network_error() {
        let mock_server = MockServer::start().await;
        // Simule une réponse lente qui dépasse le timeout client
        Mock::given(method("GET"))
            .and(path("/api/slow"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("{}")
                    .set_delay(Duration::from_secs(5)),
            )
            .mount(&mock_server)
            .await;

        // Timeout plus court que le délai simulé (5s)
        let config = ClientConfig {
            http_timeout_secs: 1, // 1 seconde — bien inférieur au délai de 5s
            retry_attempts: 1,    // pas de retry
            ..ClientConfig::default()
        };
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/slow", None).await.unwrap_err();
        assert!(matches!(err, BackendError::Network(_)));
    }

    // -----------------------------------------------------------------------
    // Body parsing
    // -----------------------------------------------------------------------

    #[tokio::test]
    async fn test_response_body_json_valid() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/data"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"a": 1, "b": [2, 3]}"#))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let result = client.get("/api/data", None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json!({"a": 1, "b": [2, 3]}));
    }

    #[tokio::test]
    async fn test_response_body_not_json() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/not-json"))
            .respond_with(ResponseTemplate::new(200).set_body_string("this is not json"))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();
        let err = client.get("/api/not-json", None).await.unwrap_err();
        assert!(matches!(err, BackendError::Internal(_)));
        assert!(err.to_string().contains("Failed to parse response as JSON"));
    }

    // -----------------------------------------------------------------------
    // Token stateless
    // -----------------------------------------------------------------------

    #[tokio::test]
    async fn test_token_is_not_stored() {
        // Le client est construit sans token.
        // Chaque appel reçoit le token en paramètre.
        // Vérifier que l'Authorization header est présent avec token
        // et absent sans token.
        let mock_server = MockServer::start().await;

        // Avec token
        Mock::given(method("GET"))
            .and(path("/api/check"))
            .and(header("Authorization", "Bearer tok123"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"authed": true}"#))
            .mount(&mock_server)
            .await;

        // Sans token — juste vérifier que l'appel réussit
        Mock::given(method("GET"))
            .and(path("/api/check"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"public": true}"#))
            .mount(&mock_server)
            .await;

        let config = ClientConfig::default();
        let client = TrailBaseClient::new(&mock_server.uri(), &config).unwrap();

        // Avec token
        let result_with = client.get("/api/check", Some("tok123")).await;
        assert!(result_with.is_ok());
        assert_eq!(result_with.unwrap(), json!({"authed": true}));

        // Sans token
        let result_without = client.get("/api/check", None).await;
        assert!(result_without.is_ok());
        assert_eq!(result_without.unwrap(), json!({"public": true}));

        // Vérifier que le client n'a pas stocké le token
        // (impossible à vérifier directement, mais le fait que les deux
        // appels fonctionnent avec des tokens différents prouve qu'il
        // n'y a pas de stockage interne)
    }
}
