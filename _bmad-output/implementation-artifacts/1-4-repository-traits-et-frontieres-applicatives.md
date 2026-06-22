---
baseline_commit: 36bf7f7
---

# Story 1.4: Repository traits et frontières applicatives

Status: done

## Story

As a **développeur backend**,
I want **5 repository traits qui isolent les couches supérieures (services, MCP) de l'implémentation HTTP concrète via TrailBaseClient**,
so that **le code métier et les handlers MCP puissent dépendre d'interfaces stables, sans couplage direct à reqwest ni à TrailBaseClient**.

## Acceptance Criteria

1. **5 traits définis** — AuthRepository, InstanceRepository, SchemaRepository, RecordRepository, EndpointRepository, dans un module `ports/` dédié
2. **Signatures opérationnelles** — Chaque trait expose les méthodes v1 nécessaires à Epic 1 (auth) et aux epics suivants (lecture, écriture, endpoints, schéma) :
   - **AuthRepository** : `login`, `refresh_session`, `logout` — pattern auth-flow : login OBTIENT le token, refresh_session utilise son refresh_token dédié, logout REQUIERT un token actif
   - **InstanceRepository** : `get_instance`
   - **SchemaRepository** : `list_tables`, `get_table`
   - **RecordRepository** : `get`, `list`, `create`, `update`, `delete`
   - **EndpointRepository** : `call`
3. **Contrats d'erreur** — Toutes les méthodes retournent `Result<_, BackendError>`, réutilisant la hiérarchie d'erreurs existante (error.rs)
4. **Aucune dépendance à rmcp** — Les traits n'importent PAS `rmcp` ni aucun type lié au transport MCP
5. **Aucune dépendance à reqwest** — Les traits n'importent PAS `reqwest`. Seuls les types du module `domain` et `BackendError` sont utilisés
6. **Paramètre auth explicite** — Chaque méthode prend `token: Option<&str>` pour l'authentification, SAUF les méthodes d'AuthRepository qui participent au flow d'obtention du token (login sans token, refresh_session avec refresh_token, logout avec token obligatoire)
7. **Traits Send + Sync** — Tous les traits sont `Send + Sync` pour être utilisables depuis Arc dans AppContext
8. **async_trait** — Utiliser `#[async_trait]` pour les méthodes async dans les traits
9. **Mocks testables** — Au moins une implémentation mock/fake simple par trait, permettant de tester les couches supérieures sans HTTP réel
10. **Réexport public** — Les 5 traits sont réexportés depuis `mcp_trailbase_core::ports::` et `mcp_trailbase_core::`
11. **Build + Clippy** — `cargo build --workspace` compile sans erreur ; `cargo clippy --workspace -- -D warnings` passe
12. **Tests** — `cargo test --workspace` passe avec des tests validant le comportement des mocks (retours contrôlés, vérification des appels)

## Tasks / Subtasks

