use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// ConfigError
// ---------------------------------------------------------------------------

/// Erreurs de configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("I/O error reading config file '{path}': {source}")]
    IoError {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("TOML parse error in '{path}': {source}")]
    ParseError {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Invalid URL '{url}': {reason}")]
    InvalidUrl { url: String, reason: String },

    #[error("Invalid mode '{mode}': expected one of read-only, builder, admin")]
    InvalidMode { mode: String },

    #[error("Missing required field: {0}")]
    MissingField(&'static str),

    #[error("Sensitive field '{field}' is not allowed in TOML config. Use env vars or CLI args instead.")]
    SensitiveInToml { field: &'static str },
}

// ---------------------------------------------------------------------------
// Config
// ---------------------------------------------------------------------------

/// Configuration complète du serveur mcp-trailbase.
///
/// Règles de priorité (de la plus haute à la plus basse) :
/// 1. CLI args
/// 2. Variables d'environnement (MCP_TRAILBASE_*)
/// 3. Fichier config TOML (via --config <PATH>)
/// 4. Valeurs par défaut
///
/// Tous les champs sont Option pour permettre la fusion partielle
/// entre les différentes sources. La validation finale vérifie
/// que tous les champs requis sont présents.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    // ─── Champs requis (doivent être résolus avant démarrage) ───
    /// Mode d'accès : read-only, builder, admin
    pub mode: Option<String>,

    /// URL de l'instance TrailBase (ex: http://localhost:4000)
    pub url: Option<String>,

    /// Transport MCP : "stdio" pour v1
    pub transport: Option<String>,

    // ─── Champs opérationnels (valeurs par défaut fournies) ───
    /// TTL du cache schéma en secondes (défaut: 60)
    pub schema_cache_ttl_secs: Option<u64>,

    /// Budget de creates par session (défaut: 100)
    pub budget_creates_per_session: Option<u32>,

    /// Budget d'appels endpoint par session (défaut: 50)
    pub budget_endpoint_calls_per_session: Option<u32>,

    /// Timeout de confirmation en secondes (30-300, défaut: 60)
    pub confirmation_timeout_secs: Option<u64>,

    /// Nombre max de confirmations en attente (défaut: 10)
    pub max_pending_confirmations: Option<u32>,

    /// Nombre de tentatives de retry sur erreur réseau (défaut: 3)
    pub retry_attempts: Option<u32>,

    /// Base du backoff exponentiel en ms (défaut: 1000)
    pub retry_backoff_base_ms: Option<u64>,

    /// Timeout HTTP en secondes (défaut: 30)
    pub http_timeout_secs: Option<u64>,

    /// Taille maximale des données record en bytes (défaut: 262144 = 256KB)
    pub payload_limit_bytes: Option<u64>,

    /// Colonnes à rédiger en mode read-only (glob patterns)
    #[serde(default)]
    pub redact_columns: Option<Vec<String>>,

    // ─── Credentials (NE JAMAIS dans TOML — seulement CLI/env) ───
    /// Mot de passe du compte service TrailBase
    /// ⚠️ NE PEUT PAS être chargé depuis le fichier TOML
    /// ⚠️ N'est JAMAIS sérialisé (protégé contre les fuites)
    #[serde(skip_serializing)]
    pub password: Option<String>,
}

// ---------------------------------------------------------------------------
// Debug (manual — masque le mot de passe)
// ---------------------------------------------------------------------------

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("mode", &self.mode)
            .field("url", &self.url)
            .field("transport", &self.transport)
            .field("schema_cache_ttl_secs", &self.schema_cache_ttl_secs)
            .field("budget_creates_per_session", &self.budget_creates_per_session)
            .field("budget_endpoint_calls_per_session", &self.budget_endpoint_calls_per_session)
            .field("confirmation_timeout_secs", &self.confirmation_timeout_secs)
            .field("max_pending_confirmations", &self.max_pending_confirmations)
            .field("retry_attempts", &self.retry_attempts)
            .field("retry_backoff_base_ms", &self.retry_backoff_base_ms)
            .field("http_timeout_secs", &self.http_timeout_secs)
            .field("payload_limit_bytes", &self.payload_limit_bytes)
            .field("redact_columns", &self.redact_columns)
            .field("password", &"****")
            .finish()
    }
}

// ---------------------------------------------------------------------------
// Defaults
// ---------------------------------------------------------------------------

