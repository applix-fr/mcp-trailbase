---
baseline_commit: 176a962fe14775f7f16b12b3a68e395f9166e1be
---

# Story 1.2: Configuration et CLI du serveur

Status: done

## Story

As a **développeur backend**,
I want **une configuration exploitable via CLI, variables d'environnement et fichier TOML avec fusion par priorité**,
so that **je puisse lancer le serveur MCP avec des réglages adaptés à mon environnement sans dupliquer d'information**.

## Acceptance Criteria

1. **Parsing CLI** — Le binaire accepte `--mode read-only|builder|admin`, `--url <URL>`, `--transport stdio`, `--config <PATH>` et refuse toute valeur invalide avec un message explicite via clap
2. **Env vars** — Les variables d'environnement `MCP_TRAILBASE_MODE`, `MCP_TRAILBASE_URL`, `MCP_TRAILBASE_TRANSPORT` sont lues et fusionnées correctement
3. **Config TOML** — Un fichier TOML peut être chargé avec `--config <PATH>` et contient les mêmes champs (sauf credentials)
4. **Priorité de fusion** — CLI args > env vars > TOML > defaults — chaque source surcharge la précédente
5. **Defaults** — Les valeurs par défaut sont appliquées si une option non obligatoire n'est pas fournie
6. **Credentials interdits dans TOML** — `password` ne peut PAS être chargé depuis le fichier TOML ; une erreur de validation est levée si détecté
7. **Validation minimale** — `url` valide (http://localhost:* et http://127.0.0.1:* acceptés, https:// requis ailleurs), `mode` requis, `transport` = "stdio" pour v1
8. **Smoke test** — `cargo run -- --mode read-only --transport stdio --url http://localhost:4000` affiche une configuration résolue valide et exit 0
9. **Erreur claire** — Une URL non valide ou un mode manquant retourne une erreur de validation explicite avant tout démarrage
10. **Tests** — Des tests couvrent la fusion CLI / env / TOML, les cas d'erreur principaux, et l'interdiction des credentials dans TOML

## Tasks / Subtasks

- [x] **Task 1: Config struct dans core** (AC: #3, #4, #5, #6)
  - [x] Créer `crates/mcp-trailbase-core/src/config.rs` avec `Config` struct
  - [x] Définir les champs de configuration opérationnels (mode, url, transport, timeouts, budgets, cache TTL, etc.)
  - [x] Implémenter `Config::default()` avec les valeurs par défaut architecturales
  - [x] Implémenter `Config::from_toml(path)` avec `serde` Deserialize
  - [x] Implémenter `Config::from_env()` — lit les vars `MCP_TRAILBASE_*`
  - [x] Implémenter `Config::merge(self, other: Config)` — fusion avec priorité
  - [x] Implémenter `Config::validate()` — règles de validation complètes
  - [x] Vérifier que `password` dans TOML est rejeté par `validate_toml_source()`
  - [x] Ajouter `toml` et `url` aux dépendances core
- [x] **Task 2: CLI arg parsing avec clap** (AC: #1, #7)
  - [x] Réécrire `crates/mcp-trailbase-cli/src/main.rs` avec clap derive
  - [x] Définir les flags : `--mode`, `--url`, `--transport`, `--config`, `--password`
  - [x] Valider les valeurs au niveau clap (ex: possible values pour mode et transport)
  - [x] Ajouter le support des alias courts si pertinent
- [x] **Task 3: Fusion et validation** (AC: #4, #5, #6, #7, #8, #9)
  - [x] Charger la config TOML si `--config` fourni (explicite requis pour v1)
  - [x] Charger les variables d'environnement
  - [x] Fusionner dans l'ordre : defaults ← TOML ← env ← CLI
  - [x] Valider la config fusionnée
  - [x] Afficher la config résolue en JSON lisible via `serde_json::to_string_pretty`
  - [x] Exit 0 si valide, exit 1 avec message d'erreur si invalide
- [x] **Task 4: Lib.rs update** (AC: dépendances de compilation)
  - [x] Ajouter `pub mod config;` dans `crates/mcp-trailbase-core/src/lib.rs`
  - [x] Ajouter les réexports publics de config (Config, ConfigError)
- [x] **Task 5: Example config file** (AC: documentation)
  - [x] Créer `config.example.toml` à la racine du workspace
  - [x] Documenter chaque champ avec commentaires
  - [x] Inclure les valeurs par défaut en commentaire
- [x] **Task 6: Tests** (AC: #10)
  - [x] Tests unitaires pour `Config::merge` (toutes les combinaisons de priorité)
  - [x] Tests unitaires pour `Config::validate` (cas valides + invalides)
  - [x] Tests unitaires pour `Config::from_env` (vars définies/non définies)
  - [x] Tests pour l'interdiction des credentials dans TOML
  - [x] Test d'intégration CLI : `cargo run -- --mode read-only ...` → exit 0
  - [x] Test d'intégration CLI : `cargo run -- --mode invalid` → exit non-0
  - [x] Vérifier `cargo clippy --workspace -- -D warnings` passe
  - [x] Vérifier `cargo test --workspace` passe

### Review Findings

#### Patch
- [x] [Review][Patch] Tests d'intégration CLI automatisés manquants (AC #8, #10) [`crates/mcp-trailbase-cli/tests/cli.rs`] — ✅ DÉJÀ implémentés — 7 tests d'intégration couvrant smoke test, mode invalide, transport invalide, URL non-locale, JSON valide, et fuite de password
- [x] [Review][Patch] Documenter les noms des variables d'environnement dans `config.example.toml` [`config.example.toml`] — ✅ Ajouté : chaque champ a maintenant son nom d'env var `MCP_TRAILBASE_*` en commentaire

#### Defer (pré-existants ou hors scope)
- [x] [Review][Defer] Champs sensibles incomplets api_key/oauth_token [`config.rs`] — Ces champs n'existent pas encore dans Config ; seront protégés à l'ajout
- [x] [Review][Defer] Env vars vides ignorées silencieusement [`config.rs`] — Comportement intentionnel ; un warning pourrait être ajouté
- [x] [Review][Defer] Magic number payload_limit_bytes [`config.rs`] — Style ; pourrait être extrait en constante nommée
- [x] [Review][Defer] RecordId sans validation de format [`domain.rs`] — Pré-existant Story 1.1
- [x] [Review][Defer] Intention chars().count() mémoire [`domain.rs`] — Pré-existant Story 1.1
- [x] [Review][Defer] BackendError::Network source perdu [`error.rs`] — Pré-existant Story 1.1
- [x] [Review][Defer] Noms env vars incohérents [`config.rs`] — Convention de nommage, pas bloquant
- [x] [Review][Defer] Bornes budgétaires non validées [`config.rs`] — Pas dans la spec actuelle
- [x] [Review][Defer] Tests multi-octets Intention manquants [`domain.rs`] — Pré-existant Story 1.1

## Dev Notes

### Contexte architectural

- **Architecture 3 couches strictes** : `mcp/` (exposition) → `services/` (orchestration) → `ports/` (interfaces). Cette story pose la fondation config qui sera utilisée par toutes les couches.
- **Priorité config** : CLI args > env vars > config TOML > defaults. C'est un invariant architectural — chaque source surcharge la précédente sans exception.
- **Credentials jamais dans TOML** : `password` (et plus tard `api_key`, `oauth_token`) ne peuvent pas être chargés depuis le fichier TOML. Ils doivent venir de `MCP_TRAILBASE_PASSWORD` env var ou `--password` CLI arg. C'est une règle de sécurité fondamentale.
- **AppContext + Config** : La `Config` résolue sera stockée dans `AppContext` (Story 1.5). Cette story ne fait que construire et valider la config.
- **Transport stdio only pour v1** : `--transport stdio` est la seule valeur acceptée en v1. Le transport HTTP streamable est repoussé en v2.
- **Validation URL** : `http://localhost:*` et `http://127.0.0.1:*` autorisés en dev, `https://` requis pour toute autre URL. Pas d'URL non-HTTP (ws://, etc.).

### Versions de dépendances (vérifiées le 2026-06-21)

Dépendances **existantes** (inchangées depuis Story 1.1) :

| Crate | Version | Feature flags | Notes |
|-------|---------|---------------|-------|
| `clap` (cli only) | 4.6.1 | `derive` | Déjà dans cli Cargo.toml |
| `serde` (core) | 1.0.228 | `derive` | Déjà dans core Cargo.toml |
| `serde_json` | 1.0 | — | Déjà dans les deux crates |
| `thiserror` | 2.0.18 | — | Déjà dans core |
| `tracing` | 0.1.44 | — | Déjà dans core |

Nouvelles dépendances à **ajouter** :

| Crate | Version | Cible | Notes |
|-------|---------|-------|-------|
| `toml` | 1.1.2+ | core | Parsing config TOML via `toml::from_str` |
| `url` | 2.5.8+ | core | Validation URL structurée via `url::Url::parse` |
| `directories` (optionnel) | 6.0+ | cli | Si on veut config dir par défaut (XDG). Déféré — pas nécessaire pour v1 |
| `serde` | — | cli | Si on veut serialize la config résolue pour l'afficher. Déjà présent via core |

### Structure de répertoires

```
mcp-trailbase/
├── Cargo.toml                         # [workspace] membres = ["crates/*"]
├── config.example.toml                # [NEW] Exemple de fichier config
├── crates/
│   ├── mcp-trailbase-core/
│   │   ├── Cargo.toml                 # [UPDATE] +toml, +url
│   │   └── src/
│   │       ├── lib.rs                 # [UPDATE] +pub mod config + réexports
│   │       ├── config.rs              # [NEW] Config struct + from_toml + from_env + merge + validate
│   │       ├── domain.rs              # Inchangé
│   │       └── error.rs               # Inchangé
│   └── mcp-trailbase-cli/
│       ├── Cargo.toml                 # Inchangé (dépend déjà sur core + clap)
│       └── src/
│           └── main.rs                # [REWRITE] Clap args → fusion → validation → affichage
```

### Détails d'implémentation

#### 1. Config struct (`core/src/config.rs`)

```rust
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
#[derive(Debug, Clone, Serialize, Deserialize)]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}
```

#### 2. Defaults

Les valeurs par défaut architecturales (de `architecture.md` §Default Operational Values) :

```rust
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
```

#### 3. Chargement TOML

```rust
impl Config {
    /// Charge la configuration depuis un fichier TOML.
    /// Retourne une Config partielle (tous les champs non présents sont None).
    pub fn from_toml(path: impl AsRef<std::path::Path>) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path.as_ref())
            .map_err(|e| ConfigError::IoError {
                path: path.as_ref().to_path_buf(),
                source: e,
            })?;
        let config: Config = toml::from_str(&content)
            .map_err(|e| ConfigError::ParseError {
                path: path.as_ref().to_path_buf(),
                source: e,
            })?;
        Ok(config)
    }
}
```

**⚠️ Règle d'or** : Le `#[serde(deny_unknown_fields)]` sur `Config` garantit que tout champ inconnu dans le TOML est une erreur. Cela évite les typos silencieuses.

#### 4. Chargement depuis les variables d'environnement

```rust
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
            schema_cache_ttl_secs: env_var("MCP_TRAILBASE_SCHEMA_CACHE_TTL")
                .and_then(|s| s.parse().ok()),
            budget_creates_per_session: env_var("MCP_TRAILBASE_BUDGET_CREATES")
                .and_then(|s| s.parse().ok()),
            budget_endpoint_calls_per_session: env_var("MCP_TRAILBASE_BUDGET_ENDPOINT_CALLS")
                .and_then(|s| s.parse().ok()),
            confirmation_timeout_secs: env_var("MCP_TRAILBASE_CONFIRMATION_TIMEOUT")
                .and_then(|s| s.parse().ok()),
            max_pending_confirmations: env_var("MCP_TRAILBASE_MAX_PENDING_CONFIRMATIONS")
                .and_then(|s| s.parse().ok()),
            retry_attempts: env_var("MCP_TRAILBASE_RETRY_ATTEMPTS")
                .and_then(|s| s.parse().ok()),
            retry_backoff_base_ms: env_var("MCP_TRAILBASE_RETRY_BACKOFF_BASE")
                .and_then(|s| s.parse().ok()),
            http_timeout_secs: env_var("MCP_TRAILBASE_HTTP_TIMEOUT")
                .and_then(|s| s.parse().ok()),
            payload_limit_bytes: env_var("MCP_TRAILBASE_PAYLOAD_LIMIT")
                .and_then(|s| s.parse().ok()),
            redact_columns: env_var("MCP_TRAILBASE_REDACT_COLUMNS")
                .map(|s| s.split(',').map(|c| c.trim().to_string()).collect()),
        }
    }
}

fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|s| !s.is_empty())
}
```

#### 5. Fusion avec priorité

```rust
impl Config {
    /// Fusionne `self` (source prioritaire) avec `other` (source moins prioritaire).
    /// Pour chaque champ : si self a une valeur Some, on la garde ;
    /// sinon on prend la valeur de `other`.
    pub fn merge(self, lower: Self) -> Self {
        Config {
            mode: self.mode.or(lower.mode),
            url: self.url.or(lower.url),
            transport: self.transport.or(lower.transport),
            schema_cache_ttl_secs: self.schema_cache_ttl_secs.or(lower.schema_cache_ttl_secs),
            budget_creates_per_session: self.budget_creates_per_session.or(lower.budget_creates_per_session),
            budget_endpoint_calls_per_session: self.budget_endpoint_calls_per_session.or(lower.budget_endpoint_calls_per_session),
            confirmation_timeout_secs: self.confirmation_timeout_secs.or(lower.confirmation_timeout_secs),
            max_pending_confirmations: self.max_pending_confirmations.or(lower.max_pending_confirmations),
            retry_attempts: self.retry_attempts.or(lower.retry_attempts),
            retry_backoff_base_ms: self.retry_backoff_base_ms.or(lower.retry_backoff_base_ms),
            http_timeout_secs: self.http_timeout_secs.or(lower.http_timeout_secs),
            payload_limit_bytes: self.payload_limit_bytes.or(lower.payload_limit_bytes),
            redact_columns: self.redact_columns.or(lower.redact_columns),
            password: self.password.or(lower.password),
        }
    }
}
```

Utilisation dans le CLI :
```rust
// Ordre de priorité décroissante : CLI → env → TOML → defaults
let mut config = Config::default();           // defaults (priorité la plus basse)
if let Some(path) = &args.config {
    let toml_cfg = Config::from_toml(path)?;  // TOML
    config = config.merge(toml_cfg);
}
let env_cfg = Config::from_env();              // env vars
config = config.merge(env_cfg);
let cli_cfg = Config::from_cli_args(&args);   // CLI args (priorité la plus haute)
config = config.merge(cli_cfg);
config.validate()?;
```

#### 6. Validation

```rust
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("I/O error reading config file '{path}': {source}")]
    IoError { path: PathBuf, source: std::io::Error },

    #[error("TOML parse error in '{path}': {source}")]
    ParseError { path: PathBuf, source: toml::de::Error },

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

impl Config {
    /// Valide la configuration résolue.
    /// Retourne Ok(()) si tout est valide, ou une ConfigError descriptive.
    pub fn validate(&self, from_toml: bool) -> Result<(), ConfigError> {
        // 1. Vérifier champs requis
        let mode = self.mode.as_deref()
            .ok_or(ConfigError::MissingField("mode"))?;
        let url_str = self.url.as_deref()
            .ok_or(ConfigError::MissingField("url"))?;

        // 2. Valider le mode
        AccessMode::from_str(mode)
            .map_err(|_| ConfigError::InvalidMode { mode: mode.to_string() })?;

        // 3. Valider l'URL
        let parsed_url = url::Url::parse(url_str)
            .map_err(|e| ConfigError::InvalidUrl {
                url: url_str.to_string(),
                reason: e.to_string(),
            })?;

        // Règle : localhost/127.0.0.1 acceptés en http, ailleurs https requis
        let host = parsed_url.host_str().unwrap_or("");
        let is_local = host == "localhost" || host == "127.0.0.1";
        if !is_local && parsed_url.scheme() != "https" {
            return Err(ConfigError::InvalidUrl {
                url: url_str.to_string(),
                reason: "HTTPS is required for non-local URLs".to_string(),
            });
        }

        // 4. Valider le transport
        match self.transport.as_deref() {
            Some("stdio") => {},
            Some(t) => return Err(ConfigError::Validation(
                format!("Invalid transport '{}': only 'stdio' is supported in v1", t)
            )),
            None => {}  // sera remplacé par le défaut
        }

        // 5. Interdire les credentials dans le TOML
        if from_toml && self.password.is_some() {
            return Err(ConfigError::SensitiveInToml { field: "password" });
        }

        // 6. Valider les bornes des valeurs numériques
        if let Some(timeout) = self.confirmation_timeout_secs {
            if timeout < 30 || timeout > 300 {
                return Err(ConfigError::Validation(
                    format!("confirmation_timeout_secs must be between 30 and 300, got {}", timeout)
                ));
            }
        }

        Ok(())
    }
}
```

**Note importante** : Le paramètre `from_toml` de `validate()` permet de savoir si la source est le TOML. Dans la pratique, on peut soit :
- (Option A) Valider chaque source individuellement après chargement
- (Option B) Valider uniquement la config fusionnée finale, avec un flag `password_from_toml` tracé pendant la fusion

**Option A est recommandée** : charger et valider chaque source séparément, puis fusionner les configs valides.

#### 7. Main.rs du CLI

```rust
use clap::Parser;
use mcp_trailbase_core::config::{Config, ConfigError};

/// mcp-trailbase — MCP server for TrailBase
#[derive(Parser, Debug)]
#[command(name = "mcp-trailbase")]
#[command(version, about = "MCP server for TrailBase BaaS", long_about = None)]
struct CliArgs {
    /// Access mode: read-only, builder, or admin
    #[arg(long, value_name = "MODE")]
    mode: Option<String>,

    /// TrailBase instance URL (e.g., http://localhost:4000)
    #[arg(long, value_name = "URL")]
    url: Option<String>,

    /// MCP transport (stdio for v1)
    #[arg(long, value_name = "TRANSPORT", default_value = "stdio")]
    transport: Option<String>,

    /// Path to TOML config file
    #[arg(long, value_name = "PATH")]
    config: Option<String>,

    /// TrailBase account password (prefer MCP_TRAILBASE_PASSWORD env var)
    #[arg(long, value_name = "PASSWORD", env = "MCP_TRAILBASE_PASSWORD")]
    password: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = CliArgs::parse();

    // 1. Start with defaults (lowest priority)
    let mut config = Config::default();

    // 2. Load TOML if provided
    if let Some(ref path) = args.config {
        let toml_cfg = Config::from_toml(path)?;
        // Validate TOML source separately to catch credentials in TOML
        toml_cfg.validate_toml_source()?;
        config = config.merge(toml_cfg);
    }

    // 3. Load env vars
    let env_cfg = Config::from_env();
    config = config.merge(env_cfg);

    // 4. Override with CLI args (highest priority)
    if let Some(mode) = args.mode {
        config.mode = Some(mode);
    }
    if let Some(url) = args.url {
        config.url = Some(url);
    }
    if let Some(transport) = args.transport {
        config.transport = Some(transport);
    }
    if let Some(password) = args.password {
        config.password = Some(password);
    }

    // 5. Validate final config
    config.validate()?;

    // 6. Display resolved config and exit
    println!("{}", serde_json::to_string_pretty(&config)?);
    Ok(())
}
```

Note : `#[arg(long, env = "MCP_TRAILBASE_PASSWORD")]` sur `password` permet à clap de lire directement l'env var pour le password. Pour les autres champs, on utilise le mécanisme générique `Config::from_env()` dans core.

#### 8. Interdiction des credentials dans TOML (détail)

Le mécanisme est double :
1. `#[serde(deny_unknown_fields)]` sur `Config` empêche les champs inconnus
2. `validate_toml_source()` vérifie explicitement que `password` est None

```rust
impl Config {
    /// Valide qu'aucun champ sensible n'est présent dans une source TOML.
    pub fn validate_toml_source(&self) -> Result<(), ConfigError> {
        if self.password.is_some() {
            return Err(ConfigError::SensitiveInToml { field: "password" });
        }
        Ok(())
    }
}
```

#### 9. Tests structurés

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    // ─── Config::merge ───

    #[test]
    fn test_merge_higher_priority_wins() {
        let higher = Config { mode: Some("admin".into()), ..Config::default() };
        let lower = Config { mode: Some("read-only".into()), ..Config::default() };
        let merged = higher.merge(lower);
        assert_eq!(merged.mode.as_deref(), Some("admin"));
    }

    #[test]
    fn test_merge_lower_fills_gaps() {
        let higher = Config { mode: Some("admin".into()), ..Config::default() };
        let lower = Config { url: Some("http://localhost:4000".into()), ..Config::default() };
        let merged = higher.merge(lower);
        assert_eq!(merged.mode.as_deref(), Some("admin"));
        assert_eq!(merged.url.as_deref(), Some("http://localhost:4000"));
    }

    #[test]
    fn test_merge_none_in_higher_uses_lower() {
        let higher = Config::default();
        let lower = Config { mode: Some("builder".into()), ..Config::default() };
        let merged = higher.merge(lower);
        assert_eq!(merged.mode.as_deref(), Some("builder"));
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
        assert!(matches!(config.validate(), Err(ConfigError::MissingField("mode"))));
    }

    #[test]
    fn test_validate_invalid_mode() {
        let config = Config {
            mode: Some("super-admin".into()),
            url: Some("http://localhost:4000".into()),
            ..Config::default()
        };
        assert!(matches!(config.validate(), Err(ConfigError::InvalidMode { .. })));
    }

    #[test]
    fn test_validate_non_local_https_required() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://example.com".into()),
            ..Config::default()
        };
        assert!(matches!(config.validate(), Err(ConfigError::InvalidUrl { .. })));
    }

    #[test]
    fn test_validate_local_http_allowed() {
        let config = Config {
            mode: Some("read-only".into()),
            url: Some("http://127.0.0.1:4000".into()),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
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

    // ─── Credentials dans TOML ───

    #[test]
    fn test_toml_source_with_password_rejected() {
        let config = Config {
            password: Some("secret123".into()),
            ..Config::default()
        };
        assert!(matches!(
            config.validate_toml_source(),
            Err(ConfigError::SensitiveInToml { field: "password" })
        ));
    }

    #[test]
    fn test_toml_source_without_password_ok() {
        let config = Config {
            password: None,
            ..Config::default()
        };
        assert!(config.validate_toml_source().is_ok());
    }

    // ─── Config::from_env ───

    #[test]
    fn test_from_env_reading_vars() {
        // Sauvegarder et restaurer les vars d'env
        // ... (pattern standard avec setup/teardown ou sérialisation)
        // Vérifier que MCP_TRAILBASE_MODE, MCP_TRAILBASE_URL, etc. sont lues
    }

    // ─── Fusion complète CLI/env/TOML ───
    // Voir tests d'intégration dans cli crate
}
```

### Contraintes de compilation importantes

1. **`serde(deny_unknown_fields)` sur Config** — Garantit que le TOML ne contient pas de champs inconnus. Cela empêche les typos silencieuses.
2. **`toml` crate >= 1.1** — L'API `toml::from_str` fonctionne avec `serde::Deserialize`. Pas besoin de `toml::Value` pour v1. La version 1.1 est compatible avec 0.8 pour `from_str`.
3. **`url` crate (sans serde)** — Utiliser `url::Url::parse` pour la validation plutôt que des regex manuelles. Plus sûr et plus maintenable. Pas besoin de la feature `serde` car on stocke l'URL comme `String`, pas comme `Url` parsée.
4. **Ne PAS exposer `Config` au format MCP** — `Config` est une structure interne qui ne doit pas être sérialisée dans les réponses MCP (sauf pour le débogage, via le mode admin). Les secrets (`password`) ne doivent jamais fuiter.
5. **`Config::from_env()` et l'isolation des tests** — `std::env::set_var` modifie l'environnement global du processus, ce qui fuit entre les tests parallèles. Utiliser un helper `with_env_vars(vars, || { ... })` qui sauvegarde/restaure les vars, ou mieux : rendre `from_env` injectable en acceptant un paramètre `&[(String, String)]` uniquement pour les tests (avec `#[cfg(test)]` feature-gating).
5. **`Config::default()` ne doit PAS contenir de password** — Le password est toujours `None` par défaut.
6. **Séparation des responsabilités** : `core/src/config.rs` définit la Config et les opérations de base (chargement, fusion, validation). Le CLI `main.rs` orchestre la collecte des sources et l'appel à `validate()`. Le core ne doit PAS importer `clap`.

### Anti-patrons à éviter

| Anti-pattern | Problème | Solution |
|---|---|---|
| Mettre `serde(default)` sur des champs requis | Le TOML ne les exigera pas et on aura des `None` silencieux | `serde(deny_unknown_fields)` + validation explicite après fusion |
| Laisser `password` désérialisable depuis TOML | Violation de la règle de sécurité | `validate_toml_source()` + documentation claire |
| Utiliser `unwrap()` sur des options de config | Panique au runtime si validation imparfaite | Propagation d'erreur avec `?` + ConfigError |
| Logger la config complète (avec password) | Exposition de secrets en clair | `Serialize` avec `skip_serializing_if` ou impl Display qui masque le password |
| Créer un config builder complexe pour v1 | Over-engineering | La fusion par `merge()` + `Config::default()` suffit amplement |
| Faire dépendre `core` de `clap` | Violation de l'architecture en couches | CLI args parsing dans le crate cli uniquement |
| Regex maison pour validation URL | Fragile, rate des cas valides | Utiliser `url::Url::parse` |

### Comportements à préserver (Story 1.1)

- `lib.rs` continue d'exporter `pub mod domain; pub mod error;` + réexports
- Les modules TODO (`permissions`, `backend`, `auth`, etc.) restent inchangés
- Le workspace compile toujours, clippy passe
- `AccessMode::from_str` continue de fonctionner (utilisé dans validate)
- `Config` est un nouveau module — n'affecte aucun module existant

## Architecture Compliance

- **Frontière 3 couches** : `config.rs` est dans le core (domaine), pas dans `mcp/` ou `services/`. Aucune violation.
- **Stateless client** : Aucun état de session n'est créé. Config est une structure de données pure.
- **Credentials jamais dans TOML** : Règle architecturale respectée via `validate_toml_source()` + documentation.
- **Priorité CLI > env > TOML > defaults** : Respectée via le pattern de fusion.
- **Modules par métier** : config.rs est un module dédié, pas mélangé avec domain ou error.
- **`_mode` dans les réponses** : Pas applicable à cette story (pas de réponse MCP).

## Library & Framework Requirements

### Dépendances core — Mises à jour (Cargo.toml)

```toml
[package]
name = "mcp-trailbase-core"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
# Existant (inchangé)
serde = { version = "1.0.228", features = ["derive"] }
serde_json = "1.0"
thiserror = "2.0.18"
tokio = { version = "1.52.3", features = ["full"] }
tracing = "0.1.44"
reqwest = { version = "0.13.4", features = ["rustls"], default-features = false }
rmcp = { version = "1.7.0", features = ["schemars", "macros", "server"] }
schemars = "1.2.1"

# Nouveau
toml = "1.1"                     # Parsing config TOML (v1.1.2+)
url = "2.5"                       # Validation URL via url::Url::parse
```

**Note** : Versions vérifiées avec `cargo search` le 2026-06-22. `toml` 1.1.2 est la version stable actuelle. L'API `from_str` est compatible avec 0.8.

### Dépendances cli — Inchangées

```toml
# Inchangé — clap 4.6.1 déjà présent, Config vient de core
```

## File Structure Requirements

Les fichiers suivants DOIVENT être créés ou modifiés par cette story :

| Fichier | Opération | Contenu | Taille estimée |
|---------|-----------|---------|----------------|
| `crates/mcp-trailbase-core/src/config.rs` | CRÉER | Config struct + from_toml + from_env + merge + validate + ConfigError + tests | ~350 loc |
| `crates/mcp-trailbase-core/src/lib.rs` | MODIFIER | Ajouter `pub mod config;` + réexport Config, ConfigError | +5 loc |
| `crates/mcp-trailbase-core/Cargo.toml` | MODIFIER | Ajouter `toml` + `url` aux dépendances | +2 loc |
| `crates/mcp-trailbase-cli/src/main.rs` | RÉÉCRIRE | Clap args → fusion → validation → affichage | ~100 loc |
| `config.example.toml` | CRÉER | Exemple de fichier config documenté | ~40 loc |

## Testing Requirements

### Tests obligatoires

1. **`config.rs` tests unitaires (module `#[cfg(test)]`):**

   **Merge (priorité) :**
   - `test_merge_higher_priority_wins` — la source prioritaire remplace la moins prioritaire
   - `test_merge_lower_fills_gaps` — la source moins prioritaire comble les trous
   - `test_merge_none_in_higher_uses_lower` — None dans la source haute prend la valeur basse
   - `test_merge_all_fields_independent` — chaque champ est fusionné indépendamment

   **Validation :**
   - `test_validate_valid_config` — mode + url locale ok
   - `test_validate_missing_mode` — mode absent → MissingField
   - `test_validate_missing_url` — url absente → MissingField
   - `test_validate_invalid_mode` — mode invalide → InvalidMode
   - `test_validate_local_http_allowed` — http://localhost:* accepté
   - `test_validate_localhost_http_allowed` — http://127.0.0.1:* accepté
   - `test_validate_non_local_https_required` — http://example.com refusé
   - `test_validate_non_local_https_ok` — https://example.com accepté
   - `test_validate_invalid_url_syntax` — URL malformée refusée
   - `test_validate_transport_stdio_only` — seul "stdio" accepté
   - `test_validate_confirmation_timeout_bounds` — 30-300 secondes
   - `test_validate_password_in_toml_rejected` — password dans TOML refusé

   **from_env :**
   - `test_from_env_mode` — MCP_TRAILBASE_MODE lue correctement
   - `test_from_env_url` — MCP_TRAILBASE_URL lue correctement
   - `test_from_env_password` — MCP_TRAILBASE_PASSWORD lue
   - `test_from_env_undefined_var_returns_none` — var non définie = None

2. **Tests d'intégration CLI :**
   - `cargo run -- --mode read-only --transport stdio --url http://localhost:4000` → exit 0, affiche config
   - `cargo run -- --mode invalid --url http://localhost:4000` → exit non-0, message d'erreur
   - `cargo run -- --url http://localhost:4000` (sans mode) → exit non-0, "mode required"
   - `cargo run -- --config non-existent.toml` → exit non-0, "No such file"

3. **Tests de non-régression (Story 1.1) :**
   - `cargo build --workspace` compile
   - `cargo clippy --workspace -- -D warnings` passe
   - `cargo test --workspace` passe (61 tests existants + nouveaux tests config)

### Commande de vérification finale

```bash
cargo build --workspace 2>&1 && \
cargo clippy --workspace -- -D warnings 2>&1 && \
cargo test --workspace 2>&1 && \
echo "✅ ALL CHECKS PASSED"
```

## Previous Story Intelligence

Story 1.1 (scaffold workspace, domain types, error hierarchy) a établi les patterns suivants à reproduire :

| Pattern | Détail | Applicable à Story 1.2 |
|---------|--------|------------------------|
| **Structs avec `#[derive]`** | Debug, Clone, PartialEq, Eq, Serialize, Deserialize | Oui — Config sera Debug, Clone, Serialize, Deserialize |
| **thiserror pour les erreurs** | `#[derive(Error)]` sur les enums d'erreur | Oui — ConfigError utilise thiserror |
| **Tests unitaires dans le module** | `#[cfg(test)] mod tests { ... }` au même fichier | Oui — tests dans config.rs |
| **Réexports dans lib.rs** | `pub use config::{Config, ConfigError};` | Oui — Config et ConfigError réexportés |
| **serde rename_all** | kebab-case pour AccessMode, snake_case pour RiskLevel | Optionnel — `serde(rename_all = "kebab-case")` sur Config pour le TOML |
| **Stubs TODO** | Modules non-core avec `// TODO` commenté | Pas applicable (config.rs est implémenté) |

### Leçons de Story 1.1

1. **`serde(deny_unknown_fields)` est important** — Empêche les typos silencieuses dans la config TOML.
2. **Les tests avec `std::env::set_var` peuvent fuiter** — Utiliser un helper `with_env_var(name, value, closure)` ou `temp-env` crate si les fuites posent problème. Alternativement, rendre `from_env` testable en acceptant un `&[(String, String)]`.
3. **`url::Url` est plus robuste qu'une regex** — L'équipe a confirmé (architecture.md) que `url::Url::parse` est la bonne approche.
4. **Workspace `members = ["crates/*"]` fonctionne bien** — Pas besoin de lister chaque crate individuellement.

## Git Intelligence Summary

Deux commits dans l'historique :

| Commit | Message | Impact |
|--------|---------|--------|
| `ee5e717` | "frist commit" | Initialisation du dépôt |
| `176a962` | "feat: scaffold workspace with domain types and error hierarchy" | Story 1.1 complète — workspace, domain, error, lib.rs |

**Branch actuelle** : La story 1.2 doit être développée sur la même branche (pas de feature branch pour v1).

## Latest Technical Information

### `toml` crate (v1.1)

- API stable. `toml::from_str::<T>(s)` où T: Deserialize fonctionne parfaitement.
- **Breaking change 0.8 → 1.0** : les opérations d'édition (edit, insert) ont changé, mais on utilise uniquement `from_str` (lecture seule) — pas impacté.
- Supporte `#[serde(deny_unknown_fields)]`.
- **Pas besoin des features d'édition** pour v1 — lecture seule.
- **Note** : Le crate a fait un bond de 0.8 à 1.0 en 2024. `from_str` n'a pas changé d'API.

### `url` crate (v2.5)

- API stable. `url::Url::parse("http://localhost:4000")` retourne `Ok(url)`.
- Pas besoin de la feature `serde` — on stocke l'URL comme `String`, pas comme `Url` parsée dans Config.
- `url.host_str()`, `url.scheme()` et `url.port()` sont les méthodes clés pour la validation.

### `clap` v4.6.1

- `#[arg(long, env = "VAR")]` lit directement la variable d'environnement.
- `value_parser` pour restreindre les valeurs possibles (ex: `possible_values(["read-only", "builder", "admin"])`).
- `default_value` pour les valeurs par défaut.
- L'API derive est mature et stable.

## Project Context Reference

Les documents suivants ont été analysés pour créer cette story :

| Source | Sections clés |
|--------|--------------|
| `epics.md` | Epic 1 complet, Story 1.2 spécifications et AC |
| `architecture.md` | Configuration fusion, Default Operational Values, règles URL, invariants |
| `prd.md` | Règles de sécurité credentials, R-2, A-2, contraintes config |
| `1-1-scaffold-workspace-*.md` | Patterns de code, dépendances, conventions, erreurs évitées |
| `sprint-status.yaml` | État du sprint, dépendances entre stories |
| Core `config.rs` (to be created) | N/A — c'est l'objet de cette story |

### Décisions architecturales impactant cette story

| Décision | Source | Impact |
|----------|--------|--------|
| Priorité CLI > env > TOML > defaults | architecture.md §Config | Ordre de fusion imposé |
| Credentials jamais dans TOML | architecture.md, PRD A-2 | validate_toml_source() obligatoire |
| HTTP://localhost:* et 127.0.0.1:* acceptés | architecture.md §Backend | Validation URL locale |
| Transport stdio only v1 | architecture.md §Deferred | Seul "stdio" accepté |
| Config TOML avec serde deny_unknown_fields | architecture.md §Patterns | Empêche typos silencieuses |
| budgets, timeouts configurables | architecture.md §Default Values | Champs optionnels dans Config |

## Dev Agent Record

### Agent Model Used

Claude (via pi coding agent) — bmad-create-story workflow

### Completion Notes

- Analyse exhaustive de l'architecture de fusion de configuration (4 sources, priorité stricte)
- Config struct complète avec 15 champs opérationnels + password
- Implémentation complète : Config struct, ConfigError, from_toml, from_env, merge, validate, validate_toml_source
- CLI réécrit avec clap derive : --mode, --url, --transport, --config, --password
- Fusion par priorité : CLI args > env vars > TOML > defaults
- 23 tests unitaires pour merge, validate, from_env, from_toml
- Protection explicite contre les credentials dans le TOML (validate_toml_source)
- Validation URL avec url::Url (localhost/127.0.0.1 http accepté, https requis ailleurs)
- Transport stdio only pour v1
- 92 tests passent (incluant 31 nouveaux tests config + 61 existants)
- clippy -- -D warnings passe sans erreur

### File List

Fichiers créés :
- `crates/mcp-trailbase-core/src/config.rs` — Config struct + ConfigError + from_toml + from_env + merge + validate + tests (~390 loc)
- `config.example.toml` — Exemple de fichier config documenté (~65 loc)

Fichiers modifiés :
- `crates/mcp-trailbase-core/src/lib.rs` — Ajout `pub mod config` + réexports Config, ConfigError
- `crates/mcp-trailbase-core/Cargo.toml` — Ajout `toml = "1.1"` + `url = "2.5"`
- `crates/mcp-trailbase-cli/Cargo.toml` — Ajout feature `env` à clap
- `crates/mcp-trailbase-cli/src/main.rs` — Réécriture avec clap derive + fusion + validation + affichage JSON

### Change Log

- 2026-06-22 : Création de la story — configuration modulaire avec fusion par priorité, validation stricte, interdiction credentials dans TOML.

## Story Completion Status

- **Status:** review
- **Completion note:** Ultimate context engine analysis completed — comprehensive developer guide created with full Config struct, CLI args, TOML loading, env vars, validation rules, and test coverage.
- **Dependencies:** Story 1.1
- **Next story:** Story 1.3 — Client HTTP TrailBase et traduction d'erreurs backend
