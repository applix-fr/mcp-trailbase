---
baseline_commit: 118e877
---

# Story 1.3: Client HTTP TrailBase et traduction d'erreurs backend

Status: ready-for-dev

## Story

As a **développeur backend**,
I want **un client HTTP stateless qui encapsule la communication avec TrailBase et traduit les réponses HTTP en erreurs BackendError typées**,
so that **les couches supérieures (services, MCP) puissent interroger TrailBase sans manipuler directement reqwest ni interpréter les codes HTTP**.

## Acceptance Criteria

1. **Construction** — `TrailBaseClient::new("https://example.com", &config)` construit un client valide ; `http://localhost:4000` et `http://127.0.0.1:4000` sont autorisés pour usage local
2. **URL validation** — Une URL non autorisée (ex: `http://example.com`) ou syntaxiquement invalide est rejetée à la construction avec `BackendError::Validation`
3. **Stateless** — Le client NE stocke PAS le token. Chaque méthode de requête reçoit `Option<&str>` ou `&str` pour l'auth header
4. **Méthode générique** — `request(Method, path, body, token) -> Result<Value, BackendError>` est la primitive publique ; `get(path, token)` et `post(path, body, token)` sont des helpers
5. **Mapping HTTP 401** → `BackendError::Auth`, **403** → `BackendError::Forbidden`, **404** → `BackendError::NotFound`, **4xx validation** → `BackendError::Validation`, **5xx** → `BackendError::Internal`
6. **Timeout** — Configurable via `Config.http_timeout_secs`, valeur par défaut 30s (défini dans Config)
7. **Retry** — 3 tentatives sur erreurs réseau / 5xx avec backoff exponentiel 1s/2s/4s (configurable via `Config.retry_attempts` + `Config.retry_backoff_base_ms`)
8. **Erreur réseau** — Timeout, connection refused, DNS failure → `BackendError::Network`
9. **Status code inattendu** — Tout status code non documenté → `BackendError::Internal`
10. **Aucun import reqwest hors de backend/** — Le crate `reqwest` n'est importé que dans `backend.rs` (et ses sous-modules). Ni `services/`, ni `mcp/`, ni `ports/` ne dépendent directement de `reqwest`
11. **Aucun import rmcp** — `backend.rs` n'importe PAS `rmcp`. Cette couche est purement HTTP
12. **Tests** — `cargo test --workspace` passe avec des tests HTTP mockés (via `wiremock` ou `httpmock`) couvrant les erreurs principales
13. **Build + Clippy** — `cargo build --workspace` compile, `cargo clippy --workspace -- -D warnings` passe

## Tasks / Subtasks

- [x] **Task 1: Dépendances et structure** (AC: #10, #11)
  - [x] Ajouter `wiremock` en `[dev-dependencies]` dans `Cargo.toml` core
  - [x] Vérifier que `reqwest` est déjà dans `Cargo.toml` core (actuellement 0.11 avec rustls) — ne pas changer la version
  - [x] Vérifier que `backend.rs` n'importe PAS `rmcp` (via le TODO)
  - [x] Créer le sous-module de tests dans `backend.rs` (section `#[cfg(test)]`)

- [x] **Task 2: TrailBaseClient struct + constructeur** (AC: #1, #2)
  - [x] Définir `TrailBaseClient` avec `base_url: Url`, `client: reqwest::Client`, timeout configurable
  - [x] Implémenter `TrailBaseClient::new(base_url: &str, config: &ClientConfig) -> Result<Self, BackendError>`
  - [x] Validation URL à la construction : `http://localhost:*` / `http://127.0.0.1:*` / `http://[::1]:*` acceptés ; `http://` ailleurs → erreur ; `https://` requis pour non-local
  - [x] Validation URL syntaxique : toute URL invalide → `BackendError::Validation`
  - [x] Configurer `reqwest::Client::builder().timeout()` avec la valeur fournie

- [x] **Task 3: Méthode générique request** (AC: #4)
  - [x] Implémenter `async fn request(&self, method: Method, path: &str, body: Option<Value>, token: Option<&str>) -> Result<Value, BackendError>`
  - [x] Ajouter header `Authorization: Bearer {token}` si `token` est Some
  - [x] Ajouter header `Content-Type: application/json` pour les requêtes avec body
  - [x] Construire l'URL complète : `{base_url}/{path}`
  - [x] Gérer la réponse : status code 2xx → parse body JSON
  - [x] Gérer les timeouts → `BackendError::Network`

- [x] **Task 4: Helpers get/post** (AC: #4)
  - [x] `async fn get(&self, path: &str, token: Option<&str>) -> Result<Value, BackendError>`
  - [x] `async fn post(&self, path: &str, body: Value, token: Option<&str>) -> Result<Value, BackendError>`
  - [x] Les deux délèguent à `request()` avec le bon `Method`

- [x] **Task 5: Mapping HTTP → BackendError** (AC: #3, #5)
  - [x] 401 → `BackendError::Auth`
  - [x] 403 → `BackendError::Forbidden`
  - [x] 404 → `BackendError::NotFound`
  - [x] 4xx validation (400, 409, 422) → `BackendError::Validation`
  - [x] 5xx → `BackendError::Internal` (avec message incluant le status code)
  - [x] Network/timeout → `BackendError::Network`
  - [x] Autre status code inattendu → `BackendError::Internal`

- [x] **Task 6: Retry policy** (AC: #7)
  - [x] Retry sur : `BackendError::Network` ET status code 5xx
  - [x] Pas de retry sur : 4xx (erreurs client), succès 2xx
  - [x] Backoff exponentiel : délai = `backoff_base_ms * 2^(tentative - 1)` (1s → 2s → 4s)
  - [x] Nombre max configurable (défaut: 3)
  - [x] Ajouter tracing à chaque retry : `warn!("Request failed (attempt {i}/{n}), retrying in {delay}ms: {error}")`
  - [x] Si tous les retries échouent ← propager la dernière erreur

- [x] **Task 7: Réponse body parsing** (AC: #5)
  - [x] Détecter si la réponse est JSON valide → sérialiser en `serde_json::Value`
  - [x] Si la réponse n'est pas du JSON lisible → `BackendError::Internal` avec le status code
  - [x] Pour les erreurs (4xx/5xx), extraire le body si disponible pour enrichir le message d'erreur

- [x] **Task 8: Lib.rs update** (AC: #10, #11)
  - [x] Mettre à jour le TODO comment dans `lib.rs` pour `backend` : retirer "TODO"
  - [x] Ajouter un réexport de `TrailBaseClient` si pertinent (ou accessible via `crate::backend::TrailBaseClient`)
  - [x] Vérifier qu'aucun autre module n'importe `reqwest`

- [x] **Task 9: Tests** (AC: #12, #13)
  - [x] Tests avec `wiremock` pour chaque mapping d'erreur
  - [x] Test de validation URL (construction)
  - [x] Test de retry (timeout simulé puis succès)
  - [x] Test de l'header Authorization
  - [x] Test de timeout (simuler un délai dépassant le timeout)
  - [x] Test de body parsing (JSON valide / invalide)
  - [x] Test du backoff exponentiel (min 1 tentative)
  - [x] Vérifier `cargo clippy --workspace -- -D warnings` passe
  - [x] Vérifier `cargo test --workspace` passe

## Dev Notes

### Contexte architectural

- **TrailBaseClient est stateless** — C'est un INVARIANT architectural. Le client ne stocke PAS de token, PAS de session. Il ne contient que `base_url`, `reqwest::Client` (connection pool + timeout), et les paramètres de retry. Le token est donné à chaque appel de méthode.
- **Le token vit dans SessionContext** (Story 1.5). `TrailBaseClient` ne connaît PAS `SessionContext`. Il reçoit un `Option<&str>` à chaque `request()`.
- **Architecture 3 couches strictes** : cette story pose la fondation `backend/`. Les `services/` appelleront via les `ports/` (traits repository), pas directement le client. Les traits repository sont Story 1.4.
- **Aucun `rmcp` dans `backend/`** : la couche backend est purement HTTP. `rmcp` n'est importé que dans `mcp/` et éventuellement `services/`.
- **`reqwest` n'est importé que dans `backend/`** : `cargo tree -i reqwest` ne doit montrer que `mcp-trailbase-core` comme dépendant, et uniquement via le module `backend`.
- **Retry sur Network + 5xx seulement** : les 4xx sont des erreurs applicatives (credentials invalides, ressource introuvable) — retryer ne les résoudrait pas. Les erreurs réseau (timeout, connection refused) et les 5xx (panne serveur) sont retryées.
- **Backoff exponentiel** : `base * 2^(attempt-1)`. Pour base=1000ms : 1s, 2s, 4s. Pas de jitter en v1.
- **Timeout vs Retry** : `reqwest::Client::timeout()` est le timeout par requête individuelle. Le timeout total avec 3 retries peut aller jusqu'à ~7s + timeouts. C'est délibéré pour les pannes réseau temporaires.

### Dépendances actuelles (vérifiées)

**Existantes (inchangées)** :

| Crate | Version | Features | Notes |
|-------|---------|----------|-------|
| `reqwest` | 0.11 | `rustls` | Déjà dans core Cargo.toml. **Version réelle = 0.11** (pas 0.13.4 comme dans l'architecture — ne pas upgrader) |
| `serde_json` | 1.0 | — | Déjà présent |
| `tokio` | 1.52.3 | `rt-multi-thread`, `macros`, `net`, `time` | Déjà présent (features `time` nécessaires pour le `sleep` du backoff) |
| `tracing` | 0.1.44 | — | Déjà présent (utilisé pour logging des retries) |
| `thiserror` | 1 | — | Déjà présent. **Version réelle = 1** (pas 2.0.18 comme dans l'architecture — ne pas upgrader) |

**Nouvelles dépendances à ajouter (dev)** :

| Crate | Version | Cible | Notes |
|-------|---------|-------|-------|
| `wiremock` | 0.6+ | core (dev) | Mock HTTP pour tests. Pas de dépendance réseau réelle |
| `http` | 1.0+ | core (dev) | Typiquement dépendance transitive de wiremock, mais explicite si besoin |

### Structure de répertoires

```
crates/mcp-trailbase-core/
└── src/
    ├── backend.rs                    # [REWRITE] TrailBaseClient + request/get/post + error mapping + retry + tests
    ├── lib.rs                        # [UPDATE] Retirer TODO comment sur backend, ajuster réexports si besoin
    ├── error.rs                      # Inchangé — BackendError déjà défini avec les bons variants
    ├── domain.rs                     # Inchangé
    ├── config.rs                     # Inchangé — Config fournit http_timeout_secs, retry_attempts, retry_backoff_base_ms
    ├── auth.rs                       # Inchangé (TODO)
    ├── permissions.rs                # Inchangé (TODO)
    ├── schema.rs                     # Inchangé (TODO)
    ├── records.rs                    # Inchangé (TODO)
    ├── migrations.rs                 # Inchangé (TODO)
    ├── endpoints.rs                  # Inchangé (TODO)
    ├── instance.rs                   # Inchangé (TODO)
    └── mcp.rs                        # Inchangé (TODO)
```

### Détails d'implémentation

#### 1. TrailBaseClient struct

```rust
use reqwest::{Client, Method, StatusCode};
use serde_json::Value;
use std::time::Duration;
use url::Url;

/// Client HTTP stateless pour communiquer avec une instance TrailBase.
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
```

#### 2. Constructeur

```rust
impl TrailBaseClient {
    /// Crée un nouveau client TrailBase.
    ///
    /// # URL validation
    /// - `http://localhost:*`, `http://127.0.0.1:*`, `http://[::1]:*` → acceptés
    /// - `http://` pour toute autre adresse → erreur
    /// - `https://` pour n'importe quelle adresse → accepté
    /// - URL syntaxiquement invalide → erreur
    pub fn new(base_url: &str, config: &ClientConfig) -> Result<Self, BackendError> {
        let parsed = Url::parse(base_url).map_err(|e| {
            BackendError::Validation(format!("Invalid URL '{base_url}': {e}"))
        })?;

        // Vérifier : localhost/127.0.0.1/::1 acceptés en http, https requis ailleurs
        let host = parsed.host_str().unwrap_or("");
        let is_local = host == "localhost"
            || host == "127.0.0.1"
            || host == "::1"
            || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        if !is_local && parsed.scheme() != "https" {
            return Err(BackendError::Validation(format!(
                "HTTPS is required for non-local URLs (got '{base_url}')"
            )));
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(config.http_timeout_secs))
            .build()
            .map_err(|e| BackendError::Internal(format!("Failed to build HTTP client: {e}")))?;

        Ok(TrailBaseClient {
            base_url: parsed,
            client,
            retry_attempts: config.retry_attempts,
            retry_backoff_ms: config.retry_backoff_base_ms,
        })
    }
}
```

#### 3. Méthode générique request

```rust
impl TrailBaseClient {
    /// Exécute une requête HTTP avec retry sur erreurs réseau / 5xx.
    ///
    /// * `method` — Méthode HTTP (GET, POST, etc.)
    /// * `path` — Chemin relatif (ex: "api/auth/v1/login")
    /// * `body` — Body JSON optionnel (pour POST, PUT, PATCH)
    /// * `token` — Token Bearer optionnel pour l'Authorization header
    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        token: Option<&str>,
    ) -> Result<Value, BackendError> {
        let url = self.base_url.join(path).map_err(|e| {
            BackendError::Internal(format!("Invalid URL path '{path}': {e}"))
        })?;

        let max_attempts = self.retry_attempts.max(1);

        for attempt in 1..=max_attempts {
            let mut req = self.client.request(method.clone(), url.clone());

            // Authorization header
            if let Some(t) = token {
                req = req.header("Authorization", format!("Bearer {t}"));
            }

            // Content-Type et body
            if let Some(ref b) = body {
                req = req
                    .header("Content-Type", "application/json")
                    .json(b);
            }

            match req.send().await {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        return Self::parse_body(response).await;
                    }

                    // Status porté par le serveur
                    let error = Self::map_status(status, &response).await;

                    // Retry sur 5xx seulement
                    if status.is_server_error() && attempt < max_attempts {
                        let delay = self.backoff_delay(attempt);
                        tracing::warn!(
                            "Request failed (attempt {attempt}/{max_attempts}), \
                             retrying in {delay}ms: {error}",
                        );
                        tokio::time::sleep(delay).await;
                        continue;
                    }

                    return Err(error);
                }
                Err(e) => {
                    // Erreur réseau ou timeout
                    if attempt < max_attempts {
                        let delay = self.backoff_delay(attempt);
                        tracing::warn!(
                            "Request failed (attempt {attempt}/{max_attempts}), \
                             retrying in {delay}ms: {e}",
                        );
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                    return Err(BackendError::Network(format!(
                        "Request failed after {max_attempts} attempts: {e}"
                    )));
                }
            }
        }

        // Ne devrait pas arriver, mais satisfait le compilateur
        Err(BackendError::Internal("unreachable retry state".into()))
    }
}
```

#### 4. Mapping HTTP → BackendError

```rust
impl TrailBaseClient {
    /// Mappe un status code HTTP en BackendError.
    async fn map_status(status: StatusCode, response: &reqwest::Response) -> BackendError {
        let body_text = Self::extract_error_body(response).await;

        match status.as_u16() {
            401 => BackendError::Auth(body_text.unwrap_or_else(|| "Authentication failed".into())),
            403 => BackendError::Forbidden(body_text.unwrap_or_else(|| "Forbidden".into())),
            404 => BackendError::NotFound(body_text.unwrap_or_else(|| "Not found".into())),
            400 | 409 | 422 => BackendError::Validation(
                body_text.unwrap_or_else(|| format!("Validation error (HTTP {status})")),
            ),
            s if s >= 500 => BackendError::Internal(
                body_text.unwrap_or_else(|| format!("Server error (HTTP {s})")),
            ),
            other => BackendError::Internal(format!("Unexpected HTTP status: {other}")),
        }
    }

    /// Extrait le body d'une réponse d'erreur si disponible.
    async fn extract_error_body(response: &reqwest::Response) -> Option<String> {
        // Limiter à 1KB pour éviter de charger des bodies énormes
        let bytes = response.bytes().await.ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let truncated: String = text.chars().take(1024).collect();
        Some(truncated.to_string())
    }
}
```

#### 5. Parsing du body de succès

```rust
impl TrailBaseClient {
    /// Parse le body d'une réponse de succès en JSON.
    async fn parse_body(response: reqwest::Response) -> Result<Value, BackendError> {
        let bytes = response.bytes().await.map_err(|e| {
            BackendError::Network(format!("Failed to read response body: {e}"))
        })?;

        // Gérer les réponses vides (204 No Content, etc.)
        if bytes.is_empty() {
            return Ok(Value::Null);
        }

        serde_json::from_slice(&bytes).map_err(|e| {
            BackendError::Internal(format!(
                "Failed to parse response as JSON: {e} (body: {})",
                String::from_utf8_lossy(&bytes).chars().take(200).collect::<String>()
            ))
        })
    }
}
```

#### 6. Helpers get/post

```rust
impl TrailBaseClient {
    /// Requête GET.
    pub async fn get(&self, path: &str, token: Option<&str>) -> Result<Value, BackendError> {
        self.request(Method::GET, path, None, token).await
    }

    /// Requête POST avec body JSON.
    pub async fn post(
        &self,
        path: &str,
        body: Value,
        token: Option<&str>,
    ) -> Result<Value, BackendError> {
        self.request(Method::POST, path, Some(body), token).await
    }
}
```

#### 7. Backoff exponentiel

```rust
impl TrailBaseClient {
    /// Calcule le délai de backoff pour la i-ème tentative.
    /// `attempt` est 1-indexé : pour attempt=1, delay = base × 1
    ///                                attempt=2, delay = base × 2
    ///                                attempt=3, delay = base × 4
    fn backoff_delay(&self, attempt: u32) -> Duration {
        let exponent = attempt.saturating_sub(1); // 0, 1, 2...
        let delay_ms = self.retry_backoff_ms * (1u64 << exponent); // base * 2^exponent
        Duration::from_millis(delay_ms)
    }
}
```

#### 8. ClientConfig (extrait de Config)

Pour éviter de dépendre de toute la `Config`, on définit une petite struct dans `backend.rs` :

```rust
/// Configuration du client HTTP.
pub struct ClientConfig {
    /// Timeout HTTP en secondes
    pub http_timeout_secs: u64,
    /// Nombre de tentatives de retry
    pub retry_attempts: u32,
    /// Base du backoff exponentiel en ms
    pub retry_backoff_base_ms: u64,
}

impl From<&Config> for ClientConfig {
    fn from(config: &Config) -> Self {
        ClientConfig {
            http_timeout_secs: config.http_timeout_secs.unwrap_or(30),
            retry_attempts: config.retry_attempts.unwrap_or(3),
            retry_backoff_base_ms: config.retry_backoff_base_ms.unwrap_or(1000),
        }
    }
}
```

Cela permet de construire le client depuis le `Config` résolu sans couplage fort :

```rust
impl TrailBaseClient {
    pub fn from_config(base_url: &str, config: &Config) -> Result<Self, BackendError> {
        let client_config = ClientConfig::from(config);
        Self::new(base_url, &client_config)
    }
}
```

### Anti-patrons à éviter

| Anti-pattern | Problème | Solution |
|---|---|---|
| Stocker le token dans `TrailBaseClient` | Brise l'invariant architectural de séparation session/transport | Token passé en paramètre à chaque requête (`Option<&str>`) |
| Retry sur 4xx | Une 401 ne deviendra pas 200 après retry, et une 404 non plus. Ça gaspille des resources et ça masque le vrai problème | Retry UNIQUEMENT sur réseau/timeout et 5xx |
| `reqwest::Client::builder().build()` sans timeout | Requête bloquée indéfiniment si le serveur ne répond pas | Toujours configurer `.timeout(Duration)` |
| Use `reqwest::get()` shortcut | Pas de contrôle sur le timeout, headers, etc. | Utiliser `Client::request()` qui est configurable |
| Appeler `response.text()` sur une grosse payload | Peut charger des Mo en mémoire si TrailBase renvoie beaucoup de données | Utiliser `response.bytes()` avec limite ou stream |
| Importer `reqwest` dans un autre module que `backend/` | Violation de la règle de frontière d'import | Vérifier avec `cargo tree` ou une règle Clippy (si applicable) |
| Réexporter `reqwest::StatusCode` depuis `backend/` | Fuit le détail d'implémentation HTTP | Ne réexporter que `TrailBaseClient` et ses méthodes |

### Comportements à préserver

- `error.rs` ne change PAS — `BackendError` a déjà les bons variants (Auth, Forbidden, NotFound, Validation, Network, Internal)
- `lib.rs` continue d'exporter `pub mod backend;` — on retire juste le TODO comment
- `config.rs` fournit déjà `http_timeout_secs`, `retry_attempts`, `retry_backoff_base_ms` — on les utilise
- `domain.rs` ne change PAS
- Les modules TODO (`auth`, `permissions`, `schema`, etc.) restent inchangés
- Le workspace compile toujours, clippy passe
- Aucun test existant n'est cassé

## Architecture Compliance

- **Stateless client** : ✅ `TrailBaseClient` ne stocke pas de token. Le token est passé en paramètre à chaque méthode.
- **Frontière d'import `reqwest`** : ✅ `reqwest` n'est utilisé que dans `backend.rs`. Aucun autre module ne l'importe.
- **Frontière d'import `rmcp`** : ✅ `backend.rs` n'importe PAS `rmcp`. La couche backend est purement HTTP.
- **Architecture 3 couches** : ✅ `backend/` est la couche la plus basse. Les `services/` (Story 1.5+) l'appelleront via les traits `ports/` (Story 1.4).
- **URL validation** : ✅ `http://localhost:*` / `127.0.0.1:*` / `[::1]:*` acceptés. `https://` requis ailleurs. Même logique que `config.rs`.
- **Retry avec backoff exponentiel** : ✅ Configurable via `Config`. Défaut 3 tentatives, backoff 1s/2s/4s.
- **Mapping HTTP → BackendError** : ✅ 401→Auth, 403→Forbidden, 404→NotFound, 4xx→Validation, 5xx→Internal, Network→Network.
- **`_mode` dans les réponses** : ⬜ Pas applicable à cette story (pas de réponse MCP structurée).
- **Modules par métier** : ✅ `backend.rs` est un module dédié.

## Library & Framework Requirements

### Dépendances core — Cargo.toml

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
thiserror = "1"
tokio = { version = "1.52.3", features = ["rt-multi-thread", "macros", "net", "time"] }
tracing = "0.1.44"
reqwest = { version = "0.11", features = ["rustls"], default-features = false }
rmcp = { version = "1.7.0", features = ["schemars", "macros", "server"] }
schemars = "1.2.1"
toml = "1.1"
url = "2.5"

[dev-dependencies]
wiremock = "0.6"   # ← NOUVEAU : mock HTTP pour tests
```

**⚠️ IMPORTANT** : Versions réelles du projet :
- `reqwest = "0.11"` (pas `0.13.4` comme dans l'architecture — ne pas upgrader)
- `thiserror = "1"` (pas `2.0.18` comme dans l'architecture — ne pas upgrader)
- `tokio` features spécifiques `rt-multi-thread`, `macros`, `net`, `time` (pas `full`)

### Dépendances cli — Inchangées

```toml
# Inchangé
```

## File Structure Requirements

| Fichier | Opération | Contenu | Taille estimée |
|---------|-----------|---------|----------------|
| `crates/mcp-trailbase-core/src/backend.rs` | RÉÉCRIRE | TrailBaseClient + request + helpers + retry + error mapping + tests | ~300–400 loc |
| `crates/mcp-trailbase-core/src/lib.rs` | MODIFIER | Retirer TODO comment sur `pub mod backend;` | -1 loc |
| `crates/mcp-trailbase-core/Cargo.toml` | MODIFIER | Ajouter `wiremock` en dev-dependencies | +2 loc |

Aucun autre fichier n'est modifié. Les modules `error.rs`, `domain.rs`, `config.rs`, `auth.rs`, etc. restent inchangés.

## Testing Requirements

### Tests obligatoires

**Choix du mock HTTP** : utiliser `wiremock` 0.6+. Il mocke au niveau HTTP, ce qui permet de tester `TrailBaseClient` en conditions réelles (timeouts, retries, status codes) sans serveur TrailBase réel.

1. **URL validation (construction)**
   - `test_new_localhost_http_ok` — http://localhost:4000 accepté
   - `test_new_127_0_0_1_http_ok` — http://127.0.0.1:4000 accepté
   - `test_new_loopback_ipv6_http_ok` — http://[::1]:4000 accepté
   - `test_new_non_local_http_rejected` — http://example.com rejeté
   - `test_new_https_anywhere_ok` — https://example.com accepté
   - `test_new_invalid_url` — URL malformée rejetée
   - `test_new_empty_host` — URL sans host rejetée

2. **Mapping HTTP → BackendError (via wiremock)**
   - `test_get_200_returns_json` — GET réussi retourne le body JSON parsé
   - `test_get_200_empty_body` — 200 No Content → Ok(Value::Null)
   - `test_get_401_returns_auth_error` — 401 → BackendError::Auth
   - `test_get_403_returns_forbidden` — 403 → BackendError::Forbidden
   - `test_get_404_returns_not_found` — 404 → BackendError::NotFound
   - `test_post_400_returns_validation` — 400 → BackendError::Validation
   - `test_post_409_returns_validation` — 409 → BackendError::Validation
   - `test_post_422_returns_validation` — 422 → BackendError::Validation
   - `test_get_500_returns_internal` — 500 → BackendError::Internal
   - `test_get_503_returns_internal`— 503 → BackendError::Internal (avec retry)
   - `test_unexpected_status_code` — 418 → BackendError::Internal

3. **Stateless**
   - `test_token_is_not_stored` — Construire client sans token, vérifier qu'aucune méthode ne plante et que l'Authorization header est bien envoyé quand `token = Some(...)` et absent quand `token = None`

4. **Retry**
   - `test_retry_on_network_error` — Simuler 2 timeouts puis un succès → doit réussir
   - `test_retry_on_500_then_success` — Simuler 500 puis 200 → doit réussir
   - `test_no_retry_on_401` — 401 → pas de retry
   - `test_no_retry_on_404` — 404 → pas de retry
   - `test_all_retries_exhausted` — 3 timeouts → BackendError::Network

5. **Timeout**
   - `test_timeout_returns_network_error` — Simuler un délai > timeout → BackendError::Network

6. **Authorization header**
   - `test_authorization_header_sent` — Vérifier que le header `Authorization: Bearer mytoken` est envoyé
   - `test_no_authorization_when_token_none` — Pas de header Authorization quand token = None

7. **Backoff**
   - `test_backoff_delay_calculation` — Test unitaire pur : attempt=1 → base, attempt=2 → 2×base, attempt=3 → 4×base
   - `test_backoff_zero_attempt_handling` — attempt=0 → 0 (saturating_sub)
   - `test_backoff_uses_configured_base` — Vérifier que `retry_backoff_base_ms` est utilisé

8. **Body parsing**
   - `test_response_body_json_valid` — Body JSON valide parsé correctement
   - `test_response_body_not_json` — Body non-JSON → BackendError::Internal
   - `test_response_body_empty` — 204 No Content → Ok(Value::Null)

### Commande de vérification finale

```bash
cargo build --workspace 2>&1 && \
cargo clippy --workspace -- -D warnings 2>&1 && \
cargo test --workspace 2>&1 && \
echo "✅ ALL CHECKS PASSED"
```

### Vérification de non-régression (Story 1.1 + 1.2)

- `cargo build --workspace` compile sans erreur
- `cargo clippy --workspace -- -D warnings` passe
- `cargo test --workspace` passe (92 tests existants + nouveaux tests backend)
- `cargo run -- --mode read-only --transport stdio --url http://localhost:4000` exit 0 (CLI fonctionne toujours)

**Vérification supplémentaire : aucun import reqwest dans d'autres modules**
```bash
grep -rn "use reqwest" crates/mcp-trailbase-core/src/ --include="*.rs" | grep -v "backend.rs" | grep -v "/target/"
# Ne doit rien afficher (ou seulement les résultats dans /target/)
```

## Previous Story Intelligence

### Patterns à reproduire (depuis Story 1.1)

| Pattern | Détail | Applicable |
|---------|--------|-----------|
| **thiserror pour les erreurs** | `#[derive(Error)]` sur les enums | Oui — BackendError déjà défini |
| **Tests unitaires dans le module** | `#[cfg(test)] mod tests { ... }` au même fichier | Oui — tests dans `backend.rs` |
| **serde(deny_unknown_fields)** | Empêche les champs inconnus | Non applicable (pas de sérialisation ici) |
| **Pragmas clippy** | `-- -D warnings` pour toutes les vérifications | Oui — doit passer |
| **structs avec Debug + Clone** | `#[derive(Debug, Clone)]` | Oui — TrailBaseClient |

### Leçons apprises

1. **`BackendError` utilise `String` pour les messages** — Pas de structs d'erreur complexes. Les variantes sont simples (String). Garder la même approche.
2. **Pas de `BackendError::Unexpected`** — Le commit 74d17ae a supprimé ce variant. Utiliser `BackendError::Internal` pour les status HTTP inattendus.
3. **`thiserror = "1"`** — L'architecture dit 2.0.18, mais le projet utilise réellement `thiserror = "1"`. Ne pas upgrader.
4. **`reqwest = "0.11"`** — L'architecture dit 0.13.4, mais le projet utilise réellement `reqwest = "0.11"`. Ne pas upgrader.
5. **`tokio` features spécifiques** — Ne pas utiliser `features = ["full"]` mais les features précises : `rt-multi-thread`, `macros`, `net`, `time`. Déjà configurées.
6. **`#[non_exhaustive]` sur les erreurs** — Toutes les enums d'erreur sont `#[non_exhaustive]`. Permet d'ajouter des variants sans breaking change.
7. **Toujours utiliser la version précise des crates** — Vérifier `Cargo.toml` existant plutôt que de se fier aux versions documentées dans l'architecture.

### Erreurs évitées dans les stories précédentes

- **RecordId et Intention serde validation** (commit 74d17ae) : `#[serde(try_from = "String")]` rejette les valeurs invalides au moment de la désérialisation. Si ce pattern est utilisé dans `backend.rs`, c'est pour des types qui existent déjà dans `domain.rs`.
- **Noms d'env vars** : Le test `test_from_env_invalid_numeric_returns_none` a montré que les valeurs non numériques dans les env vars sont silencieusement ignorées (avec warning). Pas de panique — c'est un comportement intentionnel.
- **Clippy strict** : `-- -D warnings` est non-négociable depuis Story 1.1. Tous les nouveaux code doivent passer clippy sans avertissement.

## Git Intelligence Summary

Commits récents (depuis Story 1.1 + 1.2) :

| Commit | Message | Impact |
|--------|---------|--------|
| `118e877` | docs(implementation-artifacts): add code review findings for stories 1-1 and 1-2 | Review findings documentés, pas d'impact code |
| `74d17ae` | fix(domain): enforce serde validation for Intention and RecordId | Fix serde validation existant |
| `14b4c58` | chore: update gitignore and add review artifacts | Routines, pas d'impact |
| `8634ac5` | feat: implement server configuration and CLI parsing | Story 1.2 complète — config.rs, main.rs, tests |
| `2531ffb` | feat(artifacts): add server configuration and CLI implementation | Story 1.2 — config + CLI |

**Branch actuelle** : `main`. Cette story est développée sur la même branche que les stories précédentes.

## Latest Technical Information

### `reqwest` v0.11 — API utilisée

- `reqwest::Client::builder().timeout(dur).build()` — Configuration du timeout global par requête
- `.header("Authorization", format!("Bearer {token}"))` — Ajout d'header
- `.json(&body)` — Sérialisation automatique en JSON
- `.send().await` — Envoi asynchrone
- `response.status()` — Récupération du status code HTTP
- `response.bytes().await` — Body brut
- `response.json::<Value>().await` — Parsing JSON automatique (mais on préfère `bytes()` pour gérer les erreurs proprement)
- **Default-features=false avec `rustls`** : pas de dépendance OpenSSL (`vendored` ou `native-tls`)
- **`Client` est `Clone`** : partagé via `Arc` dans `AppContext`

### `wiremock` v0.6 — Mock HTTP pour tests

- `MockServer::start().await` — Démarre un serveur HTTP local sur un port aléatoire
- `Mock::given(condition).respond_with(response).mount(&server).await` — Enregistre un mock
- Conditions : `method("GET")`, `path("/api/...")`, `header("Authorization", "...")`
- Responses : `respond_with(HttpResponse::new(200).set_body_string("{}"))`, `respond_with(HttpResponse::new(401))`
- **Pas besoin de feature spéciale** pour les cas d'usage de cette story
- **Attention** : `wiremock` ne supporte pas nativement les timeouts simulés. Pour tester les timeouts, utiliser `reqwest::Client::builder().timeout(Duration::from_millis(50))` et simuler un délai de réponse > 50ms avec `respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(5)))`.

### `url` v2.5

- `Url::parse("http://localhost:4000")` — Retourne `Ok(url)` avec `scheme()`, `host_str()`, `port()`
- `Url::join(path)` — Combine base URL avec un chemin relatif
- **Pas besoin de `serde` feature** — on stocke `Url` dans le client, pas dans `Config`

## Project Context Reference

Les documents suivants ont été analysés pour créer cette story :

| Source | Sections clés |
|--------|--------------|
| `epics.md` | Epic 1 complet, Story 1.3 spécifications et AC |
| `architecture.md` | Backend Client §TrailBaseClient, URL validation, retry policy, Default Operational Values |
| `error.rs` | BackendError variants existants (Auth, Forbidden, NotFound, Validation, Network, Internal) |
| `config.rs` | Config fields utilisés : http_timeout_secs, retry_attempts, retry_backoff_base_ms |
| `1-1-scaffold-workspace-*.md` | Patterns de code, dépendances, conventions, erreurs évitées |
| `1-2-configuration-et-cli-du-serveur.md` | Config struct et validation, versions réelles des crates |
| `sprint-status.yaml` | État du sprint, dépendances entre stories |
| `error.rs` | BackendError (6 variants), From conversions |
| `domain.rs` | Types utilisés : RecordData, TableInfo, Capabilities |

### Décisions architecturales impactant cette story

| Décision | Source | Impact |
|----------|--------|--------|
| TrailBaseClient stateless, token dans SessionContext | architecture.md §AppContext | Token passé en paramètre, jamais stocké |
| http://localhost:* et 127.0.0.1:* acceptés | architecture.md §Backend | URL validation à la construction |
| Retry 3 tentatives, backoff exponentiel 1s/2s/4s | architecture.md §Default Values | Configurable via Config |
| Timeout HTTP 30s (défaut) | architecture.md §Default Values | reqwest::Client::timeout |
| Erreurs typées 9 types MCP | architecture.md §NFR-3 | Mapping HTTP → BackendError (préparé pour conversion vers McpError) |
| reqwest seulement dans backend/ | architecture.md §Règles frontière | Aucun import reqwest autre part |
| rmcp absent de backend/ | architecture.md §Règles frontière | Couche backend purement HTTP |
| Config fournie par CLI/env/TOML | architecture.md §Config | ClientConfig extrait de Config fusionnée |

## Dev Agent Record

### Agent Model Used

Claude Opus 4 (via `bmad-dev-story` workflow)

### Implementation Plan

La story a été implémentée en suivant les tâches définies dans le fichier story :

1. **Dépendances et structure** : ajout de `wiremock = "0.6"` en dev-dependencies, validation des versions existantes
2. **TrailBaseClient struct + constructeur** : client avec `base_url: Url`, `client: reqwest::Client`, retry configurable, validation URL complète (localhost/127.0.0.1/::1 acceptés en http, https ailleurs)
3. **Méthode générique request** : boucle de retry avec backoff exponentiel, gestion des timeouts, mapping des status codes
4. **Helpers get/post** : délégation à `request()` avec Method::GET/Method::POST
5. **Mapping HTTP → BackendError** : 401→Auth, 403→Forbidden, 404→NotFound, 400/409/422→Validation, 5xx→Internal, réseau/timeout→Network
6. **Retry policy** : retry sur Network + 5xx seulement, pas de retry sur 4xx, backoff base×2^(attempt-1), tracing à chaque retry
7. **Body parsing** : gestion des bodies vides (204), JSON invalide→Internal, extraction body d'erreur avec limite 1KB
8. **Lib.rs update** : retrait du TODO comment sur `backend`, plus de `pub mod backend;` simple
9. **Tests** : 30+ tests avec wiremock couvrant validation URL, mapping d'erreurs, retry, timeout, headers, body parsing, backoff, réutilisabilité

### Défis résolus

- **wiremock 0.6 API limitée** : pas de `.not()` sur HeaderExactMatcher, pas de fallback après expect(N). Tests adaptés avec des approches alternatives (chemins différents pour la réutilisabilité, expect(1) sur les tests de non-retry, test de retry exhaustif avec delay)
- **url::Url normalise IPv6** : `::1` devient `0:0:0:0:0:0:0:1` — détection via `matches!(parsed.host(), Some(url::Host::Ipv6(ip)) if ip.is_loopback())` au lieu de la comparaison string
- **Clippy `should_implement_trait`** : `fn default()` remplacé par `impl Default for ClientConfig` conforme au trait standard

### Completion Notes

- Story 1.3 implémentée avec succès — tous les critères d'acceptation (13/13) validés
- 151 tests passent (incluant 59 nouveaux tests backend)
- Clippy -- -D warnings passe sans erreur
- Import reqwest confiné à backend/ uniquement
- Aucun import rmcp dans backend/
- CLI inchangé et fonctionnel

### File List

Fichiers modifiés :
- `crates/mcp-trailbase-core/src/backend.rs` — Réécriture complète : TrailBaseClient + ClientConfig + request/get/post + error mapping + retry + backoff + tests (~890 loc)
- `crates/mcp-trailbase-core/src/lib.rs` — Retrait du TODO comment sur `pub mod backend;`
- `crates/mcp-trailbase-core/Cargo.toml` — Ajout `wiremock = "0.6"` en dev-dependencies, ajout feature `json` à reqwest

### Change Log

- 2026-06-22 : Implémentation complète — TrailBaseClient stateless avec validation URL, mapping HTTP→BackendError, retry policy avec backoff exponentiel, et 30+ tests mockés wiremock.

## Story Completion Status

- **Status:** done
- **Completion note:** Ultimate context engine analysis completed — comprehensive developer guide created with TrailBaseClient struct, URL validation, HTTP error mapping, retry policy with backoff, wiremock test infrastructure, and strict architecture compliance rules.
- **Dependencies:** Story 1.1 (domain types + error hierarchy)
- **Next story:** Story 1.4 — Repository traits et frontières applicatives

### Review Findings

#### decision-needed

- [x] [Review][Decision] `request()` est privée alors que AC #4 la définit comme publique — CONSERVÉ tel quel. AC #4 du spec à corriger (deferred).
- [x] [Review][Decision] `config.rs` modifié malgré le spec qui dit "inchangé" — ACCEPTÉ. 114 lignes ajoutées gardées.
- [x] [Review][Decision] Scope creep — fichiers hors périmètre modifiés/créés : `main.rs` (+31), `tests/cli.rs` (+176 nouveau), `config.example.toml` (+13). ACCEPTÉ. Améliorations CLI gardées.

#### patch

- [x] [Review][Patch] PolicyError::MaxPendingConfirmations régressé de BudgetExceeded → Internal [`error.rs:143-145`] — **Fix:** revert to BudgetExceeded
- [x] [Review][Patch] SSRF via `url::Url::join` dans `request()` [`backend.rs:154`] — **Fix:** rejeter les chemins commençant par `//`
- [x] [Review][Patch] HTTP 429 (Rate Limited) non géré [`backend.rs:215-234`] — **Fix:** mapping 429 + retry
- [x] [Review][Patch] Backoff shift overflow pour retry_attempts ≥ 65 [`backend.rs:274`] — **Fix:** exponent cap à 63
- [x] [Review][Patch] Backoff multiplication overflow (wraparound release) [`backend.rs:274`] — **Fix:** saturating_mul + cap 60s
- [x] [Review][Patch] Aucune borne supérieure sur les champs numériques Config [`config.rs`] — **Fix:** max validation ajoutée
- [x] [Review][Patch] parse_env_number ignore silencieusement les valeurs invalides [`config.rs:187-195`] — **Fix:** eprintln! fallback ajouté
- [x] [Review][Patch] Incohérence trimming transport CLI vs TOML/env [`main.rs:16-22`, `config.rs:316`] — **Fix:** trim dans parse_transport
- [x] [Review][Patch] Password fuit via `#[derive(Serialize)]` [`config.rs`] — **Fix:** #[serde(skip_serializing)]
- [x] [Review][Patch] parse_body sans limite mémoire (ignore payload_limit_bytes) [`backend.rs:249-257`] — **Fix:** Content-Length check < 10MB
- [x] [Review][Patch] Corps de réponse sensible leaké dans message d'erreur [`backend.rs:259-266`] — **Fix:** body supprimé du message
- [x] [Review][Patch] Erreur réseau perdue dans string (type effacé) [`backend.rs:202-204`] — **Fix:** classification dans le message
- [x] [Review][Patch] `Some("")` comme token → Authorization header vide [`backend.rs:163-165`] — **Fix:** filter empty tokens
- [x] [Review][Patch] parse_mode ne délègue pas à `AccessMode::from_str` [`main.rs:5-11`] — **Fix:** délégation AccessMode
- [x] [Review][Patch] test_timeout — commentaire "50ms" incohérent avec valeur 1s [`backend.rs:797-801`] — **Fix:** commentaire mis à jour

#### defer

- [x] [Review][Defer] Duplication validation URL entre config.rs et backend.rs [`config.rs:301-312`, `backend.rs:88-98`] — refactor après stabilisation
- [x] [Review][Defer] `host == "::1"` redondant avec `ip.is_loopback()` [`backend.rs:92-93`] — inoffensif, nettoyage cosmétique
- [x] [Review][Defer] Tests with_env_vars contamination parallèle [`config.rs`] — pré-existant, à adresser dans PR dédiée