impl Default for Config {
    fn default() -> Self {
        Config {
            mode: None,  // Requis — pas de défaut
            url: None,   // Requis — pas de défaut
            transport: Some("stdio".to_string()),
            schema_cache_ttl_secs: Some(60),
            budget_creates_per_session: Some(100),
            budget_endpoint_calls_per_session: Some(50),
            confirmation_timeout_secs: Some(60),
            max_pending_confirmations: Some(10),
            retry_attempts: Some(3),
            retry_backoff_base_ms: Some(1000),
            http_timeout_secs: Some(30),
            payload_limit_bytes: Some(262_144),
            redact_columns: None,
            password: None,
        }
    }
}

// ---------------------------------------------------------------------------
// from_toml
// ---------------------------------------------------------------------------

impl Config {
    /// Charge la configuration depuis un fichier TOML.
    /// Retourne une Config partielle (tous les champs non présents sont None).
    pub fn from_toml(path: impl AsRef<std::path::Path>) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path.as_ref()).map_err(|e| ConfigError::IoError {
            path: path.as_ref().to_path_buf(),
            source: e,
        })?;
        let config: Config = toml::from_str(&content).map_err(|e| ConfigError::ParseError {
            path: path.as_ref().to_path_buf(),
            source: e,
        })?;
        Ok(config)
    }
}

// ---------------------------------------------------------------------------
// from_env
// ---------------------------------------------------------------------------

fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|s| !s.is_empty())
}

/// Parse un nombre depuis une variable d'environnement.
/// Log un avertissement en cas d'échec de parsing.
fn parse_env_number<T: std::str::FromStr>(env_name: &str) -> Option<T> {
    let s = env_var(env_name)?;
    match s.parse::<T>() {
        Ok(v) => Some(v),
        Err(_) => {
            tracing::warn!("Ignoring {env_name}='{s}' — not a valid number");
            eprintln!("Warning: ignoring {env_name}='{s}' — not a valid number");
            None
        }
    }
}

impl Config {
    /// Charge la configuration depuis les variables d'environnement `MCP_TRAILBASE_*`.
    /// Toutes les valeurs sont des strings — la validation est déléguée à `validate()`.
    pub fn from_env() -> Self {
        Config {
            mode: env_var("MCP_TRAILBASE_MODE"),
            url: env_var("MCP_TRAILBASE_URL"),
            transport: env_var("MCP_TRAILBASE_TRANSPORT"),
            password: env_var("MCP_TRAILBASE_PASSWORD"),
            // Champs numériques aussi supportés en env vars
            schema_cache_ttl_secs: parse_env_number::<u64>("MCP_TRAILBASE_SCHEMA_CACHE_TTL"),
            budget_creates_per_session: parse_env_number::<u32>("MCP_TRAILBASE_BUDGET_CREATES"),
            budget_endpoint_calls_per_session: parse_env_number::<u32>("MCP_TRAILBASE_BUDGET_ENDPOINT_CALLS"),
            confirmation_timeout_secs: parse_env_number::<u64>("MCP_TRAILBASE_CONFIRMATION_TIMEOUT"),
            max_pending_confirmations: parse_env_number::<u32>("MCP_TRAILBASE_MAX_PENDING_CONFIRMATIONS"),
            retry_attempts: parse_env_number::<u32>("MCP_TRAILBASE_RETRY_ATTEMPTS"),
            retry_backoff_base_ms: parse_env_number::<u64>("MCP_TRAILBASE_RETRY_BACKOFF_BASE"),
            http_timeout_secs: parse_env_number::<u64>("MCP_TRAILBASE_HTTP_TIMEOUT"),
            payload_limit_bytes: parse_env_number::<u64>("MCP_TRAILBASE_PAYLOAD_LIMIT"),
            redact_columns: env_var("MCP_TRAILBASE_REDACT_COLUMNS").map(|s| {
                s.split(',')
                    .map(|c| c.trim().to_string())
                    .filter(|c| !c.is_empty())
                    .collect()
            }),
        }
    }
}

// ---------------------------------------------------------------------------
// merge
// ---------------------------------------------------------------------------

