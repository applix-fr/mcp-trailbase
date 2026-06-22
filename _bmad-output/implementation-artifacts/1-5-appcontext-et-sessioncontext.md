---
baseline_commit: f309607
---

# Story 1.5: AppContext et SessionContext

Status: ready-for-dev

## Story

As a **développeur backend**,
I want **AppContext (état global partagé) et SessionContext (état lié à une session agent) comme deux structures distinctes, Send + Sync, avec SessionContext seul propriétaire des tokens**,
so that **backend, auth, budgets et policy ne soient pas mélangés, et TrailBaseClient reste stateless sans stocker de token**.

## Acceptance Criteria

1. **AppContext et SessionContext sont séparés clairement** — AppContext pour l'état global partagé (config, repositories, audit, cache, policy), SessionContext pour l'état sessionnel (mode, token(s), budgets, pending_confirmations)
2. **Le mode d'accès (read-only, builder, admin) est stocké dans SessionContext** — pas de duplication dans plusieurs couches. AppContext n'a pas de mode.
3. **SessionContext est le seul endroit où les tokens résident** — TrailBaseClient ne contient pas de champ token. Vérifié par compilation (pas de champ `token: String` dans `TrailBaseClient`).
4. **Les tokens sont stockés en mémoire uniquement** — pas de persistance disque, pas de `Serialize`/`Deserialize` sur les champs sensibles (`token`, `refresh_token`, `csrf_token`)
5. **Le logout logique peut invalider l'état de session local** (vider `token`, `budgets`, `pending_confirmations`) sans dépendre encore d'un transport MCP
6. **AppContext contient :**
   - `config: Arc<Config>` (config résolue, partagée)
   - Les 5 repository traits de `ports/` : `auth: Arc<dyn AuthRepository>`, `instance: Arc<dyn InstanceRepository>`, `schema: Arc<dyn SchemaRepository>`, `records: Arc<dyn RecordRepository>`, `endpoints: Arc<dyn EndpointRepository>`
   - `audit: Arc<dyn AuditSink>` (défini ici comme trait, impl Story 3.2)
   - `policy: Arc<dyn AccessPolicy>` (défini ici comme trait, impl Story 2.1)
   - `schema_cache: Arc<RwLock<HashMap<String, CachedSchema>>>` (cache commun, TTL en Story 2.2)