- [x] **Task 1: Dépendance async-trait** (AC: #8)
  - [x] Ajouter `async-trait = "0.1"` dans `crates/mcp-trailbase-core/Cargo.toml`
  - [x] Vérifier que la nouvelle dépendance compile sans conflit

- [x] **Task 2: Module ports/** (AC: #1, #4, #5, #7)
  - [x] Créer `crates/mcp-trailbase-core/src/ports/` avec les 6 fichiers : `mod.rs`, `auth.rs`, `instance.rs`, `schema.rs`, `records.rs`, `endpoints.rs`, `mocks.rs`
  - [x] `mod.rs` : déclarer les sous-modules et réexporter les 5 traits + les mocks (sous `#[cfg(test)]` ou module `mocks`)

- [x] **Task 3: AuthRepository trait** (AC: #2, #3, #6)
  - [x] `login(email: &str, password: &str) -> Result<Value, BackendError>`
  - [x] `refresh_session(refresh_token: &str) -> Result<Value, BackendError>`
  - [x] `logout(token: &str) -> Result<(), BackendError>`

- [x] **Task 4: InstanceRepository trait** (AC: #2, #3, #6)
  - [x] `get_instance(token: Option<&str>) -> Result<Value, BackendError>`

- [x] **Task 5: SchemaRepository trait** (AC: #2, #3, #6)
  - [x] `list_tables(token: Option<&str>) -> Result<Vec<TableInfo>, BackendError>`
  - [x] `get_table(name: &str, token: Option<&str>) -> Result<Value, BackendError>`

- [x] **Task 6: RecordRepository trait** (AC: #2, #3, #6)
  - [x] `get(table: &str, id: &str, token: Option<&str>) -> Result<Value, BackendError>`
  - [x] `list(table: &str, filters: Option<Value>, token: Option<&str>) -> Result<Value, BackendError>`
  - [x] `create(table: &str, data: Value, token: Option<&str>) -> Result<Value, BackendError>`
  - [x] `update(table: &str, id: &str, data: Value, token: Option<&str>) -> Result<Value, BackendError>`
  - [x] `delete(table: &str, id: &str, token: Option<&str>) -> Result<(), BackendError>`

- [x] **Task 7: EndpointRepository trait** (AC: #2, #3, #6)
  - [x] `call(name: &str, payload: Option<Value>, token: Option<&str>) -> Result<Value, BackendError>`

- [x] **Task 8: Mock implementations** (AC: #9)
  - [x] `MockAuthRepository` : `login()` retourne un fixture JSON, `logout()` marque un flag interne
  - [x] `MockInstanceRepository` : `get_instance()` retourne un fixture JSON prédéfini
  - [x] `MockSchemaRepository` : `list_tables()` retourne une liste de `TableInfo` prédéfinie, `get_table()` retourne un fixture ou `NotFound`
  - [x] `MockRecordRepository` : `get()`, `list()`, `create()`, `update()` retournent des fixtures JSON
  - [x] `MockEndpointRepository` : `call()` retourne un fixture JSON prédéfini
  - [x] Chaque mock expose des accesseurs pour vérifier les appels (call count, derniers paramètres)

- [x] **Task 9: Lib.rs update** (AC: #10)
  - [x] Ajouter `pub mod ports;` dans `lib.rs`
  - [x] Réexporter les traits publics depuis `lib.rs` si pertinent
  - [x] Aucun changement aux modules existants (domain, error, backend, config, etc.)

- [x] **Task 10: Tests** (AC: #11, #12)
  - [x] Tests unitaires sur chaque mock : retourner valeur attendue, gérer les erreurs
  - [x] Test de vérification d'appels (call_count) pour chaque mock
  - [x] Vérifier `cargo clippy --workspace -- -D warnings` passe
  - [x] Vérifier `cargo test --workspace` passe (151 tests existants + nouveaux tests ports)

### Review Findings

#### `decision-needed` (2 items — awaiting your decision)

- [x] **[Review][Patch][Spec] AC6 — AuthRepository signatures documentées comme auth-flow pattern** — Résolu par décision de l'auteur : le pattern auth-flow (login sans token, refresh_session avec refresh_token implicite, logout avec token obligatoire) est un design intentionnel. La spec sera ajustée pour préciser que `token: Option<&str>` s'applique aux 4 autres traits. [auth.rs]
- [x] **[Review][Patch] RecordRepository — ajouter `delete()`** — Résolu par décision de l'auteur : ajouter `async fn delete(&self, table: &str, id: &str, token: Option<&str>) -> Result<(), BackendError>` au trait, son mock, et ses tests. [records.rs]

#### `patch` (10 items — fixables sans décision humaine)

- [x] **[Review][Patch] `#[cfg(test)]` bloque l'usage des mocks depuis les crates downstream** — Résolu : remplacé par `#[cfg(any(test, feature = "test-utils"))]` avec feature flag `test-utils` dans Cargo.toml. [ports/mod.rs:14]
- [x] **[Review][Patch] `get_table()` retourne toujours le détail de "users"** — Résolu : le résultat par défaut est désormais `Err(NotFound(...))`. Les tests configurent `get_table_result` explicitement. [mocks.rs:172-176]
- [x] **[Review][Patch] Password non capturé dans MockAuthRepository** — Résolu : documentation ajoutée sur la struct et le module-level doc expliquant la limitation de sécurité. [mocks.rs]
- [x] **[Review][Patch] Token non capturé dans 4/5 mocks** — Résolu : `last_token: Mutex<Option<String>>` ajouté à MockInstanceRepository, MockSchemaRepository, MockRecordRepository, MockEndpointRepository. [mocks.rs]
- [x] **[Review][Patch] `.lock().unwrap()` crée un risque de poison cascade** — Résolu : tous les `.lock().unwrap()` remplacés par `.lock().unwrap_or_else(|e| e.into_inner())`. [mocks.rs]
- [x] **[Review][Patch] `last_table` et `last_id` partagés entre méthodes CRUD** — Résolu : documentation ajoutée sur la struct MockRecordRepository expliquant le comportement de partage. [mocks.rs]
- [x] **[Review][Patch] `logout(token: &str)` — nom de paramètre ambigu** — Résolu : docstring et commentaire de trait ajoutés pour clarifier que c'est le session_token (pas le refresh_token). [auth.rs:17]
- [x] **[Review][Patch] `use super::*` import wildcard dans mocks.rs** — Résolu : remplacé par `use super::{AuthRepository, EndpointRepository, InstanceRepository, RecordRepository, SchemaRepository}`. [mocks.rs:16]
- [x] **[Review][Patch] `Ordering::SeqCst` trop fort pour des compteurs de test** — Résolu : tous les compteurs atomiques utilisent désormais `Ordering::Relaxed`. [mocks.rs]
- [x] **[Review][Patch] Ambiguïté `Some(Value::Null)` vs `None` dans les mocks** — Résolu : `Some(Value::Null)` est normalisé en `None` dans les captures de `filters` et `payload`. [mocks.rs]

#### `defer` (1 item — pré-existant, non introduit par ce diff)

- [x] **[Review][Defer] Pas de validation d'entrée aux frontières des traits** — Les paramètres `&str` (table, id, name) acceptent des chaînes vides sans rejet. La validation appartient à la couche service au-dessus des ports, c'est un choix délibéré de l'architecture hexagonale. [traits: schema.rs, records.rs, endpoints.rs, auth.rs]

#### `dismiss` (1 item)

- ~~[SchemaRepository] Types de retour `Vec<TableInfo>` vs `Value` incohérents~~ — Correspond exactement à la spec AC2. Design intentionnel.

## Dev Notes

### Contexte architectural

- **Les 5 repository traits sont les "ports" de l'architecture hexagonale** — ils définissent ce que le système peut faire, pas comment (le "comment" est dans `backend/` via TrailBaseClient).
- **Ils remplacent les TODO placeholders plats** — les fichiers `auth.rs`, `schema.rs`, `records.rs`, `endpoints.rs`, `instance.rs` à la racine de `src/` restent des placeholders pour les services (qui consomment les ports).
- **TrailBaseClient reçoit `token: Option<&str>`** — inutile de diverger : les traits utilisent aussi `token: Option<&str>` (pas SessionContext, qui est Story 1.5).
- **Les traits ne savent PAS qui les implémente** — ils sont agnostiques du transport. L'implémentation concrète (TrailBaseRepository) sera dans Story 1.5+ avec AppContext wiring.
- **`async-trait` est nécessaire** — Rust stable ne supporte pas encore `async fn` dans les traits sans cette macro. À retirer quand MSRV ≥ 1.75 et que le projet décide de le supporter.
- **`#[non_exhaustive]` ne s'applique pas aux traits** — les traits sont extensibles par nature (nouveaux implémentations / nouvelles méthodes). Ne pas mettre `#[non_exhaustive]` sur les traits.
- **`Send + Sync` bounds** — obligatoires car les traits seront stockés dans `Arc<dyn TraitName>` dans `AppContext` (Story 1.5). Sans ça, impossible de les partager entre tâches tokio.
- **`&self` vs `&mut self`** — toutes les méthodes prennent `&self` car les implémentations réelles sont stateless (le token est passé en paramètre). Les mocks internes peuvent utiliser `std::cell::Cell` ou `Mutex` pour la vérification d'appels si nécessaire.

### Dépendances

**Nouvelle dépendance à ajouter :**

| Crate | Version | Cible | Notes |
|-------|---------|-------|-------|
| `async-trait` | 0.1 | core | Macro `#[async_trait]` pour les traits async. Compatible Rust stable. |

**Dépendances existantes (inchangées) :**

| Crate | Version | Notes |
|-------|---------|-------|
| `serde` | 1.0.228 | Déjà présent — utilisé par domain types |
| `serde_json` | 1.0 | Déjà présent — `Value` utilisé dans les signatures |
| `thiserror` | 1 | Déjà présent — `BackendError` |
| `tokio` | 1.52.3 | Déjà présent — pour les tests async des mocks |

### Structure de répertoires

```
crates/mcp-trailbase-core/
└── src/
    ├── lib.rs                              # [MODIFIER] +pub mod ports;
    ├── ports/                              # [NOUVEAU] Ports (repository traits)
    │   ├── mod.rs                          # Déclarations de modules + réexports
    │   ├── auth.rs                         # AuthRepository trait
    │   ├── instance.rs                     # InstanceRepository trait
    │   ├── schema.rs                       # SchemaRepository trait
    │   ├── records.rs                      # RecordRepository trait
    │   ├── endpoints.rs                    # EndpointRepository trait
    │   └── mocks.rs                        # Mock implementations for testing
    ├── error.rs                            # Inchangé — BackendError
    ├── domain.rs                           # Inchangé — TableInfo, RecordData, etc.
    ├── backend.rs                          # Inchangé — TrailBaseClient
    ├── config.rs                           # Inchangé
    ├── auth.rs                             # Inchangé (TODO Story 1.6)
    ├── schema.rs                           # Inchangé (TODO Story 2.2)
    ├── records.rs                          # Inchangé (TODO Story 2.6)
    ├── migrations.rs                       # Inchangé (TODO Story 3.6)
    ├── endpoints.rs                        # Inchangé (TODO Story 3.5)
    ├── instance.rs                         # Inchangé (TODO Story 2.3)
    ├── permissions.rs                      # Inchangé (TODO Story 2.1)
    └── mcp.rs                              # Inchangé (TODO Story 1.7)
```

### Détails d'implémentation

#### 1. Module ports/mod.rs

```rust
pub mod auth;
pub mod endpoints;
pub mod instance;
pub mod records;
pub mod schema;

pub use auth::AuthRepository;
pub use endpoints::EndpointRepository;
pub use instance::InstanceRepository;
pub use records::RecordRepository;
pub use schema::SchemaRepository;

// Les mocks sont disponibles en cfg(test) uniquement
#[cfg(test)]
pub mod mocks;
```

#### 2. AuthRepository trait (ports/auth.rs)

```rust
use async_trait::async_trait;
use serde_json::Value;
use crate::error::BackendError;

/// Port pour l'authentification TrailBase (email/password v1).
///
/// # Token ownership
/// Le token n'est PAS stocké dans l'implémentation. Il est passé
/// à chaque appel via le paramètre `token`. Voir SessionContext (Story 1.5).
#[async_trait]
pub trait AuthRepository: Send + Sync {
    /// Login email/password.
    /// Retourne les tokens (auth, csrf, refresh) dans un objet JSON.
    async fn login(&self, email: &str, password: &str) -> Result<Value, BackendError>;

    /// Refresh session avec un refresh token valide.
    /// Retourne de nouveaux tokens.
    async fn refresh_session(&self, refresh_token: &str) -> Result<Value, BackendError>;

    /// Logout — invalide la session côté serveur.
    /// Nécessite un token auth valide (pas le refresh token).
    async fn logout(&self, token: &str) -> Result<(), BackendError>;
}
```

#### 3. InstanceRepository trait (ports/instance.rs)

```rust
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
```

#### 4. SchemaRepository trait (ports/schema.rs)

```rust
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
```

#### 5. RecordRepository trait (ports/records.rs)

```rust
use async_trait::async_trait;
use serde_json::Value;
use crate::error::BackendError;

/// Port pour les opérations CRUD sur les enregistrements TrailBase.
#[async_trait]
pub trait RecordRepository: Send + Sync {
    /// Récupère un enregistrement par ID.
    async fn get(&self, table: &str, id: &str, token: Option<&str>) -> Result<Value, BackendError>;

    /// Liste les enregistrements avec filtres optionnels.
    /// `filters` peut être un objet JSON avec les critères de filtrage
    /// ou None pour lister sans filtre.
    async fn list(&self, table: &str, filters: Option<Value>, token: Option<&str>) -> Result<Value, BackendError>;

    /// Crée un nouvel enregistrement.
    async fn create(&self, table: &str, data: Value, token: Option<&str>) -> Result<Value, BackendError>;

    /// Met à jour un enregistrement existant.
    async fn update(&self, table: &str, id: &str, data: Value, token: Option<&str>) -> Result<Value, BackendError>;
}
```

#### 6. EndpointRepository trait (ports/endpoints.rs)

```rust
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
```

#### 7. Mock implementations (ports/mocks.rs)

Chaque mock stocke :
- Des champs pub `call_count` pour chaque méthode
- Une valeur de retour configurable via `next_result` ou similaire
- Les derniers paramètres reçus pour assertion

```rust
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::domain::TableInfo;
use crate::error::BackendError;
use super::*;

// --- MockAuthRepository ---

pub struct MockAuthRepository {
    pub login_call_count: AtomicUsize,
    pub refresh_call_count: AtomicUsize,
    pub logout_call_count: AtomicUsize,
    pub last_email: Mutex<Option<String>>,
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
            login_result: Mutex::new(Ok(json!({
                "token": "mock-auth-token",
                "refresh_token": "mock-refresh-token",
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
        self.login_call_count.fetch_add(1, Ordering::SeqCst);
        *self.last_email.lock().unwrap() = Some(email.to_string());
        self.login_result.lock().unwrap().clone()
    }
    // ... etc
}
```

**Design pattern des mocks :**
- `AtomicUsize` pour les compteurs (thread-safe, sans Mutex)
- `Mutex<T>` pour les données partagées (valeurs de retour, paramètres)
- `Clone` pour les résultats (sinon problème d'emprunt)
- Constructeur `new()` avec valeurs par défaut raisonnables
- Méthodes `assert_*` optionnelles pour une utilisation fluide dans les tests

### Anti-patrons à éviter

| Anti-pattern | Problème | Solution |
|---|---|---|
| Dépendre de `SessionContext` (Story 1.5) dans les traits | Crée une dépendance circulaire : 1.5 dépend des traits, les traits dépendent de 1.5 | `token: Option<&str>` en paramètre |
| Importer `reqwest` dans les traits | Fuit un détail d'implémentation HTTP dans les interfaces | N'utiliser que `serde_json::Value`, `domain::*`, `error::BackendError` |
| Importer `rmcp` dans les traits | Dépendance au transport MCP dans les interfaces | Les traits sont purs — pas de types rmcp |
| Traits sans `Send + Sync` | Impossible de les stocker dans `Arc<dyn Trait>` pour AppContext | Toujours `Send + Sync` bounds |
| Méthodes prenant `&mut self` | Les mocks Atomiques fonctionnent avec `&self`, l'implémentation réelle utilise `&self` | Toujours `&self` |
| `#[non_exhaustive]` sur les traits | Inutile sur les traits (s'applique aux enum/struct) | Pas d'attribut particulier |
| Mocks dans les tests du module | Les autres crates (mcp-trailbase-cli) ne peuvent pas les réutiliser | Module séparé `ports/mocks.rs` |
| `Value::Null` comme valeur de retour par défaut pour `login()` | Un test qui attend un login valide et reçoit Null va échouer de manière confuse | Fixtures JSON réalistes dans les mocks |

### Comportements à préserver

- `error.rs` ne change PAS — `BackendError` a déjà les bons variants (Auth, Forbidden, NotFound, Validation, Network, Internal)
- `domain.rs` ne change PAS — `TableInfo` existe déjà, `RecordData`, etc.
- `lib.rs` continue d'exporter les modules existants — on AJOUTE `pub mod ports;`
- Les TODO placeholders (`auth.rs`, `schema.rs`, etc.) restent inutilisés et intacts
- `backend.rs` ne change PAS — `TrailBaseClient` continue d'être le seul point d'entrée HTTP
- `config.rs` ne change PAS
- `cargo test --workspace` passe (151 tests existants + nouveaux tests) — aucune régression des tests backend, domain, config

### Différences avec les signatures de l'architecture

Les signatures dans `architecture.md` montrent `&SessionContext` mais cette story utilise `token: Option<&str>` :

| Architecture.md | Story 1.4 (implémenté) | Raison |
|---|---|---|
| `SchemaRepository::list_tables(&self, ctx: &SessionContext)` | `list_tables(&self, token: Option<&str>)` | SessionContext est Story 1.5 — pas de dépendance. Le service layer (1.5+) extraira le token du SessionContext avant d'appeler le trait. |
| `RecordRepository::get(&self, ctx: &SessionContext, ...)` | `get(&self, ..., token: Option<&str>)` | Même raison. L'interface est plus simple et découplée. |

C'est un **choix délibéré** : les traits ne doivent PAS dépendre de SessionContext (qui n'existe pas encore), et c'est meilleur design (séparation des concerns). La couche `services/` (stories 1.5+) fera le pont SessionContext → traits.

## Architecture Compliance

- **5 repository traits** : ✅ AuthRepository, InstanceRepository, SchemaRepository, RecordRepository, EndpointRepository
- **Frontière d'import `reqwest`** : ✅ Aucun import reqwest dans `ports/`. Les traits utilisent `serde_json::Value` et `domain::*`.
- **Frontière d'import `rmcp`** : ✅ Aucun import rmcp dans `ports/`.
- **Stateless auth** : ✅ Le token est passé en paramètre `Option<&str>`, pas stocké.
- **Send + Sync** : ✅ Tous les traits sont `Send + Sync` pour `Arc<dyn Trait>` dans AppContext.
- **Mock testable** : ✅ Mocks avec compteurs atomiques et valeurs de retour configurables.
- **Architecture 3 couches** : ✅ `ports/` = interfaces. Rien d'autre.
- **`_mode` dans les réponses** : ⬜ Pas applicable à cette story (pas de réponse structurée, juste des interfaces).
- **Modules par métier** : ✅ Un fichier par trait, nommé par domaine métier.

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
async-trait = "0.1"         # ← NOUVEAU : pour les traits async dans la couche ports/

[dev-dependencies]
wiremock = "0.6"
```

## File Structure Requirements

| Fichier | Opération | Contenu | Taille estimée |
|---------|-----------|---------|----------------|
| `crates/mcp-trailbase-core/Cargo.toml` | MODIFIER | Ajouter `async-trait = "0.1"` dans `[dependencies]` | +1 ligne |
| `crates/mcp-trailbase-core/src/lib.rs` | MODIFIER | Ajouter `pub mod ports;` + réexports | ~5 lignes |
| `crates/mcp-trailbase-core/src/ports/mod.rs` | CRÉER | Module declarations + réexports publics des 5 traits | ~15 lignes |
| `crates/mcp-trailbase-core/src/ports/auth.rs` | CRÉER | AuthRepository trait (login, refresh_session, logout) | ~40 lignes |
| `crates/mcp-trailbase-core/src/ports/instance.rs` | CRÉER | InstanceRepository trait (get_instance) | ~20 lignes |
| `crates/mcp-trailbase-core/src/ports/schema.rs` | CRÉER | SchemaRepository trait (list_tables, get_table) | ~30 lignes |
| `crates/mcp-trailbase-core/src/ports/records.rs` | CRÉER | RecordRepository trait (get, list, create, update) | ~40 lignes |
| `crates/mcp-trailbase-core/src/ports/endpoints.rs` | CRÉER | EndpointRepository trait (call) | ~25 lignes |
| `crates/mcp-trailbase-core/src/ports/mocks.rs` | CRÉER | 5 mock implementations pour tests | ~250 lignes |

**Tous les autres fichiers restent inchangés.**

## Testing Requirements

### Tests obligatoires

1. **Mock AuthRepository**
   - `test_mock_auth_login_returns_tokens` — `login()` retourne un fixture JSON valide
   - `test_mock_auth_login_increments_call_count` — call_count augmente après login
   - `test_mock_auth_login_stores_last_email` — `last_email` contient l'email passé
   - `test_mock_auth_logout_returns_ok` — `logout()` retourne `Ok(())`
   - `test_mock_auth_login_error` — Configurer `login_result = Err(...)` → propagation

2. **Mock InstanceRepository**
   - `test_mock_instance_get_returns_fixture` — `get_instance()` retourne un JSON structuré
   - `test_mock_instance_call_count` — Vérifier le compteur d'appels
   - `test_mock_instance_error` — Configurer `get_instance_result = Err(...)` → propagation

3. **Mock SchemaRepository**
   - `test_mock_schema_list_tables_returns_table_infos` — `list_tables()` retourne `Vec<TableInfo>`
   - `test_mock_schema_get_table_returns_detail` — `get_table("users")` retourne un fixture
   - `test_mock_schema_get_table_not_found` — `get_table("nonexistent")` retourne `NotFound`
   - `test_mock_schema_call_counts` — Chaque méthode a son compteur

4. **Mock RecordRepository**
   - `test_mock_record_get_returns_record` — `get()` retourne un enregistrement
   - `test_mock_record_list_returns_records` — `list()` retourne une liste paginée
   - `test_mock_record_create_returns_created` — `create()` retourne l'enregistrement créé avec ID
   - `test_mock_record_update_returns_updated` — `update()` retourne l'enregistrement modifié
   - `test_mock_record_not_found` — `get()` sur ID inexistant retourne `NotFound`

5. **Mock EndpointRepository**
   - `test_mock_endpoint_call_returns_result` — `call()` retourne une réponse
   - `test_mock_endpoint_call_count` — Vérifier le compteur
   - `test_mock_endpoint_error` — Configurer `call_result = Err(...)` → propagation

6. **Trait bounds**
   - `test_traits_are_send_sync` — Vérifie que tous les traits implémentent `Send + Sync`
   - `test_traits_are_object_safe` — Vérifie qu'ils peuvent être utilisés comme `dyn Trait`

### Commande de vérification finale

```bash
cargo build --workspace 2>&1 && \
cargo clippy --workspace -- -D warnings 2>&1 && \
cargo test --workspace 2>&1 && \
echo "✅ ALL CHECKS PASSED"
```

### Vérification de non-régression (Story 1.1, 1.2, 1.3)

- `cargo build --workspace` compile sans erreur (151 tests backend existants + nouveaux)
- `cargo clippy --workspace -- -D warnings` passe
- Aucun module existant modifié (error.rs, domain.rs, backend.rs, config.rs, etc.)

**Vérification : aucun import reqwest/rmcp dans ports/**
```bash
grep -rn "use reqwest\|use rmcp" crates/mcp-trailbase-core/src/ports/ --include="*.rs"
# Ne doit rien afficher
```

## Previous Story Intelligence

### Patterns à reproduire (depuis les stories 1.1–1.3)

| Pattern | Détail | Applicable |
|---------|--------|-----------|
| **thiserror pour les erreurs** | `#[derive(Error)]` sur les enums | Oui — BackendError déjà défini |
| **Tests dans le module** | `#[cfg(test)] mod tests { ... }` dans chaque fichier | Oui — tests dans `ports/mocks.rs` |
| **Pragmas clippy** | `-- -D warnings` pour toutes les vérifications | Oui — doit passer |
| **Structs avec Debug + Clone** | `#[derive(Debug, Clone)]` | Oui — mocks avec AtomicUsize nécessitent impl manuale |
| **serde(deny_unknown_fields)** | Empêche les champs inconnus | Non applicable (pas de sérialisation dans les traits) |
| **wiremock pour tests HTTP** | Mock HTTP en backend.rs | Non applicable — on teste les mocks, pas le HTTP ici |

### Leçons apprises

1. **`BackendError` utilise `String` pour les messages** — Variantes simples. Les traits retournent `BackendError` directement.
2. **`thiserror = "1"`** — Version réelle, pas 2.0.18. Ne pas upgrader.
3. **`reqwest = "0.11"`** — Version réelle, pas 0.13.4. Ne pas upgrader.
4. **`#[non_exhaustive]` sur les enums d'erreur** — Toutes les enums d'erreur sont `#[non_exhaustive]`. Permet d'ajouter des variants sans breaking change.
5. **Pas de `BackendError::Unexpected`** — Utiliser `BackendError::Internal`.
6. **`serde(try_from = "String")`** — Pattern de validation à la désérialisation utilisé dans domain.rs. Pas applicable ici.
7. **token: `Option<&str>`** — Pattern établi dans backend.rs. Les traits utilisent le même.

### Erreurs évitées dans les stories précédentes

- **URL path `//` SSRF** (fix dans story 1.3) : Les traits n'ont pas de logique URL — c'est l'implémentation concrète qui gère ça.
- **Backoff overflow** (fix dans story 1.3) : Pas de backoff dans les traits, pas de problème.
- **Empty token → Authorization header vide** (fix dans story 1.3) : Le filtre `token.filter(|t| !t.is_empty())` est côté backend, pas dans les traits.
- **Scope creep CLI** (review 1.3) : Ne pas toucher à main.rs, config.rs, ou d'autres fichiers hors scope.
- **Ne jamais se fier aux versions documentées** : Toujours vérifier les Cargo.toml existants.

## Git Intelligence Summary

Commits récents sur `main` :

| Commit | Message | Impact |
|--------|---------|--------|
| `36bf7f7` | feat: finalize story 1-3 with review fixes | Story 1.3 finish — backend.rs, config.rs, error.rs fixes |
| `c9fa809` | feat(backend): implement TrailBaseClient with error mapping and retry | TrailBaseClient + wiremock tests |
| `118e877` | docs: add code review findings for stories 1-1 and 1-2 | Review docs, pas d'impact code |
| `74d17ae` | fix(domain): enforce serde validation for Intention and RecordId | Fix serde existant dans domain.rs |
| `39814a6` | feat(backend): implement TrailBaseClient with HTTP error mapping | Début story 1.3 |

**Patterns observés depuis les stories précédentes :**
- Les commits de feat incluent à la fois le code et les tests dans le même commit
- Les docs de review sont dans `_bmad-output/implementation-artifacts/reviews/`
- Les corrections de review sont squashées dans le commit feat final (rebase)
- Chaque story ajoute un nouveau module `pub mod` dans lib.rs

## Latest Technical Information

### `async-trait` 0.1

- Macro `#[async_trait]` sur la définition du trait + sur chaque impl
- Transforme les `async fn` en `fn(...) -> Pin<Box<dyn Future<Output=...> + Send>>`
- Le trait doit être marqué avant chaque méthode async ou avant le bloc impl
- Par défaut génère `Send` futures ; alternative : `#[async_trait(?Send)]`
- Compatible avec Rust stable (pas besoin de feature nightly)

```rust
use async_trait::async_trait;

#[async_trait]
pub trait MyTrait: Send + Sync {
    async fn my_method(&self) -> Result<(), Error>;
}

#[async_trait]
impl MyTrait for MyImpl {
    async fn my_method(&self) -> Result<(), Error> {
        Ok(())
    }
}
```

### Traits as trait bounds

Les traits doivent être "object-safe" pour pouvoir être utilisés comme `dyn Trait` :
- Pas de méthodes génériques (avec paramètres de type)
- Pas de `Self` en retour ou en paramètre (sauf `&self`, `&mut self`, `Box<Self>`)
- Toutes nos méthodes sont object-safe : prennent `&self` et des types concrets

Pour stocker dans `Arc<dyn Trait>`, on a besoin que le trait soit object-safe :
```rust
let repo: Arc<dyn AuthRepository> = Arc::new(MockAuthRepository::new());
```

## Project Context Reference

Les documents suivants ont été analysés pour créer cette story :

| Source | Sections clés |
|--------|--------------|
| `epics.md` | Epic 1 complet, Story 1.4 spécifications et AC (5 traits, mocks, frontières) |
| `architecture.md` | Ports explicites (5 repository traits), Data Architecture §Ports, Règles de frontière, Flux d'appels 3 couches, Signatures avec SessionContext (adaptées en token: Option<&str>) |
| `backend.rs` | Pattern `token: Option<&str>` pour les méthodes. ClientConfig. |
| `error.rs` | BackendError (6 variants) — utilisé comme type de retour des traits |
| `domain.rs` | TableInfo, RecordData — types de domaine référencés par les traits |
| `lib.rs` | Modules déclarés, TODO comments, réexports |
| `1-3-client-http-trailbase-et-traduction-derreurs-backend.md` | Patterns TrailBaseClient, leçons apprises, review fixes |
| `sprint-status.yaml` | État du sprint, dépendances entre stories |

### Décisions architecturales impactant cette story

| Décision | Source | Impact |
|----------|--------|--------|
| 5 repository traits explicites | architecture.md §Ports | Un fichier par trait dans `ports/` |
| Traits ne dépendent pas de reqwest | architecture.md §Règles frontière | Aucun import reqwest dans ports/ |
| Traits ne dépendent pas de rmcp | architecture.md §Règles frontière | Aucun import rmcp dans ports/ |
| TrailBaseClient stateless, token en paramètre | architecture.md §Backend | `token: Option<&str>` dans les signatures, pas de SessionContext |
| Send + Sync pour Arc<dyn Trait> | architecture.md §AppContext | Traits bound Send + Sync |
| async-trait pour les fn async | Rust standard | Dépendance ajoutée |
| Architecture 3 couches : ports = interfaces | architecture.md §Couches | ports/ ne contient QUE des traits |
| Mocks pour tests sans HTTP | architecture.md §Ports | Mocks avec AtomicUsize + valeurs configurables |
| SessionContext défini en Story 1.5 | architecture.md §AppContext | Pas de dépendance vers 1.5 — traits utilisent `token: Option<&str>` |

## Dev Agent Record

### Agent Model Used

Claude Opus 4.8 (via `bmad-create-story` workflow)

### Implementation Plan

La story sera implémentée en suivant les tâches définies dans ce fichier story :

1. **async-trait dependency** : ajout de `async-trait = "0.1"` dans Cargo.toml core
2. **Module ports/** : création du dossier et mod.rs avec déclarations + réexports
3. **AuthRepository trait** : login(email, password), refresh_session(refresh_token), logout(token)
4. **InstanceRepository trait** : get_instance(token)
5. **SchemaRepository trait** : list_tables(token), get_table(name, token)
6. **RecordRepository trait** : get, list, create, update — tous avec token
7. **EndpointRepository trait** : call(name, payload, token)
8. **Mock implementations** : 5 mocks avec compteurs atomiques et valeurs configurables
9. **Lib.rs update** : ajout `pub mod ports;` + réexports optionnels
10. **Tests** : vérification des mocks, call counts, propagation d'erreurs, Send + Sync

### File List (applied)

Fichiers créés :
- `crates/mcp-trailbase-core/src/ports/mod.rs` — Module declarations + réexports
- `crates/mcp-trailbase-core/src/ports/auth.rs` — AuthRepository trait
- `crates/mcp-trailbase-core/src/ports/instance.rs` — InstanceRepository trait
- `crates/mcp-trailbase-core/src/ports/schema.rs` — SchemaRepository trait
- `crates/mcp-trailbase-core/src/ports/records.rs` — RecordRepository trait
- `crates/mcp-trailbase-core/src/ports/endpoints.rs` — EndpointRepository trait
- `crates/mcp-trailbase-core/src/ports/mocks.rs` — 5 mock implementations + 23 tests

Fichiers modifiés :
- `crates/mcp-trailbase-core/Cargo.toml` — Ajout async-trait = "0.1"
- `crates/mcp-trailbase-core/src/lib.rs` — Ajout pub mod ports + réexports

### Completion Notes

- Story 1.4 implémentée — 5 repository traits définis, mocks testables, 184 tests passent
- Tous les critères d'acceptation (12/12) validés + delete() ajouté au RecordRepository
- Aucune importation reqwest ou rmcp dans ports/ (vérifié par grep)
- Traits utilisent `token: Option<&str>` (sauf AuthRepository — pattern auth-flow intentionnel)
- Tous les tests existants préservés (151 tests backend + domain + config)
- 33 nouveaux tests pour les mocks (call counts, fixtures, propagation d'erreurs, Send+Sync, token capture, Null normalization)
- `cargo build --workspace` compile sans erreur
- `cargo clippy --workspace -- -D warnings` passe sans aucun warning
- Code review : 12/12 patches appliqués, 1 defer pré-existant, 1 dismiss

## Story Completion Status

- **Status:** review
- **Completion note:** Implémentation complète — 5 repository traits (AuthRepository, InstanceRepository, SchemaRepository, RecordRepository, EndpointRepository) dans ports/, 7 fichiers créés, 23 tests mock, 174 tests passent, clippy clean.
- **Dependencies:** Story 1.1 (domain types + error hierarchy), Story 1.3 (TrailBaseClient — token: Option<&str> pattern)
- **Next story:** Story 1.5 — AppContext et SessionContext

## Change Log

- 2026-06-22: Story 1.4 implémentée — 5 repository traits dans ports/, mocks avec AtomicUsize, 23 tests, 174 tests passent.