impl Config {
    /// Fusionne `self` (base moins prioritaire) avec `higher` (source plus prioritaire).
    /// Pour chaque champ : si `higher` a une valeur Some, on la prend ;
    /// sinon on garde la valeur de `self`.
    ///
    /// Usage typique (priorité croissante) :
    /// ```ignore
    /// let config = defaults.merge(toml_cfg).merge(env_cfg).merge(cli_cfg);
    /// ```
    pub fn merge(self, higher: Self) -> Self {
        Config {
            mode: higher.mode.or(self.mode),
            url: higher.url.or(self.url),
            transport: higher.transport.or(self.transport),
            schema_cache_ttl_secs: higher.schema_cache_ttl_secs.or(self.schema_cache_ttl_secs),
            budget_creates_per_session: higher
                .budget_creates_per_session
                .or(self.budget_creates_per_session),
            budget_endpoint_calls_per_session: higher
                .budget_endpoint_calls_per_session
                .or(self.budget_endpoint_calls_per_session),
            confirmation_timeout_secs: higher
                .confirmation_timeout_secs
                .or(self.confirmation_timeout_secs),
            max_pending_confirmations: higher
                .max_pending_confirmations
                .or(self.max_pending_confirmations),
            retry_attempts: higher.retry_attempts.or(self.retry_attempts),
            retry_backoff_base_ms: higher.retry_backoff_base_ms.or(self.retry_backoff_base_ms),
            http_timeout_secs: higher.http_timeout_secs.or(self.http_timeout_secs),
            payload_limit_bytes: higher.payload_limit_bytes.or(self.payload_limit_bytes),
            redact_columns: higher.redact_columns.or(self.redact_columns),
            password: higher.password.or(self.password),
        }
    }
}

// ---------------------------------------------------------------------------
// validate
// ---------------------------------------------------------------------------

use crate::domain::AccessMode;
use std::str::FromStr;

impl Config {
    /// Valide la configuration résolue.
    /// Retourne Ok(()) si tout est valide, ou une ConfigError descriptive.
    pub fn validate(&self) -> Result<(), ConfigError> {
        // 1. Vérifier champs requis
        let mode = self
            .mode
            .as_deref()
            .ok_or(ConfigError::MissingField("mode"))?;
        let url_str = self
            .url
            .as_deref()
            .ok_or(ConfigError::MissingField("url"))?;

        // 2. Valider le mode
        AccessMode::from_str(mode)
            .map_err(|_| ConfigError::InvalidMode {
                mode: mode.to_string(),
            })?;

        // 3. Valider l'URL
        let parsed_url = url::Url::parse(url_str).map_err(|e| ConfigError::InvalidUrl {
            url: url_str.to_string(),
            reason: e.to_string(),
        })?;

        // Règle : localhost/127.0.0.1/::1 acceptés en http, ailleurs https requis
        let host = parsed_url.host_str().unwrap_or("");
        let is_local = host == "localhost"
            || host == "127.0.0.1"
            || host == "::1"
            || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        if !is_local && parsed_url.scheme() != "https" {
            return Err(ConfigError::InvalidUrl {
                url: url_str.to_string(),
                reason: "HTTPS is required for non-local URLs".to_string(),
            });
        }

        // 4. Valider le transport (trimmed)
        match self.transport.as_deref() {
            Some(t) if t.trim() == "stdio" => {}
            Some(t) => {
                return Err(ConfigError::Validation(format!(
                    "Invalid transport '{t}': only 'stdio' is supported in v1"
                )))
            }
            None => {} // sera remplacé par le défaut
        }

        // 5. Valider les bornes des valeurs numériques
        if let Some(timeout) = self.confirmation_timeout_secs {
            if !(30..=300).contains(&timeout) {
                return Err(ConfigError::Validation(format!(
                    "confirmation_timeout_secs must be between 30 and 300, got {timeout}"
                )));
            }
        }

        // 6. retry_backoff_base_ms doit être > 0 et ≤ 60_000 (1 min max)
        if let Some(base) = self.retry_backoff_base_ms {
            if base == 0 {
                return Err(ConfigError::Validation(
                    "retry_backoff_base_ms must be > 0".to_string(),
                ));
            }
            if base > 60_000 {
                return Err(ConfigError::Validation(format!(
                    "retry_backoff_base_ms must be ≤ 60000, got {base}"
                )));
            }
        }

        // 7. http_timeout_secs >= 1 et ≤ 300 (5 min max)
        if let Some(timeout) = self.http_timeout_secs {
            if timeout < 1 {
                return Err(ConfigError::Validation(format!(
                    "http_timeout_secs must be >= 1, got {timeout}"
                )));
            }
            if timeout > 300 {
                return Err(ConfigError::Validation(format!(
                    "http_timeout_secs must be ≤ 300, got {timeout}"
                )));
            }
        }

        // 8. payload_limit_bytes >= 1024 (1KB minimum) et ≤ 1_073_741_824 (1GB max)
        if let Some(limit) = self.payload_limit_bytes {
            if limit < 1024 {
                return Err(ConfigError::Validation(format!(
                    "payload_limit_bytes must be >= 1024, got {limit}"
                )));
            }
            if limit > 1_073_741_824 {
                return Err(ConfigError::Validation(format!(
                    "payload_limit_bytes must be ≤ 1073741824, got {limit}"
                )));
            }
        }

        // 9. retry_attempts ∈ [1, 10] (au moins 1 tentative, max 10)
        if let Some(attempts) = self.retry_attempts {
            if attempts < 1 {
                return Err(ConfigError::Validation(format!(
                    "retry_attempts must be >= 1, got {attempts}"
                )));
            }
            if attempts > 10 {
                return Err(ConfigError::Validation(format!(
                    "retry_attempts must be ≤ 10, got {attempts}"
                )));
            }
        }

        Ok(())
    }