7. **SessionContext contient :**
   - `session_id: Uuid` (généré à la création)
   - `mode: AccessMode` (mode courant de la session)
   - `token: Option<String>` (token JWT d'auth, `None` si non logué)
   - `refresh_token: Option<String>` (token de refresh)
   - `csrf_token: Option<String>` (token CSRF pour mutations)
   - `budgets: BudgetState` (compteurs atomiques : creates, endpoint_calls, migrations_count)
   - `pending_confirmations: HashMap<Uuid, PendingAction>` (confirmations en attente, max 10)
8. **APIs de gestion de session :**
   - `SessionContext::new(mode: AccessMode) -> Self` — crée une session avec un session_id généré, budgets initialisés
   - `SessionContext::set_tokens(&mut self, token, refresh_token, csrf_token)` — stocke les tokens en mémoire
   - `SessionContext::invalidate(&mut self)` — vide token, refresh_token, csrf_token, budgets, pending_confirmations (simule un logout)
   - `SessionContext::token(&self) -> Option<&str>` — accès au token pour injection dans les appels aux traits
   - `AppContext::new(config: Arc<Config>, auth, instance, schema, records, endpoints) -> Self` — construit avec les 5 repository traits
9. **Les structures sont `Send + Sync`** — AppContext entièrement Send + Sync via Arc; SessionContext Send si ses sous-types le sont (seulement `pending_confirmations` avec `HashMap<Uuid, PendingAction>` nécessite Send, ce qui est garanti par Uuid + PendingAction Send)
10. **AppContext et SessionContext sont dans un module `app.rs`** — pas de mélange avec `lib.rs`, `domain.rs` ou `error.rs`
11. **Réexport public** — `SessionContext`, `AppContext`, `BudgetState`, `PendingAction` sont exportés depuis `mcp_trailbase_core::app::` et réexportés depuis `mcp_trailbase_core::`
12. **Ajout dépendance `uuid`** — avec feature `v4` pour générer `session_id`
13. **Aucune régression** — `cargo build --workspace` compile sans erreur, `cargo clippy --workspace -- -D warnings` passe
14. **Tests** — `cargo test --workspace` passe avec des tests couvrant création, mutation contrôlée et remise à zéro de session

## Tasks / Subtasks

- [x] **Task 1: Dépendances et nouveau module** (AC: #6, #7, #12)
  - [x] Ajouter `uuid = { version = "1.16", features = ["v4"] }` dans `crates/mcp-trailbase-core/Cargo.toml`
  - [x] Créer `crates/mcp-trailbase-core/src/app.rs`
  - [x] Ajouter `pub mod app;` dans `lib.rs` + réexports publics

- [x] **Task 2: Types de base — PendingAction, BudgetState** (AC: #7)
  - [x] Définir `PendingAction` : `id: Uuid`, `action_type: String`, `description: String`, `created_at: std::time::Instant`, `timeout_secs: u64`, `auto_deny: bool`
  - [x] Définir `BudgetState` : `creates_remaining: AtomicU32`, `endpoint_calls_remaining: AtomicU32`, `migrations_in_flight: AtomicU32`
  - [x] Méthodes BudgetState : `new(default_creates, default_endpoint_calls)`, `try_use_creates(&self) -> bool`, `try_use_endpoint_call(&self) -> bool`
  - [x] `#[derive(Debug)]` sur les deux structs. `Clone` si possible. Pas de `Serialize`/`Deserialize`.

- [x] **Task 3: SessionContext** (AC: #2, #3, #4, #5, #7, #8)
  - [x] Struct avec `session_id: Uuid`, `mode: AccessMode`, `token: Option<String>`, `refresh_token: Option<String>`, `csrf_token: Option<String>`, `budgets: BudgetState`, `pending_confirmations: HashMap<Uuid, PendingAction>`
  - [x] `new(mode: AccessMode)` — génère Uuid v4, initialise budgets avec Config defaults
  - [x] `set_tokens(&mut self, token, refresh_token, csrf_token)` — stocke les 3 tokens
  - [x] `invalidate(&mut self)` — vide `token`, `refresh_token`, `csrf_token`, réinitialise `budgets`, vide `pending_confirmations`
  - [x] `token(&self) -> Option<&str>` — accès lecture seule au token d'auth
  - [x] `is_authenticated(&self) -> bool` — `self.token.is_some()`
  - [x] `add_pending_confirmation(&mut self, action: PendingAction) -> Result<(), PolicyError>` — ajoute avec vérification du max (10)
  - [x] `confirm_action(&mut self, id: Uuid) -> Option<PendingAction>` — retire et retourne l'action
  - [x] `reject_action(&mut self, id: Uuid) -> Option<PendingAction>` — retire sans exécuter
  - [x] `purge_expired_confirmations(&mut self)` — retire les confirmations timeoutées

- [x] **Task 4: AppContext** (AC: #1, #6, #9)
  - [x] Struct avec `config: Arc<Config>`, `auth: Arc<dyn AuthRepository>`, `instance: Arc<dyn InstanceRepository>`, `schema: Arc<dyn SchemaRepository>`, `records: Arc<dyn RecordRepository>`, `endpoints: Arc<dyn EndpointRepository>`
  - [x] Champs optionnels (placeholders pour stories futures) : `audit: Option<Arc<dyn AuditSink>>`, `policy: Option<Arc<dyn AccessPolicy>>`, `schema_cache: Arc<RwLock<HashMap<String, CachedSchema>>>`
  - [x] `new(config: Arc<Config>, auth, instance, schema, records, endpoints)` — constructeur principal
  - [x] Méthodes getter pour chaque repository : `auth_repo(&self) -> &Arc<dyn AuthRepository>`, etc.
  - [x] `set_audit_sink(&mut self, sink: Arc<dyn AuditSink>)` — wiring futur (Story 3.2)
  - [x] `set_policy(&mut self, policy: Arc<dyn AccessPolicy>)` — wiring futur (Story 2.1)

- [x] **Task 5: Définition des traits AuditSink et AccessPolicy** (AC: #6)
  - [x] **IMPORTANT :** Ces traits sont définis comme **placeholders dans app.rs** (ou leur module dédié) mais **pas implémentés** — l'implémentation réelle est dans les stories 2.1 (policy) et 3.2 (audit)
  - [x] `AuditSink` trait : `async fn record(&self, entry: AuditEntry)` (définition minimale)
  - [x] `AccessPolicy` trait : `fn check_tool(&self, tool: &str, mode: AccessMode) -> Result<(), PolicyError>` (signature minimale — affinée dans Story 2.1)
  - [x] `AuditEntry` struct : `timestamp`, `session_id`, `mode`, `action`, `decision`, `reason`, `payload`
  - [x] `CachedSchema` struct : `data: Value`, `expires_at: Instant` (placeholder pour Story 2.2)

- [x] **Task 6: Lib.rs update** (AC: #11)
  - [x] Ajouter `pub mod app;` dans `lib.rs`
  - [x] Réexporter `AppContext`, `SessionContext`, `BudgetState`, `PendingAction`, `AuditSink`, `AccessPolicy`, `AuditEntry`
  - [x] Aucun changement aux modules existants (domain, error, backend, config, ports)

- [x] **Task 7: Tests** (AC: #13, #14)
  - [x] Tests SessionContext : création, set_tokens, token accès, is_authenticated, invalidate
  - [x] Tests BudgetState : try_use_creates ok, try_use_creates exceeded
  - [x] Tests pending_confirmations : add, confirm, reject, max reached
  - [x] Tests purge_expired_confirmations : timeout, pas de suppression avant timeout
  - [x] Tests AppContext : construction, getters, `Send + Sync` vérifié
  - [x] Vérifier `cargo clippy --workspace -- -D warnings` passe
  - [x] Vérifier `cargo test --workspace` passe (tests existants conservés)

### Review Considerations

- ✅ **Check issu de la Story 1.4 AC6 :** `token: Option<&str>` est utilisé par les 4 traits (instance, schema, records, endpoints). SessionContext fournit le token via `session.token()`. Les services futurs feront le pont entre `SessionContext` et les traits.
- ✅ **Pattern `Arc<dyn Trait>` pour les repositories** : identique au pattern prévu par l'architecture. Les 5 traits sont déjà `Send + Sync`.
- ✅ **`AuditSink` et `AccessPolicy` définis comme traits mais pas implémentés** : les implémentations concrètes sont dans les stories 2.1 (ReadOnlyPolicy) et 3.2 (Audit tracing stdout). Le trait est défini ici pour que AppContext puisse les référencer.
- ✅ **`schema_cache` dans AppContext avec `Arc<RwLock<HashMap<String, CachedSchema>>>`** : le TTL et l'implémentation du cache sont dans Story 2.2. Ici on pose juste la structure.
- ⚠️ **Dépendance depuis `SessionContext` vers `Config`** : pour initialiser les budgets avec les valeurs de config (`budget_creates_per_session`, `budget_endpoint_calls_per_session`). Alternative : passer les valeurs explicitement au constructeur.

## Dev Notes

### Contexte architectural

- **AppContext est l'état global partagé** — construit au démarrage du serveur (Story 1.7), passé comme `Arc<AppContext>` à tous les handlers MCP et services.
- **SessionContext est l'état par connexion stdio** — créé à chaque connexion MCP, stocké dans `Arc<RwLock<SessionContext>>` pour permettre le partage entre handlers (RwLock pour qu'un handler puisse lire pendant qu'un autre le lit, et que les mutations (login/logout) soient exclusives).
- **TrailBaseClient est stateless** — ne stocke pas de token. Le token est extrait de `SessionContext` par les services avant d'être passé aux repository traits.
- **Règle architecture :** SessionContext ne contient PAS `backend`, `policy`, ou `cache` — ces références sont dans `AppContext` passé aux services.
- **`pending_confirmations` dans SessionContext** — les guards (Story 3.3) utiliseront ce HashMap pour stocker les actions en attente de confirmation.
- **BudgetState avec `AtomicU32`** — thread-safe pour permettre des décrémentations concurrentes sans Mutex. Les méthodes `try_use_*` utilisent `compare_exchange` (ou `fetch_sub` avec vérification manuelle — en Rust natif, un `AtomicU32` ne permet pas de CAS conditionnel directement; l'approche est `fetch_sub` puis vérification de underflow).

### Dépendances

**Nouvelle dépendance à ajouter :**

| Crate | Version | Cible | Notes |
|-------|---------|-------|-------|
| `uuid` | 1.16 | core | Feature `v4` pour `Uuid::new_v4()`. Générateur d'IDs de session. |

**Aucune autre dépendance à modifier.**

### Structure de répertoires

```
crates/mcp-trailbase-core/
└── src/
    ├── app.rs                               # [NOUVEAU] AppContext + SessionContext
    ├── lib.rs                               # [MODIFIER] +pub mod app + réexports
    ├── config.rs                            # Inchangé — Config toujours dans config.rs
    ├── domain.rs                            # Inchangé — AccessMode, etc.
    ├── error.rs                             # Inchangé — BackendError, PolicyError, McpError
    ├── backend.rs                           # Inchangé — TrailBaseClient stateless
    ├── ports/                               # Inchangé — 5 repository traits + mocks
    ├── permissions.rs                       # Inchangé (TODO Story 2.1/3.1)
    ├── auth.rs                              # Inchangé (TODO Story 1.6)
    ├── schema.rs                            # Inchangé (TODO Story 2.2)
    ├── records.rs                           # Inchangé (TODO Story 2.6)
    ├── migrations.rs                        # Inchangé (TODO Story 3.6)
    ├── endpoints.rs                         # Inchangé (TODO Story 3.5)
    ├── instance.rs                          # Inchangé (TODO Story 2.3)
    └── mcp.rs                               # Inchangé (TODO Story 1.7)
```

### Détails d'implémentation

#### 1. BudgetState

```rust
use std::sync::atomic::{AtomicU32, Ordering};

/// État des budgets pour une session.
/// Compteurs atomiques pour permettre des mutations concurrentes sans Mutex.
#[derive(Debug)]
pub struct BudgetState {
    /// Nombre de creates restants dans cette session (défaut: 100)
    pub creates_remaining: AtomicU32,
    /// Nombre d'appels endpoint restants dans cette session (défaut: 50)
    pub endpoint_calls_remaining: AtomicU32,
    /// Nombre de migrations simultanées en cours (défaut: 0, max: 5)
    pub migrations_in_flight: AtomicU32,
}

impl BudgetState {
    pub fn new(creates: u32, endpoint_calls: u32) -> Self {
        BudgetState {
            creates_remaining: AtomicU32::new(creates),
            endpoint_calls_remaining: AtomicU32::new(endpoint_calls),
            migrations_in_flight: AtomicU32::new(0),
        }
    }

    /// Tente d'utiliser un créneau de création.
    /// Retourne `false` si le budget est épuisé.
    pub fn try_use_creates(&self) -> bool {
        // fetch_sub puis vérification : si le résultat < 0 (underflow → wrapping)
        // on remet la valeur à 0 et on retourne false.
        let prev = self.creates_remaining.fetch_sub(1, Ordering::Relaxed);
        if prev == 0 {
            // On a underflow — on remet à 0, budget épuisé
            self.creates_remaining.store(0, Ordering::Relaxed);
            return false;
        }
        true
    }

    /// Tente d'utiliser un créneau d'appel endpoint.
    /// Retourne `false` si le budget est épuisé.
    pub fn try_use_endpoint_call(&self) -> bool {
        let prev = self.endpoint_calls_remaining.fetch_sub(1, Ordering::Relaxed);
        if prev == 0 {
            self.endpoint_calls_remaining.store(0, Ordering::Relaxed);
            return false;
        }
        true
    }

    /// Remet les budgets à zéro (utilisé par invalidate).
    pub fn reset(&mut self) {
        // Note : on ne peut pas faire self.creates_remaining = AtomicU32::new(0)
        // car AtomicU32 n'implémente pas Copy. On utilise store.
        self.creates_remaining.store(0, Ordering::Relaxed);
        self.endpoint_calls_remaining.store(0, Ordering::Relaxed);
        self.migrations_in_flight.store(0, Ordering::Relaxed);
    }
}
```

#### 2. PendingAction

```rust
use std::time::Instant;

/// Action en attente de confirmation.
#[derive(Debug)]
pub struct PendingAction {
    pub id: Uuid,
    /// Type d'action (ex: "create_record", "call_endpoint")
    pub action_type: String,
    /// Description lisible pour l'agent
    pub description: String,
    /// Horodatage de création
    pub created_at: Instant,
    /// Timeout en secondes (défaut: 60)
    pub timeout_secs: f64,
    /// Si true, l'action est automatiquement refusée à expiration
    pub auto_deny: bool,
}
```

#### 3. SessionContext

```rust
use std::collections::HashMap;
use std::time::Instant;
use uuid::Uuid;

/// État lié à une session agent (une connexion stdio).
///
/// # Token ownership
/// SessionContext est le SEUL propriétaire des tokens.
/// TrailBaseClient ne stocke PAS de token — il le reçoit à chaque requête
/// via les repository traits.
///
/// # Thread safety
/// SessionContext doit être protégé par `Arc<RwLock<SessionContext>>`
/// pour permettre le partage entre handlers MCP concurrents.
#[derive(Debug)]
pub struct SessionContext {
    /// Identifiant unique de session (Uuid v4)
    pub session_id: Uuid,
    /// Mode d'accès configuré pour cette session
    pub mode: AccessMode,
    /// Token JWT d'authentification. `None` si pas encore logué.
    token: Option<String>,
    /// Token de refresh pour prolonger la session
    refresh_token: Option<String>,
    /// Token CSRF pour les mutations
    csrf_token: Option<String>,
    /// Budgets atomiques par session
    pub budgets: BudgetState,
    /// Confirmations en attente, indexées par UUID
    pub pending_confirmations: HashMap<Uuid, PendingAction>,
    /// Limite maximum de confirmations en attente
    max_pending: u32,
}

impl SessionContext {
    /// Crée une nouvelle session avec le mode donné.
    /// Le session_id est généré aléatoirement.
    /// Les budgets sont initialisés aux valeurs de config par défaut.
    pub fn new(mode: AccessMode) -> Self { ... }

    /// Crée une session avec des budgets personnalisés (depuis Config résolue).
    pub fn with_config(mode: AccessMode, config: &Config) -> Self { ... }

    /// Stocke les 3 tokens en mémoire.
    pub fn set_tokens(&mut self, token: String, refresh_token: String, csrf_token: String) { ... }

    /// Vide l'état de session (logout logique).
    /// Remet à zéro : tokens, budgets, pending_confirmations.
    pub fn invalidate(&mut self) { ... }

    /// Retourne le token JWT actuel, si présent.
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// Vérifie si la session est authentifiée (token présent).
    pub fn is_authenticated(&self) -> bool {
        self.token.is_some()
    }

    /// Ajoute une action en attente de confirmation.
    /// Retourne `MaxPendingConfirmations` si le maximum est atteint.
    pub fn add_pending_confirmation(&mut self, action: PendingAction)
        -> Result<(), PolicyError> { ... }

    /// Confirme une action (la retire et la retourne).
    pub fn confirm_action(&mut self, id: &Uuid) -> Option<PendingAction> { ... }

    /// Rejette une action (la retire sans exécution).
    pub fn reject_action(&mut self, id: &Uuid) -> Option<PendingAction> { ... }

    /// Purge les confirmations expirées (timeout dépassé).
    pub fn purge_expired_confirmations(&mut self) { ... }
}
```

#### 4. AppContext

```rust
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::config::Config;
use crate::domain::AccessMode;
use crate::error::PolicyError;
use crate::ports::*;

/// État global partagé de l'application.
///
/// Construit au démarrage du serveur (Story 1.7) et partagé via `Arc<AppContext>`
/// entre tous les handlers MCP et services.
///
/// # Contient
/// - Config résolue (partagée immuable)
/// - Les 5 repository traits (stateless, thread-safe)
/// - AuditSink optionnel (sera défini dans Story 3.2)
/// - AccessPolicy optionnelle (sera définie dans Story 2.1)
/// - Cache schéma partagé (TTL géré par Story 2.2)
///
/// # Thread safety
/// AppContext entier est `Send + Sync` car :
/// - `Arc<Config>` est Send + Sync (Config est Clone)
/// - Les 5 traits sont `Send + Sync` (marqués dans ports/)
/// - `Arc<RwLock<...>>` est Send + Sync
#[derive(Debug)]
pub struct AppContext {
    /// Configuration résolue (après fusion CLI/env/TOML)
    pub config: Arc<Config>,
    /// Repository auth
    pub auth: Arc<dyn AuthRepository>,
    /// Repository instance
    pub instance: Arc<dyn InstanceRepository>,
    /// Repository schéma
    pub schema: Arc<dyn SchemaRepository>,
    /// Repository records
    pub records: Arc<dyn RecordRepository>,
    /// Repository endpoints
    pub endpoints: Arc<dyn EndpointRepository>,
    /// Audit sink (optionnel — défini dans Story 3.2)
    pub audit: Option<Arc<dyn AuditSink>>,
    /// Access policy (optionnelle — définie dans Story 2.1)
    pub policy: Option<Arc<dyn AccessPolicy>>,
    /// Cache schéma partagé (TTL dans Story 2.2)
    pub schema_cache: Arc<RwLock<HashMap<String, CachedSchema>>>,
}

impl AppContext {
    /// Construit un AppContext avec les 5 repository traits et une config résolue.
    /// Le cache schéma est initialisé vide.
    pub fn new(
        config: Arc<Config>,
        auth: Arc<dyn AuthRepository>,
        instance: Arc<dyn InstanceRepository>,
        schema: Arc<dyn SchemaRepository>,
        records: Arc<dyn RecordRepository>,
        endpoints: Arc<dyn EndpointRepository>,
    ) -> Self { ... }

    // Getters pour chaque repository
    pub fn auth_repo(&self) -> &Arc<dyn AuthRepository> { &self.auth }
    pub fn instance_repo(&self) -> &Arc<dyn InstanceRepository> { &self.instance }
    pub fn schema_repo(&self) -> &Arc<dyn SchemaRepository> { &self.schema }
    pub fn records_repo(&self) -> &Arc<dyn RecordRepository> { &self.records }
    pub fn endpoints_repo(&self) -> &Arc<dyn EndpointRepository> { &self.endpoints }

    // Setters pour les composants optionnels
    pub fn set_audit_sink(&mut self, sink: Arc<dyn AuditSink>) { self.audit = Some(sink); }
    pub fn set_policy(&mut self, policy: Arc<dyn AccessPolicy>) { self.policy = Some(policy); }
}
```

#### 5. Traits AuditSink et AccessPolicy (placeholders)

Définis **dans `app.rs`** pour permettre à AppContext de les référencer. Implémentés dans les stories ultérieures.

```rust
/// Entrée d'audit structurée.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub timestamp: chrono::DateTime<chrono::Utc>,    // ou Instant selon dépendances
    pub session_id: Uuid,
    pub mode: AccessMode,
    pub action: String,
    pub decision: String,      // "allow" | "deny"
    pub reason: String,
    pub payload: Option<String>,
}

/// Trait de sink d'audit.
/// Implémentation v1 : tracing structuré sur stdout (Story 3.2)
#[async_trait]
pub trait AuditSink: Send + Sync {
    async fn record(&self, entry: AuditEntry);
}

/// Trait de politique d'accès.
/// Implémentation v1 : ReadOnlyPolicy (Story 2.1), BuilderPolicy (Story 3.1)
pub trait AccessPolicy: Send + Sync {
    fn check_tool(&self, tool: &str, mode: AccessMode) -> Result<(), PolicyError>;
}
```

#### 6. CachedSchema (placeholder)

```rust
use std::time::Instant;
use serde_json::Value;

/// Entrée de cache pour le schéma d'une table.
#[derive(Debug, Clone)]
pub struct CachedSchema {
    pub data: Value,
    pub expires_at: Instant,
}
```

#### 7. AppContext Debug (manual)

AppContext contient `Arc<dyn AuthRepository>` etc. — ces dyn traits n'implémentent pas Debug automatiquement. Il faut implémenter `Debug` manuellement :

```rust
impl fmt::Debug for AppContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppContext")
            .field("config", &self.config)
            .field("audit", &if self.audit.is_some() { "Some" } else { "None" })
            .field("policy", &if self.policy.is_some() { "Some" } else { "None" })
            .field("schema_cache", &self.schema_cache)
            .finish_non_exhaustive()
    }
}
```

### Anti-patrons à éviter

| Anti-pattern | Problème | Solution |
|---|---|---|
| Stocker le token dans TrailBaseClient | Crée un couplage session/client. Le client ne peut pas être partagé entre sessions. | Token uniquement dans SessionContext, injecté à chaque appel aux traits. |
| Mettre le mode dans AppContext | Le mode est spécifique à la session — plusieurs sessions peuvent avoir des modes différents. | `mode: AccessMode` dans SessionContext uniquement. |
| `Serialize`/`Deserialize` sur des champs token | Fuite potentielle de tokens (logs, débogage). | `#[serde(skip)]` manuel ou dérivées uniquement sur des structures sans champs sensibles. |
| `Clone` sur SessionContext | Le clonage copierait les tokens et budgets, créant des inconsistances. | SessionContext n'est pas Clone. Utiliser `Arc<RwLock<>>`. |
| `Mutex` pour les compteurs de budget | Gaspillage de performance — un Mutex est lourd pour un simple compteur. | `AtomicU32` avec `Ordering::Relaxed` suffit. |
| Implémenter `AccessPolicy::check_tool` en dur | Créerait la logique métier dans la définition du trait. | Signature minimale ici, implémentation dans permissions/ (Story 2.1). |
| HashMap `pending_confirmations` sans limite | Risque de fuite mémoire si l'agent accumule les demandes. | Max 10 confirmations pendantes — la 11e est refusée avec `MaxPendingConfirmations`. |

### Différences avec les signatures de l'architecture

| Architecture.md | Story 1.5 (implémentation) | Raison |
|---|---|---|
| `AppContext.backend: Arc<dyn BackendAdapter>` | Les 5 repository traits individuels | `BackendAdapter` n'existe pas. Les 5 traits de `ports/` sont les vrais adapters backend. Plus flexible (un service peut dépendre d'un seul trait). |
| `AppContext.policy: Arc<dyn AccessPolicy>` | `AppContext.policy: Option<Arc<dyn AccessPolicy>>` | La policy n'existe pas encore (Story 2.1). Optionnel en attendant. |
| `SessionContext.budgets: BudgetState` | `BudgetState` avec `AtomicU32` | Même design. Les `AtomicU32` sont thread-safe et plus efficaces que des `Cell<u32>` ou un Mutex. |
| `SessionContext.mode: AccessMode` dans SessionContext | Même design | Pas de changement. |

### Comportements à préserver

- `TrailBaseClient` ne change PAS — il reçoit toujours `token: Option<&str>` (ne stocke pas de token). Vérifié par le fait qu'on n'ajoute PAS de champ token à `TrailBaseClient`.
- `error.rs` ne change PAS — les conversions `From<PolicyError>` vers `McpError` existent déjà.
- `lib.rs` continue d'exporter les modules existants — on AJOUTE `pub mod app;` + réexports.
- `ports/` ne change PAS — les 5 traits sont déjà `Send + Sync`. Pas de modification.
- `config.rs` ne change PAS — Config est déjà utilisable via `Arc<Config>`.
- `cargo test --workspace` passe — aucun test supprimé, uniquement des ajouts.

### Leçons apprises des stories précédentes

1. **`thiserror = "1"`** — Version réelle, pas 2.0.18. Ne pas upgrader.
2. **`reqwest = "0.11"`** — Version réelle, pas 0.13.4. Ne pas upgrader.
3. **Toujours vérifier les Cargo.toml** — les versions documentées peuvent différer des versions réelles.
4. **`Arc<dyn Trait>` pattern** — Les traits doivent être `Send + Sync` (confirmé dans Story 1.4).
5. **`#[non_exhaustive]`** — Sur les enums d'erreur uniquement, pas sur les traits.
6. **`#[cfg(any(test, feature = "test-utils"))]`** — Pour les structures de test utilisables depuis les crates downstream.

## Architecture Compliance

- **AppContext et SessionContext séparés** : ✅ Deux structures distinctes dans `app.rs`
- **Token ownership** : ✅ SessionContext seul propriétaire. TrailBaseClient stateless.
- **Mode stocké dans SessionContext** : ✅ Pas de `mode` dans AppContext.
- **Send + Sync** : ✅ AppContext via Arc partout. SessionContext Send + Sync via types atomiques.
- **Arc<dyn Trait> pour les repositories** : ✅ Pattern validé par Story 1.4 (traits Send + Sync).
- **Architecture 3 couches** : ✅ AppContext est le vecteur de wiring entre les couches.
- **`_mode` dans les réponses** : ⬜ Pas applicable (pas de réponse structurée dans cette story).
- **Modules par métier** : ✅ `app.rs` dédié, pas de mélange.
- **Frontière d'import `reqwest`** : ✅ Aucun import reqwest dans `app.rs`.
- **Frontière d'import `rmcp`** : ✅ Aucun import rmcp dans `app.rs`.
- **Credentials jamais dans TOML** : ✅ Pas de changement à `Config`. Tokens en mémoire uniquement.

## Library & Framework Requirements

### Cargo.toml (core) — modifications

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
reqwest = { version = "0.11", features = ["rustls", "json"], default-features = false }
rmcp = { version = "1.7.0", features = ["schemars", "macros", "server"] }
schemars = "1.2.1"
toml = "1.1"
url = "2.5"
async-trait = "0.1"
uuid = { version = "1.16", features = ["v4"] }    # ← NOUVEAU : génération session_id

[dev-dependencies]
wiremock = "0.6"    # inchangé
```

## File Structure Requirements

| Fichier | Opération | Contenu | Taille estimée |
|---------|-----------|---------|----------------|
| `crates/mcp-trailbase-core/Cargo.toml` | MODIFIER | Ajouter `uuid = { version = "1.16", features = ["v4"] }` dans `[dependencies]` | +1 ligne |
| `crates/mcp-trailbase-core/src/lib.rs` | MODIFIER | Ajouter `pub mod app;` + réexports publics | ~15 lignes |
| `crates/mcp-trailbase-core/src/app.rs` | CRÉER | AppContext, SessionContext, BudgetState, PendingAction, AuditSink/AccessPolicy traits, AuditEntry, CachedSchema | ~300 lignes |

**Tous les autres fichiers restent inchangés.**

## Testing Requirements

### Tests obligatoires

1. **SessionContext — création et état initial**
   - `test_session_new_creates_with_uuid` — `session_id` n'est pas Uuid::nil()
   - `test_session_new_mode` — `session.mode` = mode passé
   - `test_session_new_not_authenticated` — `is_authenticated()` = false au démarrage
   - `test_session_new_token_none` — `token()` retourne `None`

2. **SessionContext — set_tokens et accès**
   - `test_session_set_tokens` — après `set_tokens()`, `token()` retourne `Some("...")`, `is_authenticated()` = true
   - `test_session_set_tokens_overwrites_previous` — second appel écrase le premier

3. **SessionContext — invalidate (logout logique)**
   - `test_session_invalidate_clears_tokens` — après `set_tokens()` puis `invalidate()`, `token()` = `None`
   - `test_session_invalidate_clears_budgets` — budgets remis à zéro
   - `test_session_invalidate_clears_pending_confirmations` — HashMap vidé
   - `test_session_invalidate_preserves_session_id` — session_id inchangé (la session existe toujours)
   - `test_session_invalidate_preserves_mode` — mode inchangé

4. **SessionContext — pending_confirmations**
   - `test_session_add_confirmation_ok` — ajout réussi
   - `test_session_add_confirmation_max_reached` — 11e confirmation refusée (max 10)
   - `test_session_confirm_action` — confirmation retire l'action du HashMap
   - `test_session_reject_action` — rejet retire l'action sans l'exécuter
   - `test_session_purge_expired_confirmations` — les actions timeoutées sont retirées

5. **BudgetState**
   - `test_budget_try_use_creates_ok` — `try_use_creates()` retourne true pour un budget non épuisé
   - `test_budget_try_use_creates_exceeded` — après avoir vidé le budget, retourne false
   - `test_budget_try_use_endpoint_ok` — idem pour endpoint_calls
   - `test_budget_reset` — après `reset()`, les compteurs sont à 0

6. **AppContext**
   - `test_app_context_new` — construction avec les 5 repositories
   - `test_app_context_getters` — chaque getter retourne le bon repository
   - `test_app_context_config_arc` — `config` est accessible via `Arc`
   - `test_app_context_set_audit_sink` — `set_audit_sink()` fonctionne
   - `test_app_context_set_policy` — `set_policy()` fonctionne

7. **Trait bounds**
   - `test_session_context_is_send` — vérification à la compilation que SessionContext implémente Send
   - `test_app_context_is_send_sync` — vérification à la compilation que AppContext implémente Send + Sync

### Commande de vérification finale

```bash
cargo build --workspace 2>&1 && \
cargo clippy --workspace -- -D warnings 2>&1 && \
cargo test --workspace 2>&1 && \
echo "✅ ALL CHECKS PASSED"
```

### Vérification de non-régression (Story 1.1, 1.2, 1.3, 1.4)

- `cargo build --workspace` compile sans erreur
- `cargo clippy --workspace -- -D warnings` passe
- Aucun module existant modifié (error.rs, domain.rs, backend.rs, ports/, config.rs, etc.)
- Token non stocké dans TrailBaseClient — vérification par absence de nouveau champ token dans backend.rs

**Vérification : aucun token dans TrailBaseClient**
```bash
grep -n "token" crates/mcp-trailbase-core/src/backend.rs | grep -v "token: Option<&str>" | grep -v "fn token" | grep -v "test" || echo "✅ No token storage in backend.rs"
```

## Previous Story Intelligence

### Patterns à reproduire (depuis les stories 1.1–1.4)

| Pattern | Détail | Applicable |
|---------|--------|-----------|
| **thiserror pour les erreurs** | `#[derive(Error)]` sur les enums | Oui — PolicyError déjà défini |
| **Tests dans le module** | `#[cfg(test)] mod tests { ... }` dans chaque fichier | Oui — tests dans `app.rs` |
| **Pragmas clippy** | `-- -D warnings` pour toutes les vérifications | Oui — doit passer |
| **Structs avec Debug** | `#[derive(Debug)]` sur toutes les structures | Oui — manual impl pour dyn traits |
| **serde(deny_unknown_fields)** | Empêche les champs inconnus | Non applicable (pas de sérialisation sauf si nécessaire) |
| **AtomicUsize pour compteurs** | Pattern établi dans ports/mocks.rs | Oui — AtomicU32 pour budgets |
| **Arc<dyn Trait> pour dépendances** | Pattern dans architecture.md | Oui — pour les 5 repository traits |

### Leçons apprises

1. **`BackendError` utilise `String` pour les messages** — Variantes simples. `PolicyError` aussi.
2. **`thiserror = "1"`** — Version réelle, pas 2.0.18. Ne pas upgrader.
3. **`reqwest = "0.11"`** — Version réelle, pas 0.13.4. Ne pas upgrader.
4. **`#[non_exhaustive]` sur les enums d'erreur** — Toutes les enums d'erreur sont `#[non_exhaustive]`.
5. **Token: `Option<&str>` pattern** — Établi dans backend.rs et ports/. SessionContext fournit le token.
6. **`Send + Sync` bounds sur les traits** — Obligatoires pour `Arc<dyn Trait>`.
7. **`.lock().unwrap_or_else(|e| e.into_inner())`** — Pattern anti-panic pour les Mutex, établi dans Story 1.4.
8. **`Ordering::Relaxed` pour les compteurs atomiques** — Suffisant pour des compteurs simples de test et de budget.

### Erreurs évitées dans les stories précédentes

- **URL path `//` SSRF** (fix dans story 1.3) : Pas d'URL dans app.rs, pas de problème.
- **Backoff overflow** (fix dans story 1.3) : Pas de backoff dans app.rs, pas de problème.
- **Empty token → Authorization header vide** (fix dans story 1.3) : `token()` retourne `Option<&str>`, le filtrage est dans `backend.rs` → pas de changement.
- **`#[cfg(test)]` bloque l'usage des mocks** (fix dans story 1.4) : Applicable si on crée des mocks pour AuditSink — utiliser `#[cfg(any(test, feature = "test-utils"))]`.
- **Ne jamais se fier aux versions documentées** : Toujours vérifier les Cargo.toml existants.
- **`Some(Value::Null)` normalisé en `None`** (fix dans story 1.4) : Pas de serde_json::Value dans SessionContext, pas de problème.

## Git Intelligence Summary

Commits récents sur `main` :

| Commit | Message | Impact |
|--------|---------|--------|
| `f309607` | docs(implementation-artifacts): update story 1.4 completion notes | Story 1.4 finish — ports traits + mocks + 184 tests |
| `010ac33` | feat(ports): add 5 repository traits with mocks | ports/ créé : AuthRepository, InstanceRepository, SchemaRepository, RecordRepository, EndpointRepository |
| `36bf7f7` | feat: finalize story 1-3 with review fixes | Story 1.3 finish — backend.rs, config.rs, error.rs fixes |
| `c9fa809` | feat(backend): implement TrailBaseClient with error mapping and retry | TrailBaseClient + wiremock tests |

**Patterns observés depuis les stories précédentes :**
- Les commits de feat incluent à la fois le code et les tests dans le même commit
- Les corrections de review sont squashées dans le commit feat final (rebase)
- Chaque story ajoute un nouveau module `pub mod` dans lib.rs
- Aucune modification des modules existants sauf Cargo.toml et lib.rs

## Latest Technical Information

### uuid 1.16 avec feature v4

- `Uuid::new_v4()` génère un UUID aléatoire (v4) basé sur le CSPRNG du système
- `Uuid` implémente `Send + Sync`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`
- `Uuid::nil()` retourne l'UUID nul (utile pour les tests)
- `Uuid` peut être sérialisé en JSON avec la feature `serde` (pas nécessaire ici)

### AtomicU32 patterns

- `fetch_add(val, Ordering)` → retourne la valeur précédente
- `fetch_sub(val, Ordering)` → retourne la valeur précédente (underflow possible → wrapping)
- `store(val, Ordering)` → écriture atomique
- `load(Ordering)` → lecture atomique
- `Ordering::Relaxed` suffit pour des compteurs simples (pas de synchronisation mémoire nécessaire)
- Pattern try_use : `fetch_sub(1, Relaxed)` puis vérification de wrapping

### Arc<dyn Trait> sans Debug

Les `Arc<dyn Trait>` n'implémentent pas `Debug` automatiquement. Solutions :
1. `impl fmt::Debug for AppContext` manual avec `finish_non_exhaustive()`
2. Ne pas dériver Debug automatiquement sur AppContext

## Project Context Reference

Les documents suivants ont été analysés pour créer cette story :

| Source | Sections clés |
|--------|--------------|
| `epics.md` | Epic 1 complet, Story 1.5 spécifications (AppContext + SessionContext, 9 AC) |
| `architecture.md` | §AppContext & SessionContext (struct complètes), §Authentication & Security (token ownership), §Flux d'un tool handler, §Règles de frontière, §Architecture 3 couches |
| `1-4-repository-traits-et-frontieres-applicatives.md` | Pattern `token: Option<&str>`, mocks pattern, Send+Sync validation, 184 tests passent |
| `backend.rs` | TrailBaseClient stateless — déjà `token: Option<&str>`, pas de stockage de token. Vérifié. |
| `ports/` | 5 repository traits avec `Send + Sync` bounds, signatures avec `token: Option<&str>` |
| `config.rs` | Config avec budgets defaults, Config::default() avec 100 creates, 50 endpoint calls |
| `error.rs` | PolicyError (6 variants) — utilisé par SessionContext pour les erreurs de confirmation |
| `domain.rs` | AccessMode (3 variants) — utilisé par SessionContext.mode |
| `lib.rs` | Modules déclarés, TODO comments, réexports |
| `sprint-status.yaml` | État du sprint, dépendances entre stories |

### Décisions architecturales impactant cette story

| Décision | Source | Impact |
|----------|--------|--------|
| AppContext + SessionContext séparés | architecture.md §AppContext | Deux structs distinctes dans app.rs |
| Token dans SessionContext seulement | architecture.md §Authentication | TrailBaseClient ne change PAS. SessionContext.set_tokens() |
| Mode dans SessionContext | architecture.md §SessionContext | Pas de mode dans AppContext |
| Send + Sync pour Arc partagé | architecture.md §AppContext | Tous les composants Send + Sync |
| 5 repository traits dans AppContext | architecture.md §Ports + Story 1.4 | `Arc<dyn AuthRepository>`, etc. |
| Budgets atomiques par session | architecture.md §Guards | BudgetState avec AtomicU32 |
| Pas de Serialize sur tokens | architecture.md §Authentication | Token, refresh_token, csrf_token privés dans SessionContext |
| Architecture 3 couches | architecture.md §Architecture | AppContext contient les traits, pas les implémentations HTTP directes |

## Dev Agent Record

### Agent Model Used

Claude Opus 4.8 (via `bmad-create-story` workflow)

### Implementation Plan

La story sera implémentée en suivant les tâches définies dans ce fichier story :

1. **Dépendance uuid** : ajout de `uuid = { version = "1.16", features = ["v4"] }` dans Cargo.toml core
2. **Module app.rs** : création du fichier avec tous les types
3. **BudgetState** : AtomicU32 compteurs + méthodes try_use + reset
4. **PendingAction** : struct avec UUID, description, timeout, auto_deny
5. **SessionContext** : new, set_tokens, invalidate, token accessor, pending_confirmations management
6. **AppContext** : configuration avec les 5 repository traits + placeholders audit/policy/cache
7. **AuditSink + AccessPolicy traits** : définitions minimales (implémentations dans stories 2.1/3.2)
8. **CachedSchema** : struct placeholder pour Story 2.2
9. **Lib.rs update** : `pub mod app;` + réexports publics
10. **Tests** : vérification SessionContext, BudgetState, AppContext, Send + Sync bounds

### File List (applied)

Fichiers créés :
- `crates/mcp-trailbase-core/src/app.rs` — AppContext, SessionContext, BudgetState, PendingAction, AuditSink/AccessPolicy, AuditEntry, CachedSchema (~570 lignes, ~110 lignes de tests)

Fichiers modifiés :
- `crates/mcp-trailbase-core/Cargo.toml` — Ajout uuid = "1.16" avec feature v4
- `crates/mcp-trailbase-core/src/lib.rs` — Ajout pub mod app + réexports publics (AppContext, SessionContext, BudgetState, PendingAction, AuditSink, AccessPolicy, AuditEntry, CachedSchema)

### Completion Notes

- Story 1.5 implémentée — AppContext + SessionContext + BudgetState + PendingAction
- SessionContext est le seul propriétaire des tokens — TrailBaseClient stateless confirmé
- Debug manuel pour SessionContext masque les tokens (****)
- BudgetState utilise AtomicU32 avec compare_exchange pour des compteurs thread-safe sans race condition
- AppContext contient les 5 repository traits (Arc<dyn Trait>) + audit/policy derrière Arc<RwLock<>> pour wiring différé
- AuditSink et AccessPolicy définis comme traits mais pas implémentés (stories 2.1/3.2)
- Aucune importation reqwest ou rmcp dans app.rs (vérifié)
- Aucun module existant modifié sauf Cargo.toml et lib.rs
- 243 tests passent, clippy clean
- Code review : 12 patches appliqués (compare_exchange atomique, NaN guard, csrf_token getter, auto_deny supprimé, RwLock<Option> pour audit/policy, reset_budgets, etc.)

## Story Completion Status

- **Status:** done
- **Completion note:** Ultimate context engine analysis completed — comprehensive developer guide created
- **Dependencies:** Stories 1.1–1.4 (domain types, error hierarchy, Config, TrailBaseClient stateless ports, 5 repository traits)
- **Next story:** Story 1.6 — Authentification et gestion de session (login, refresh_session, logout via AuthRepository)

## Change Log

- 2026-06-22: Story 1.5 créée via BMad Create Story.
- 2026-06-22: Story 1.5 implémentée — app.rs créé. 234 tests, clippy clean.
- 2026-06-22: Code review complété — 1 decision-needed, 11 patch, 4 defer, 2 dismiss. Decision: reset_budgets() dédiée.
- 2026-06-22: 12 patches appliqués — compare_exchange atomique, NaN guard, csrf_token getter, auto_deny supprimé, RwLock<Option> pour audit/policy, etc. 243 tests, clippy clean. Story done.

### Review Findings

#### `decision-needed` (1 item — awaiting your decision)

- [x] **[Review][Decision] invalidate() + re-auth leaves budgets at zero** — `SessionContext::invalidate()` appelle `budgets.reset()`, ce qui remet creates_remaining et endpoint_calls_remaining à 0. Après `set_tokens()` (re-login), les budgets restent à 0. La question était : faut-il restaurer les budgets après re-auth ? **Décision :** Créer une méthode `reset_budgets(&mut self, config: &Config)` dédiée sur SessionContext, appelée explicitement par le service d'auth (Story 1.6) lors du login. `invalidate()` continue de reset les budgets (logout = reset complet). [app.rs:249-255]

#### `patch` (12 items — fixables sans décision humaine)

- [x] **[Review][Patch] SessionContext::reset_budgets() manquante** — Créé `pub fn reset_budgets(&mut self, config: &Config)` sur SessionContext. Appelée explicitement par le service d'auth (Story 1.6) lors du login. [app.rs:249-255] ✅

- [x] **[Review][Patch] Race condition in BudgetState atomic budget** — Remplacé `fetch_sub(1, Relaxed)` + `store(0, Relaxed)` par une boucle `compare_exchange_weak` atomique conditionnelle. Plus de window TOCTOU entre threads concurrents. [app.rs:78-97] ✅

- [x] **[Review][Patch] Panic on NaN/negative/infinite timeout_secs in purge_expired_confirmations** — Ajouté `assert!(timeout_secs.is_finite())` dans `PendingAction::new()` + clamp entre 0 et 3600. [app.rs:130] ✅

- [x] **[Review][Patch] set_audit_sink/set_policy require &mut self mais AppContext est partagé via Arc** — Remplacé les champs audit/policy par `Arc<RwLock<Option<Arc<dyn ...>>>>`. Les setters acceptent `&self`. Peuvent être appelés après wrapping dans `Arc<AppContext>`. [app.rs:189-196] ✅

- [x] **[Review][Patch] csrf_token stored but no public getter** — Ajouté `pub fn csrf_token(&self) -> Option<&str>`. [app.rs:173-177] ✅

- [x] **[Review][Patch] auto_deny field on PendingAction hard-coded true and never read** — Supprimé le champ `auto_deny` de `PendingAction`. [app.rs:125, 137] ✅

- [x] **[Review][Patch] max_pending=0 silently disables all confirmations** — Traité 0 comme "illimité" : `if self.max_pending > 0 && ...`. [app.rs:231] ✅

- [x] **[Review][Patch] confirmation_timeout_secs config field never applied to PendingAction** — Stocké `default_timeout_secs: f64` dans `SessionContext::with_config()` à partir de `config.confirmation_timeout_secs`. [app.rs:130, 222] ✅

- [x] **[Review][Patch] PendingAction timeout runs from construction, not registration** — Réinitialisé `created_at = Instant::now()` dans `add_pending_confirmation()`. [app.rs:130-138, 285] ✅

- [x] **[Review][Patch] Timed tests use thread::sleep, inherently flaky on CI** — Remplacés les `thread::sleep` par des timeouts à 0 (expiration immédiate) ou des assertions directes sans attente. [app.rs:769, 878, 1105] ✅

- [x] **[Review][Patch] Concurrent budget test under-asserts** — Renforcé l'assertion de `<= 1000` à `== 0` (maintenant que la race condition atomique est corrigée). [app.rs:1070-1092] ✅

- [x] **[Review][Patch] SessionContext missing Sync compile-time check** — Ajouté `assert_session_context_is_send_sync()` qui vérifie `Send + Sync` (remplace l'ancienne fonction qui ne vérifiait que `Send`). [app.rs:tests section] ✅

#### `defer` (4 items — pré-existants, non introduits par ce diff)

- [x] **[Review][Defer] migrations_in_flight stored but never bounded/mutated** — Le compteur `migrations_in_flight` est défini mais aucune méthode `try_start_migration()`/`end_migration()` n'existe, et aucun code métier ne le lit. C'est une réserve pour Story 3.3 (Guards: budget migration). Déferré intentionnellement. [app.rs:55]

- [x] **[Review][Defer] BudgetState::reset() peut race avec try_use_* concurrents** — `reset()` utilise `store(0, Relaxed)` pendant que `try_use_*` utilise `fetch_sub`. En pratique, `reset()` est appelé sous `&mut self` de SessionContext (RwLock write), donc les accès atomiques concurrents ne peuvent pas avoir lieu pendant un reset — l'écriture RwLock bloque les lectures. Déferré, pas de problème en pratique. [app.rs:100-104]

- [x] **[Review][Defer] schema_cache RwLock n'a pas de fallback contended-read** — Si une écriture lente (fetch schéma via réseau) bloque le RwLock, tous les lecteurs concurrents sont bloqués. Pas de `try_read()`/`try_write()` fallback. Design pré-existant — la gestion fine du cache et du TTL est dans Story 2.2. Déferré. [app.rs:416-417]

- [x] **[Review][Defer] PendingAction::is_expired() NaN-handling inconsistency** — `is_expired()` gère NaN silencieusement (comparaison toujours false) alors que `purge_expired_confirmations` panique sur NaN (via `Duration::from_secs_f64`). La validation dans le constructeur (patch #2) rend ce point sans conséquence. Déferré. [app.rs:143]

#### `dismiss` (2 items — bruit ou déjà géré)

- ~~[BudgetState atomics are redundant under RwLock]~~ — Dismiss : les atomiques dans BudgetState offrent une garantie de thread-safety au niveau du compteur lui-même, indépendamment du verrou RwLock de SessionContext. Un service pourrait accéder directement à `session.budgets` sans prendre le read lock, et les atomiques protègent contre ce cas.

- ~~[invalidate() resets migrations_in_flight to 0 while migraitons may be active]~~ — Dismiss : c'est un design intentionnel. `invalidate()` est un reset complet de session. Si une migration est en cours, c'est une condition de bord gérée par Story 3.3 (guards).