    /// Valide qu'aucun champ sensible n'est présent dans une source TOML.
    pub fn validate_toml_source(&self) -> Result<(), ConfigError> {
        if self.password.is_some() {
            return Err(ConfigError::SensitiveInToml {
                field: "password",
            });
        }
        Ok(())
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    // ─── Helper pour les tests d'environnement ───

    /// Exécute un closure avec des variables d'environnement temporaires.
    /// Les variables sont nettoyées après l'appel.
    fn with_env_vars(vars: &[(&str, &str)], f: impl FnOnce()) {
        // Sauvegarder l'état initial
        let keys: Vec<&str> = vars.iter().map(|(k, _)| *k).collect();
        let previous: Vec<Option<String>> = keys
            .iter()
            .map(|k| env::var(k).ok())
            .collect();

        // Définir les vars
        for (k, v) in vars {
            env::set_var(k, v);
        }

        // Exécuter le closure
        f();

        // Restaurer l'état initial
        for (i, k) in keys.iter().enumerate() {
            match &previous[i] {
                Some(v) => env::set_var(k, v),
                None => env::remove_var(k),
            }
        }
    }

    // ─── Config::merge ───

    #[test]
    fn test_merge_parameter_overrides_base() {
        // Paramètre « higher » (source plus prioritaire) écrase self (base)
        let base = Config {
            mode: Some("read-only".into()),
            ..Config::default()
        };
        let override_with = Config {
            mode: Some("admin".into()),
            ..Config::default()
        };
        let merged = base.merge(override_with);
        assert_eq!(merged.mode.as_deref(), Some("admin"));
    }

    #[test]
    fn test_merge_override_fills_base_gaps() {
        // L'override ne comble que les trous de la base
        let base = Config {
            mode: Some("admin".into()),
            ..Config::default()
        };
        let override_with = Config {
            url: Some("http://localhost:4000".into()),
            ..Config::default()
        };
        let merged = base.merge(override_with);
        // mode vient de la base (le paramètre n'en a pas)
        assert_eq!(merged.mode.as_deref(), Some("admin"));
        // url vient du paramètre (la base n'en a pas)
        assert_eq!(merged.url.as_deref(), Some("http://localhost:4000"));
    }

    #[test]
    fn test_merge_none_in_override_uses_base() {
        // Si l'override n'a pas de valeur (None), on garde celle de la base
        let base = Config {
            mode: Some("builder".into()),
            ..Config::default()
        };
        let override_with = Config::default();  // mode = None
        let merged = base.merge(override_with);
        assert_eq!(merged.mode.as_deref(), Some("builder"));
    }

    #[test]
    fn test_merge_all_fields_independent() {
        let base = Config {
            mode: Some("admin".into()),
            transport: Some("stdio".into()),
            ..Config::default()
        };
        // L'override apporte url et schema_cache_ttl, base garde mode et transport
        let override_with = Config {
            url: Some("http://localhost:8080".into()),
            schema_cache_ttl_secs: Some(120),
            ..Config::default()
        };
        let merged = base.merge(override_with);
        assert_eq!(merged.mode.as_deref(), Some("admin"));
        assert_eq!(merged.transport.as_deref(), Some("stdio"));
        assert_eq!(merged.url.as_deref(), Some("http://localhost:8080"));
        assert_eq!(merged.schema_cache_ttl_secs, Some(120));
    }

    // ─── Config::default ───

    #[test]
    fn test_default_values() {
        let config = Config::default();
        assert_eq!(config.mode, None);
        assert_eq!(config.url, None);
        assert_eq!(config.transport.as_deref(), Some("stdio"));
        assert_eq!(config.schema_cache_ttl_secs, Some(60));
        assert_eq!(config.budget_creates_per_session, Some(100));
        assert_eq!(config.budget_endpoint_calls_per_session, Some(50));
        assert_eq!(config.confirmation_timeout_secs, Some(60));
        assert_eq!(config.max_pending_confirmations, Some(10));
        assert_eq!(config.retry_attempts, Some(3));
        assert_eq!(config.retry_backoff_base_ms, Some(1000));
        assert_eq!(config.http_timeout_secs, Some(30));
        assert_eq!(config.payload_limit_bytes, Some(262_144));
        assert_eq!(config.redact_columns, None);
        assert_eq!(config.password, None);
    }

    // ─── Config::validate ───

    #[test]
    fn test_validate_valid_config() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://localhost:4000".into()),
            transport: Some("stdio".into()),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_missing_mode() {
        let config = Config {
            mode: None,
            url: Some("http://localhost:4000".into()),
            ..Config::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ConfigError::MissingField("mode"))
        ));
    }

    #[test]
    fn test_validate_missing_url() {
        let config = Config {
            mode: Some("read-only".into()),
            url: None,
            ..Config::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ConfigError::MissingField("url"))
        ));
    }

    #[test]
    fn test_validate_invalid_mode() {
        let config = Config {
            mode: Some("super-admin".into()),
            url: Some("http://localhost:4000".into()),
            ..Config::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ConfigError::InvalidMode { .. })
        ));
    }

    #[test]
    fn test_validate_local_http_allowed() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://localhost:4000".into()),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_localhost_http_allowed() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://127.0.0.1:4000".into()),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_non_local_https_required() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://example.com".into()),
            ..Config::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ConfigError::InvalidUrl { .. })
        ));
    }

    #[test]
    fn test_validate_non_local_https_ok() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("https://trailbase.example.com".into()),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_invalid_url_syntax() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("not a url at all".into()),
            ..Config::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ConfigError::InvalidUrl { .. })
        ));
    }

    #[test]
    fn test_validate_transport_stdio_only() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://localhost:4000".into()),
            transport: Some("http".into()),
            ..Config::default()
        };
        let err = config.validate().unwrap_err();
        assert!(err.to_string().contains("Invalid transport"));
        assert!(err.to_string().contains("http"));
    }

    #[test]
    fn test_validate_confirmation_timeout_bounds() {
        // Trop bas
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://localhost:4000".into()),
            confirmation_timeout_secs: Some(10),
            ..Config::default()
        };
        let err = config.validate().unwrap_err();
        assert!(err.to_string().contains("between 30 and 300"));

        // Trop haut
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://localhost:4000".into()),
            confirmation_timeout_secs: Some(301),
            ..Config::default()
        };
        let err = config.validate().unwrap_err();
        assert!(err.to_string().contains("between 30 and 300"));

        // Dans les bornes
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://localhost:4000".into()),
            confirmation_timeout_secs: Some(60),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
    }

    // ─── Config::validate_toml_source ───

    #[test]
    fn test_validate_toml_source_with_password_rejected() {
        let config = Config {
            password: Some("secret123".into()),
            ..Config::default()
        };
        assert!(matches!(
            config.validate_toml_source(),
            Err(ConfigError::SensitiveInToml {
                field: "password"
            })
        ));
    }

    #[test]
    fn test_validate_toml_source_without_password_ok() {
        let config = Config {
            password: None,
            ..Config::default()
        };
        assert!(config.validate_toml_source().is_ok());
    }

    // ─── Config::from_env ───

    #[test]
    fn test_from_env_mode() {
        with_env_vars(&[("MCP_TRAILBASE_MODE", "admin")], || {
            let config = Config::from_env();
            assert_eq!(config.mode.as_deref(), Some("admin"));
        });
    }

    #[test]
    fn test_from_env_url() {
        with_env_vars(&[("MCP_TRAILBASE_URL", "http://localhost:4000")], || {
            let config = Config::from_env();
            assert_eq!(
                config.url.as_deref(),
                Some("http://localhost:4000")
            );
        });
    }

    #[test]
    fn test_from_env_password() {
        with_env_vars(&[("MCP_TRAILBASE_PASSWORD", "s3cret")], || {
            let config = Config::from_env();
            assert_eq!(config.password.as_deref(), Some("s3cret"));
        });
    }

    #[test]
    fn test_from_env_undefined_var_returns_none() {
        // S'assurer que la var n'est PAS définie
        env::remove_var("MCP_TRAILBASE_MODE");
        let config = Config::from_env();
        assert_eq!(config.mode, None);
    }

    #[test]
    fn test_from_env_empty_var_returns_none() {
        with_env_vars(&[("MCP_TRAILBASE_MODE", "")], || {
            let config = Config::from_env();
            assert_eq!(config.mode, None);
        });
    }

    #[test]
    fn test_from_env_numeric_var() {
        with_env_vars(&[("MCP_TRAILBASE_SCHEMA_CACHE_TTL", "300")], || {
            let config = Config::from_env();
            assert_eq!(config.schema_cache_ttl_secs, Some(300));
        });
    }

    #[test]
    fn test_from_env_invalid_numeric_returns_none() {
        with_env_vars(&[("MCP_TRAILBASE_SCHEMA_CACHE_TTL", "not-a-number")], || {
            let config = Config::from_env();
            assert_eq!(config.schema_cache_ttl_secs, None);
        });
    }

    #[test]
    fn test_from_env_redact_columns() {
        with_env_vars(&[("MCP_TRAILBASE_REDACT_COLUMNS", "email,ssn,phone")], || {
            let config = Config::from_env();
            assert_eq!(
                config.redact_columns,
                Some(vec![
                    "email".to_string(),
                    "ssn".to_string(),
                    "phone".to_string()
                ])
            );
        });
    }

    // ─── Config::from_toml ───

    #[test]
    fn test_from_toml_non_existent_file() {
        let err = Config::from_toml("/tmp/non-existent-config-12345.toml").unwrap_err();
        assert!(matches!(err, ConfigError::IoError { .. }));
    }

    #[test]
    fn test_from_toml_invalid_toml() {
        let dir = std::env::temp_dir();
        let path = dir.join("test_invalid_toml_12345.toml");
        std::fs::write(&path, "invalid toml content [[[").unwrap();
        let err = Config::from_toml(&path).unwrap_err();
        assert!(matches!(err, ConfigError::ParseError { .. }));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_from_toml_valid_partial_config() {
        let dir = std::env::temp_dir();
        let path = dir.join("test_valid_partial_12345.toml");
        std::fs::write(
            &path,
            r#"
mode = "read-only"
url = "http://localhost:4000"
transport = "stdio"
"#,
        )
        .unwrap();
        let config = Config::from_toml(&path).unwrap();
        assert_eq!(config.mode.as_deref(), Some("read-only"));
        assert_eq!(config.url.as_deref(), Some("http://localhost:4000"));
        assert_eq!(config.transport.as_deref(), Some("stdio"));
        assert_eq!(config.password, None);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_from_toml_unknown_field_rejected() {
        // serde(deny_unknown_fields) doit rejeter les champs inconnus
        let toml_str = r#"
mode = "read-only"
url = "http://localhost:4000"
unknown_field = "should_fail"
"#;
        let result: Result<Config, _> = toml::from_str(toml_str);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("unknown field"));
    }

    // ─── Fusion complète (simulation CLI/env/TOML) ───

    #[test]
    fn test_complete_merge_priority_chain() {
        // Simule la fusion complète : defaults ← TOML ← env ← CLI
        let defaults = Config::default();

        // TOML fournit url + transport
        let toml_cfg = Config {
            url: Some("http://localhost:8080".into()),
            transport: Some("stdio".into()),
            ..Config::default()
        };

        // Env fournit mode
        with_env_vars(&[("MCP_TRAILBASE_MODE", "builder")], || {
            let env_cfg = Config::from_env();

            // CLI fournit le mode (doit écraser env) et un password
            let cli_cfg = Config {
                mode: Some("admin".into()),
                password: Some("cli-pass".into()),
                ..Config::default()
            };

            // Fusion dans l'ordre (priorité croissante)
            let merged = defaults.merge(toml_cfg).merge(env_cfg).merge(cli_cfg);

            assert_eq!(merged.mode.as_deref(), Some("admin")); // CLI écrase env
            assert_eq!(merged.url.as_deref(), Some("http://localhost:8080")); // TOML
            assert_eq!(merged.transport.as_deref(), Some("stdio")); // TOML
            assert_eq!(merged.password.as_deref(), Some("cli-pass")); // CLI
            assert_eq!(merged.schema_cache_ttl_secs, Some(60)); // Defaut
            assert_eq!(merged.budget_creates_per_session, Some(100)); // Defaut
        });
    }
}
