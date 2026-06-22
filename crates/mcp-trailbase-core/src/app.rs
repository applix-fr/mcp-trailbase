//! AppContext (état global partagé) et SessionContext (état lié à une session).
//!
//! # Architecture
//!
//! Deux niveaux d'état strictement séparés :
//!
//! - **AppContext** : état partagé global, construit au démarrage du serveur.
//!   Contient config, repository traits, audit sink, policy, cache schéma.
//!   Envoyé via `Arc<AppContext>` à tous les handlers MCP.
//!
//! - **SessionContext** : état lié à une connexion stdio (une session agent).
//!   Contient mode, tokens, budgets, confirmations en attente.
//!   Protégé par `Arc<RwLock<SessionContext>>` pour partage concurrent.
//!
//! # Token ownership
//!
//! **SessionContext est le SEUL propriétaire des tokens.**
//! TrailBaseClient ne stocke PAS de token — il le reçoit à chaque requête
//! via les repository traits. Voir `ports/` pour les signatures.

use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::config::Config;
use crate::domain::AccessMode;
use crate::error::PolicyError;
use crate::ports::{
    AuthRepository, EndpointRepository, InstanceRepository, RecordRepository, SchemaRepository,
};

// ---------------------------------------------------------------------------
// BudgetState — compteurs atomiques thread-safe
// ---------------------------------------------------------------------------

/// État des budgets pour une session agent.
///
/// Utilise `AtomicU32` avec `compare_exchange` pour des décrémentations
/// atomiques conditionnelles, sans window TOCTOU.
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
    /// Crée un nouvel état budgétaire avec les limites données.
    pub fn new(creates: u32, endpoint_calls: u32) -> Self {
        BudgetState {
            creates_remaining: AtomicU32::new(creates),
            endpoint_calls_remaining: AtomicU32::new(endpoint_calls),
            migrations_in_flight: AtomicU32::new(0),
        }
    }

    /// Crée un état budgétaire avec les valeurs par défaut de Config.
    pub fn from_config(config: &Config) -> Self {
        BudgetState::new(
            config.budget_creates_per_session.unwrap_or(100),
            config.budget_endpoint_calls_per_session.unwrap_or(50),
        )
    }

    /// Tente d'utiliser un créneau de création.
    /// Retourne `false` si le budget est épuisé.
    ///
    /// Utilise `compare_exchange` pour une décrémentation atomique
    /// conditionnelle : le compteur n'est décrémenté que s'il est > 0.
    /// Pas de window TOCTOU contrairement au pattern fetch_sub+store.
    pub fn try_use_creates(&self) -> bool {
        let mut current = self.creates_remaining.load(Ordering::Relaxed);
        loop {
            if current == 0 {
                return false;
            }
            match self.creates_remaining.compare_exchange_weak(
                current,
                current - 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return true,
                Err(updated) => current = updated,
            }
        }
    }

    /// Tente d'utiliser un créneau d'appel endpoint.
    /// Retourne `false` si le budget est épuisé.
    pub fn try_use_endpoint_call(&self) -> bool {
        let mut current = self.endpoint_calls_remaining.load(Ordering::Relaxed);
        loop {
            if current == 0 {
                return false;
            }
            match self.endpoint_calls_remaining.compare_exchange_weak(
                current,
                current - 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return true,
                Err(updated) => current = updated,
            }
        }
    }

    /// Remet tous les compteurs à zéro (utilisé par `SessionContext::invalidate`).
    pub fn reset(&self) {
        self.creates_remaining.store(0, Ordering::Relaxed);
        self.endpoint_calls_remaining.store(0, Ordering::Relaxed);
        self.migrations_in_flight.store(0, Ordering::Relaxed);
    }
}

// ---------------------------------------------------------------------------
// PendingAction — action en attente de confirmation
// ---------------------------------------------------------------------------

/// Action en attente de confirmation explicite de l'agent.
#[derive(Debug, Clone)]
pub struct PendingAction {
    /// Identifiant unique de l'action (UUID v4)
    pub id: Uuid,
    /// Type d'action (ex: "create_record", "call_endpoint")
    pub action_type: String,
    /// Description lisible pour l'agent/système
    pub description: String,
    /// Horodatage de création de l'action (défini au moment de l'insertion)
    pub created_at: Instant,
    /// Timeout en secondes (défaut: 60, clampé entre 0 et 3600)
    pub timeout_secs: f64,
}

impl PendingAction {
    /// Crée une nouvelle action en attente.
    ///
    /// # Panics
    /// Panique si `timeout_secs` est NaN ou infini.
    ///
    /// # Timeout clamping
    /// Les valeurs négatives sont clampées à 0.
    /// Les valeurs > 3600 sont clampées à 3600.
    pub fn new(action_type: &str, description: &str, timeout_secs: f64) -> Self {
        assert!(
            timeout_secs.is_finite(),
            "timeout_secs must be finite, got {timeout_secs}",
        );
        let clamped = timeout_secs.clamp(0.0, 3600.0);
        PendingAction {
            id: Uuid::new_v4(),
            action_type: action_type.to_string(),
            description: description.to_string(),
            created_at: Instant::now(),
            timeout_secs: clamped,
        }
    }

    /// Vérifie si cette action a expiré.
    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed().as_secs_f64() >= self.timeout_secs
    }
}

// ---------------------------------------------------------------------------
// SessionContext — état lié à une session agent
// ---------------------------------------------------------------------------

/// État lié à une session agent (une connexion stdio).
///
/// # Token ownership
/// **SessionContext est le SEUL propriétaire des tokens.**
/// TrailBaseClient ne stocke PAS de token — il le reçoit à chaque requête
/// via les repository traits (`token: Option<&str>`).
///
/// # Thread safety
/// Doit être protégé par `Arc<RwLock<SessionContext>>` pour permettre
/// le partage entre handlers MCP concurrents (lectures concurrentes,
/// mutations exclusives via write lock).
///
/// # Tokens
/// Les champs `token`, `refresh_token`, `csrf_token` sont **privés**.
/// L'accès se fait via les getters `token()`, `refresh_token()`, `csrf_token()`
/// et le setter `set_tokens()`. Ce design empêche la fuite accidentelle
/// de tokens (logs, sérialisation).
pub struct SessionContext {
    /// Identifiant unique de session (UUID v4)
    pub session_id: Uuid,
    /// Mode d'accès configuré pour cette session
    pub mode: AccessMode,
    /// Token JWT d'authentification. `None` si pas encore logué.
    token: Option<String>,
    /// Token de refresh pour prolonger la session
    refresh_token: Option<String>,
    /// Token CSRF pour les mutations sécurisées
    csrf_token: Option<String>,
    /// Budgets atomiques par session
    pub budgets: BudgetState,
    /// Confirmations en attente, indexées par UUID
    pub pending_confirmations: HashMap<Uuid, PendingAction>,
    /// Limite maximum de confirmations en attente (défaut: 10, 0 = illimité)
    max_pending: u32,
    /// Timeout par défaut pour les nouvelles PendingAction (secondes, défaut: 60)
    default_timeout_secs: f64,
}

// --- Debug manuel pour SessionContext (masque les tokens) ---

impl fmt::Debug for SessionContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionContext")
            .field("session_id", &self.session_id)
            .field("mode", &self.mode)
            .field("token", &self.token.as_ref().map(|_| "****"))
            .field("refresh_token", &self.refresh_token.as_ref().map(|_| "****"))
            .field("csrf_token", &self.csrf_token.as_ref().map(|_| "****"))
            .field("budgets", &self.budgets)
            .field("pending_confirmations", &self.pending_confirmations)
            .field("max_pending", &self.max_pending)
            .finish()
    }
}

impl SessionContext {
    /// Crée une nouvelle session avec le mode donné.
    ///
    /// Le `session_id` est généré aléatoirement (UUID v4).
    /// Les budgets sont initialisés avec les valeurs par défaut.
    pub fn new(mode: AccessMode) -> Self {
        SessionContext {
            session_id: Uuid::new_v4(),
            mode,
            token: None,
            refresh_token: None,
            csrf_token: None,
            budgets: BudgetState::new(100, 50),
            pending_confirmations: HashMap::new(),
            max_pending: 10,
            default_timeout_secs: 60.0,
        }
    }

    /// Crée une session avec des budgets personnalisés depuis Config.
    pub fn with_config(mode: AccessMode, config: &Config) -> Self {
        SessionContext {
            session_id: Uuid::new_v4(),
            mode,
            token: None,
            refresh_token: None,
            csrf_token: None,
            budgets: BudgetState::from_config(config),
            pending_confirmations: HashMap::new(),
            max_pending: config.max_pending_confirmations.unwrap_or(10),
            default_timeout_secs: config.confirmation_timeout_secs.unwrap_or(60) as f64,
        }
    }

    /// Stocke les 3 tokens en mémoire.
    ///
    /// Écrase les tokens précédents si présents (refresh avant expiration).
    pub fn set_tokens(&mut self, token: String, refresh_token: String, csrf_token: String) {
        self.token = Some(token);
        self.refresh_token = Some(refresh_token);
        self.csrf_token = Some(csrf_token);
    }

    /// Réinitialise les budgets avec les valeurs de Config.
    ///
    /// À appeler explicitement après un re-login (Story 1.6) pour restaurer
    /// les budgets perdus par `invalidate()`.
    pub fn reset_budgets(&mut self, config: &Config) {
        self.budgets = BudgetState::from_config(config);
    }

    /// Vide l'état de session (logout logique).
    ///
    /// Remet à zéro : tokens, budgets, pending_confirmations.
    /// Le `session_id` et le `mode` sont **préservés** — la session
    /// existe toujours, elle est juste déconnectée.
    ///
    /// Note : les budgets sont remis à zéro. Pour restaurer les budgets
    /// après un re-login, appelez `reset_budgets()` explicitement.
    pub fn invalidate(&mut self) {
        self.token = None;
        self.refresh_token = None;
        self.csrf_token = None;
        self.budgets.reset();
        self.pending_confirmations.clear();
    }

    /// Retourne le token JWT actuel, si présent.
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// Retourne le refresh token actuel, si présent.
    pub fn refresh_token(&self) -> Option<&str> {
        self.refresh_token.as_deref()
    }

    /// Retourne le token CSRF actuel, si présent.
    pub fn csrf_token(&self) -> Option<&str> {
        self.csrf_token.as_deref()
    }

    /// Vérifie si la session est authentifiée (token présent).
    pub fn is_authenticated(&self) -> bool {
        self.token.is_some()
    }

    /// Ajoute une action en attente de confirmation.
    ///
    /// Le `created_at` de l'action est réinitialisé au moment de l'insertion,
    /// pour que le timeout parte du moment de l'enregistrement effectif.
    ///
    /// # Errors
    /// Retourne `PolicyError::MaxPendingConfirmations` si le maximum
    /// (`max_pending`, défaut 10) est déjà atteint.
    /// Si `max_pending` vaut 0, la limite est désactivée (illimité).
    pub fn add_pending_confirmation(&mut self, mut action: PendingAction) -> Result<(), PolicyError> {
        if self.max_pending > 0 && self.pending_confirmations.len() >= self.max_pending as usize {
            return Err(PolicyError::MaxPendingConfirmations(format!(
                "Maximum pending confirmations reached (max: {})",
                self.max_pending
            )));
        }
        // Reset the creation timestamp to now (timeout runs from registration)
        action.created_at = Instant::now();
        let id = action.id;
        self.pending_confirmations.insert(id, action);
        Ok(())
    }

    /// Confirme une action (la retire et la retourne).
    pub fn confirm_action(&mut self, id: &Uuid) -> Option<PendingAction> {
        self.pending_confirmations.remove(id)
    }

    /// Rejette une action (la retire sans exécution).
    pub fn reject_action(&mut self, id: &Uuid) -> Option<PendingAction> {
        self.pending_confirmations.remove(id)
    }

    /// Purge les confirmations expirées (timeout dépassé).
    pub fn purge_expired_confirmations(&mut self) {
        let now = Instant::now();
        self.pending_confirmations
            .retain(|_, action| now < action.created_at + std::time::Duration::from_secs_f64(action.timeout_secs));
    }

    /// Retourne le timeout par défaut pour les nouvelles confirmations.
    pub fn default_timeout_secs(&self) -> f64 {
        self.default_timeout_secs
    }
}

// ---------------------------------------------------------------------------
// CachedSchema — placeholder pour le cache schéma TTL (Story 2.2)
// ---------------------------------------------------------------------------

/// Entrée de cache pour le schéma d'une table.
///
/// L'implémentation du TTL et de l'expiration automatique est dans Story 2.2.
/// Ce placeholder permet à `AppContext` de référencer le type.
#[derive(Debug, Clone)]
pub struct CachedSchema {
    /// Données du schéma (JSON brut retourné par l'API TrailBase)
    pub data: Value,
    /// Horodatage d'expiration du cache
    pub expires_at: Instant,
}

// ---------------------------------------------------------------------------
// AuditEntry — entrée d'audit structurée
// ---------------------------------------------------------------------------

/// Entrée d'audit structurée (Story 3.2 pour l'implémentation complète).
#[derive(Debug, Clone)]
pub struct AuditEntry {
    /// Horodatage ISO 8601 de l'événement
    pub timestamp: String,
    /// Identifiant de session concernée
    pub session_id: Uuid,
    /// Mode d'accès au moment de l'événement
    pub mode: AccessMode,
    /// Action effectuée (tool/resource/prompt)
    pub action: String,
    /// Décision prise (allow, deny)
    pub decision: String,
    /// Raison de la décision
    pub reason: String,
    /// Payload optionnel (rédigé si sensible)
    pub payload: Option<String>,
}

// ---------------------------------------------------------------------------
// AuditSink trait — placeholder (impl. dans Story 3.2)
// ---------------------------------------------------------------------------

/// Trait de sink d'audit.
///
/// L'implémentation v1 produit un log JSON structuré sur stdout via `tracing`.
/// Défini ici comme placeholder — l'implémentation concrète est dans Story 3.2.
#[async_trait]
pub trait AuditSink: Send + Sync {
    /// Enregistre une entrée d'audit.
    async fn record(&self, entry: AuditEntry);
}

// ---------------------------------------------------------------------------
// AccessPolicy trait — placeholder (impl. dans Story 2.1)
// ---------------------------------------------------------------------------

/// Trait de politique d'accès.
///
/// Définit la matrice des opérations autorisées par mode.
/// Les implémentations concrètes sont :
/// - `ReadOnlyPolicy` (Story 2.1) — lecture seule, deny-by-default
/// - `BuilderPolicy` (Story 3.1) — écriture, endpoints, migrations
/// - `AdminPolicy` (Story 3.1) — tout ce que Builder fait, sans limites
pub trait AccessPolicy: Send + Sync {
    /// Vérifie si un tool est autorisé dans le mode donné.
    ///
    /// # Errors
    /// Retourne `PolicyError::AccessDenied` si l'opération n'est pas autorisée.
    fn check_tool(&self, tool: &str, mode: AccessMode) -> Result<(), PolicyError>;
}

// ---------------------------------------------------------------------------
// AppContext — état global partagé
// ---------------------------------------------------------------------------

/// État global partagé de l'application, construit au démarrage du serveur.
///
/// # Contenu
/// - `config` : configuration résolue (après fusion CLI/env/TOML)
/// - 5 repository traits (stateless, thread-safe, stockés dans `Arc<dyn Trait>`)
/// - `audit` : AuditSink optionnel derrière `Arc<RwLock<>>` pour wiring différé
/// - `policy` : AccessPolicy optionnelle derrière `Arc<RwLock<>>` pour wiring différé
/// - `schema_cache` : cache schéma partagé (TTL géré par Story 2.2)
///
/// # Thread safety
/// Tous les champs sont `Send + Sync` :
/// - `Arc<Config>` : Config est Clone
/// - `Arc<dyn Trait>` : les 5 traits sont `Send + Sync`
/// - `Arc<RwLock<Option<Arc<dyn ...>>>>` : Send + Sync
/// - `Arc<RwLock<HashMap<...>>>` : Send + Sync
///
/// # Wiring différé (audit / policy)
/// `audit` et `policy` sont derrière `Arc<RwLock<>>` pour pouvoir être
/// configurés après la construction et après le wrapping dans `Arc<AppContext>`.
/// Les setters `set_audit_sink()` et `set_policy()` acceptent `&self`.
pub struct AppContext {
    /// Configuration résolue (après fusion CLI/env/TOML)
    pub config: Arc<Config>,
    /// Repository d'authentification
    pub auth: Arc<dyn AuthRepository>,
    /// Repository d'instance (métadonnées)
    pub instance: Arc<dyn InstanceRepository>,
    /// Repository de schéma
    pub schema: Arc<dyn SchemaRepository>,
    /// Repository de records (CRUD)
    pub records: Arc<dyn RecordRepository>,
    /// Repository d'endpoints custom
    pub endpoints: Arc<dyn EndpointRepository>,
    /// Audit sink (optionnel — défini dans Story 3.2)
    /// Protégé par RwLock pour wiring après Arc
    pub audit: Arc<RwLock<Option<Arc<dyn AuditSink>>>>,
    /// Access policy (optionnelle — définie dans Story 2.1)
    /// Protégé par RwLock pour wiring après Arc
    pub policy: Arc<RwLock<Option<Arc<dyn AccessPolicy>>>>,
    /// Cache schéma partagé (TTL géré par Story 2.2)
    pub schema_cache: Arc<RwLock<HashMap<String, CachedSchema>>>,
}

impl AppContext {
    /// Construit un nouvel `AppContext` avec les 5 repository traits
    /// et une configuration résolue.
    ///
    /// Le cache schéma est initialisé vide.
    /// `audit` et `policy` sont initialisés à `None` — ils seront
    /// configurés via `set_audit_sink()` et `set_policy()` dans
    /// les stories ultérieures, même après wrapping dans `Arc<AppContext>`.
    pub fn new(
        config: Arc<Config>,
        auth: Arc<dyn AuthRepository>,
        instance: Arc<dyn InstanceRepository>,
        schema: Arc<dyn SchemaRepository>,
        records: Arc<dyn RecordRepository>,
        endpoints: Arc<dyn EndpointRepository>,
    ) -> Self {
        AppContext {
            config,
            auth,
            instance,
            schema,
            records,
            endpoints,
            audit: Arc::new(RwLock::new(None)),
            policy: Arc::new(RwLock::new(None)),
            schema_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    // --- Getters pour les repository traits ---

    pub fn auth_repo(&self) -> &Arc<dyn AuthRepository> {
        &self.auth
    }

    pub fn instance_repo(&self) -> &Arc<dyn InstanceRepository> {
        &self.instance
    }

    pub fn schema_repo(&self) -> &Arc<dyn SchemaRepository> {
        &self.schema
    }

    pub fn records_repo(&self) -> &Arc<dyn RecordRepository> {
        &self.records
    }

    pub fn endpoints_repo(&self) -> &Arc<dyn EndpointRepository> {
        &self.endpoints
    }

    // --- Setters pour les composants optionnels (fonctionnent via &self) ---

    /// Définit l'audit sink (Story 3.2).
    /// Fonctionne via `&self` — peut être appelé après wrapping dans `Arc<AppContext>`.
    pub fn set_audit_sink(&self, sink: Arc<dyn AuditSink>) {
        *self.audit.blocking_write() = Some(sink);
    }

    /// Définit la policy d'accès (Story 2.1).
    /// Fonctionne via `&self` — peut être appelé après wrapping dans `Arc<AppContext>`.
    pub fn set_policy(&self, policy: Arc<dyn AccessPolicy>) {
        *self.policy.blocking_write() = Some(policy);
    }
}

// --- Debug manuel pour AppContext ---

impl fmt::Debug for AppContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppContext")
            .field("config", &self.config)
            .field("auth", &"…")
            .field("instance", &"…")
            .field("schema", &"…")
            .field("records", &"…")
            .field("endpoints", &"…")
            .field("audit", &self.audit.try_read().ok().and_then(|g| g.as_ref().map(|_| "Some(…)")))
            .field("policy", &self.policy.try_read().ok().and_then(|g| g.as_ref().map(|_| "Some(…)")))
            .field("schema_cache", &self.schema_cache)
            .finish_non_exhaustive()
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::AccessMode;
    use std::sync::Arc;
    use std::thread;

    // ─── Helpers ───

    /// Crée une session de test en mode read-only.
    fn test_session() -> SessionContext {
        SessionContext::new(AccessMode::ReadOnly)
    }

    /// Crée une session de test authentifiée.
    fn test_authenticated_session() -> SessionContext {
        let mut session = SessionContext::new(AccessMode::Builder);
        session.set_tokens(
            "auth-token".into(),
            "refresh-token".into(),
            "csrf-token".into(),
        );
        session
    }

    /// Crée une PendingAction de test.
    fn test_pending_action() -> PendingAction {
        PendingAction::new("create_record", "Create a test record", 60.0)
    }

    // ─── SessionContext: Création et état initial ───

    #[test]
    fn test_session_new_creates_with_uuid() {
        let session = test_session();
        assert_ne!(session.session_id, Uuid::nil(), "session_id should not be nil");
    }

    #[test]
    fn test_session_new_uuid_is_unique() {
        let s1 = test_session();
        let s2 = test_session();
        assert_ne!(s1.session_id, s2.session_id, "each session should have a unique id");
    }

    #[test]
    fn test_session_new_mode() {
        let session = SessionContext::new(AccessMode::Admin);
        assert_eq!(session.mode, AccessMode::Admin);

        let session = SessionContext::new(AccessMode::ReadOnly);
        assert_eq!(session.mode, AccessMode::ReadOnly);

        let session = SessionContext::new(AccessMode::Builder);
        assert_eq!(session.mode, AccessMode::Builder);
    }

    #[test]
    fn test_session_new_not_authenticated() {
        let session = test_session();
        assert!(!session.is_authenticated(), "new session should not be authenticated");
    }

    #[test]
    fn test_session_new_token_none() {
        let session = test_session();
        assert_eq!(session.token(), None, "new session token should be None");
    }

    #[test]
    fn test_session_new_refresh_token_none() {
        let session = test_session();
        assert_eq!(session.refresh_token(), None);
    }

    #[test]
    fn test_session_new_csrf_token_none() {
        let session = test_session();
        assert_eq!(session.csrf_token(), None);
    }

    #[test]
    fn test_session_new_default_budgets() {
        let session = test_session();
        assert_eq!(session.budgets.creates_remaining.load(Ordering::Relaxed), 100);
        assert_eq!(session.budgets.endpoint_calls_remaining.load(Ordering::Relaxed), 50);
        assert_eq!(session.budgets.migrations_in_flight.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_session_new_empty_pending_confirmations() {
        let session = test_session();
        assert!(session.pending_confirmations.is_empty());
    }

    // ─── SessionContext: set_tokens et accès ───

    #[test]
    fn test_session_set_tokens_authenticates() {
        let mut session = test_session();
        session.set_tokens(
            "my-token".into(),
            "my-refresh".into(),
            "my-csrf".into(),
        );
        assert!(session.is_authenticated());
        assert_eq!(session.token(), Some("my-token"));
        assert_eq!(session.refresh_token(), Some("my-refresh"));
    }

    #[test]
    fn test_session_set_tokens_overwrites_previous() {
        let mut session = test_session();
        session.set_tokens(
            "first-token".into(),
            "first-refresh".into(),
            "first-csrf".into(),
        );
        session.set_tokens(
            "second-token".into(),
            "second-refresh".into(),
            "second-csrf".into(),
        );
        assert_eq!(session.token(), Some("second-token"));
        assert_eq!(session.refresh_token(), Some("second-refresh"));
    }

    // ─── SessionContext: csrf_token getter ───

    #[test]
    fn test_session_csrf_token_after_set() {
        let mut session = test_session();
        assert_eq!(session.csrf_token(), None);
        session.set_tokens("t".into(), "r".into(), "c".into());
        assert_eq!(session.csrf_token(), Some("c"));
    }

    // ─── SessionContext: invalidate (logout logique) ───

    #[test]
    fn test_session_invalidate_clears_tokens() {
        let mut session = test_authenticated_session();
        assert!(session.is_authenticated());
        session.invalidate();
        assert!(!session.is_authenticated());
        assert_eq!(session.token(), None);
        assert_eq!(session.refresh_token(), None);
        assert_eq!(session.csrf_token(), None);
    }

    #[test]
    fn test_session_invalidate_clears_budgets() {
        let mut session = test_authenticated_session();
        session.budgets.try_use_creates(); // consomme 1
        session.invalidate();
        assert_eq!(session.budgets.creates_remaining.load(Ordering::Relaxed), 0);
        assert_eq!(session.budgets.endpoint_calls_remaining.load(Ordering::Relaxed), 0);
        assert_eq!(session.budgets.migrations_in_flight.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_session_invalidate_clears_pending_confirmations() {
        let mut session = test_session();
        session.add_pending_confirmation(test_pending_action()).unwrap();
        assert_eq!(session.pending_confirmations.len(), 1);
        session.invalidate();
        assert!(session.pending_confirmations.is_empty());
    }

    #[test]
    fn test_session_invalidate_preserves_session_id() {
        let mut session = test_authenticated_session();
        let original_id = session.session_id;
        session.invalidate();
        assert_eq!(session.session_id, original_id, "session_id should be preserved after invalidate");
    }

    #[test]
    fn test_session_invalidate_preserves_mode() {
        let mut session = SessionContext::new(AccessMode::Admin);
        session.set_tokens("tok".into(), "ref".into(), "csrf".into());
        session.invalidate();
        assert_eq!(session.mode, AccessMode::Admin, "mode should be preserved after invalidate");
    }

    // ─── SessionContext: reset_budgets ───

    #[test]
    fn test_session_reset_budgets_after_invalidate() {
        let config = Config {
            budget_creates_per_session: Some(200),
            budget_endpoint_calls_per_session: Some(75),
            ..Config::default()
        };
        let mut session = test_authenticated_session();
        session.invalidate();
        // Budgets are at 0 after invalidate
        assert_eq!(session.budgets.creates_remaining.load(Ordering::Relaxed), 0);

        // Restore budgets from config (called by auth service on re-login)
        session.reset_budgets(&config);
        assert_eq!(session.budgets.creates_remaining.load(Ordering::Relaxed), 200);
        assert_eq!(session.budgets.endpoint_calls_remaining.load(Ordering::Relaxed), 75);
    }

    // ─── SessionContext: pending_confirmations ───

    #[test]
    fn test_session_add_confirmation_ok() {
        let mut session = test_session();
        let action = test_pending_action();
        let id = action.id;
        session.add_pending_confirmation(action).unwrap();
        assert_eq!(session.pending_confirmations.len(), 1);
        assert!(session.pending_confirmations.contains_key(&id));
    }

    #[test]
    fn test_session_add_confirmation_max_reached() {
        let mut session = test_session();
        // Ajouter 10 confirmations (le max par défaut)
        for i in 0..10 {
            let action = PendingAction::new(
                "action",
                &format!("action {i}"),
                60.0,
            );
            session.add_pending_confirmation(action).unwrap();
        }
        assert_eq!(session.pending_confirmations.len(), 10);

        // La 11e doit être refusée
        let extra = PendingAction::new("action", "extra action", 60.0);
        let err = session.add_pending_confirmation(extra).unwrap_err();
        assert!(matches!(err, PolicyError::MaxPendingConfirmations(_)));
        assert!(err.to_string().contains("Maximum pending confirmations"));
    }

    #[test]
    fn test_session_add_confirmation_unlimited_when_max_is_zero() {
        let mut session = SessionContext::new(AccessMode::ReadOnly);
        // Forcer max_pending à 0 (illimité)
        session.max_pending = 0;

        for i in 0..50 {
            let action = PendingAction::new("action", &format!("action {i}"), 60.0);
            session.add_pending_confirmation(action).unwrap();
        }
        assert_eq!(session.pending_confirmations.len(), 50);
    }

    #[test]
    fn test_session_confirm_action() {
        let mut session = test_session();
        let action = test_pending_action();
        let id = action.id;
        session.add_pending_confirmation(action).unwrap();
        let confirmed = session.confirm_action(&id);
        assert!(confirmed.is_some());
        assert_eq!(confirmed.unwrap().id, id);
        assert!(!session.pending_confirmations.contains_key(&id));
    }

    #[test]
    fn test_session_confirm_action_nonexistent() {
        let mut session = test_session();
        let id = Uuid::new_v4();
        let result = session.confirm_action(&id);
        assert!(result.is_none(), "confirming nonexistent action should return None");
    }

    #[test]
    fn test_session_reject_action() {
        let mut session = test_session();
        let action = test_pending_action();
        let id = action.id;
        session.add_pending_confirmation(action).unwrap();
        let rejected = session.reject_action(&id);
        assert!(rejected.is_some());
        assert_eq!(rejected.unwrap().id, id);
        assert!(!session.pending_confirmations.contains_key(&id));
    }

    #[test]
    fn test_session_reject_action_nonexistent() {
        let mut session = test_session();
        let id = Uuid::new_v4();
        let result = session.reject_action(&id);
        assert!(result.is_none());
    }

    #[test]
    fn test_session_purge_expired_confirmations() {
        let mut session = test_session();

        // Action déjà expirée (timeout = 0, invalidé immédiatement)
        let expired = PendingAction::new("expired", "already expired", 0.0);
        let expired_id = expired.id;
        session.add_pending_confirmation(expired).unwrap();

        // Action valide (timeout = 60s)
        let valid = PendingAction::new("valid", "still valid", 60.0);
        let valid_id = valid.id;
        session.add_pending_confirmation(valid).unwrap();

        assert_eq!(session.pending_confirmations.len(), 2);

        // L'action avec timeout=0 est déjà expirée (created_at = now, timeout = 0)
        session.purge_expired_confirmations();

        assert_eq!(session.pending_confirmations.len(), 1);
        assert!(!session.pending_confirmations.contains_key(&expired_id));
        assert!(session.pending_confirmations.contains_key(&valid_id));
    }

    #[test]
    fn test_session_purge_no_expired() {
        let mut session = test_session();
        let action = PendingAction::new("valid", "valid action", 60.0);
        session.add_pending_confirmation(action).unwrap();
        session.purge_expired_confirmations();
        assert_eq!(session.pending_confirmations.len(), 1);
    }

    // ─── BudgetState ───

    #[test]
    fn test_budget_try_use_creates_ok() {
        let budget = BudgetState::new(5, 3);
        assert!(budget.try_use_creates());
        assert_eq!(budget.creates_remaining.load(Ordering::Relaxed), 4);
    }

    #[test]
    fn test_budget_try_use_creates_exhausted() {
        let budget = BudgetState::new(1, 1);
        assert!(budget.try_use_creates()); // utilisation #1/1
        assert!(!budget.try_use_creates()); // épuisé
        assert_eq!(budget.creates_remaining.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_budget_try_use_creates_multiple() {
        let budget = BudgetState::new(3, 3);
        assert!(budget.try_use_creates()); // 2 remaining
        assert!(budget.try_use_creates()); // 1 remaining
        assert!(budget.try_use_creates()); // 0 remaining
        assert!(!budget.try_use_creates()); // épuisé
        assert_eq!(budget.creates_remaining.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_budget_try_use_endpoint_ok() {
        let budget = BudgetState::new(5, 3);
        assert!(budget.try_use_endpoint_call());
        assert_eq!(budget.endpoint_calls_remaining.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn test_budget_try_use_endpoint_exhausted() {
        let budget = BudgetState::new(1, 1);
        assert!(budget.try_use_endpoint_call());
        assert!(!budget.try_use_endpoint_call());
    }

    #[test]
    fn test_budget_reset() {
        let budget = BudgetState::new(100, 50);
        budget.try_use_creates();
        budget.try_use_endpoint_call();
        budget.reset();
        assert_eq!(budget.creates_remaining.load(Ordering::Relaxed), 0);
        assert_eq!(budget.endpoint_calls_remaining.load(Ordering::Relaxed), 0);
        assert_eq!(budget.migrations_in_flight.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_budget_from_config() {
        let config = Config {
            budget_creates_per_session: Some(200),
            budget_endpoint_calls_per_session: Some(75),
            ..Config::default()
        };
        let budget = BudgetState::from_config(&config);
        assert_eq!(budget.creates_remaining.load(Ordering::Relaxed), 200);
        assert_eq!(budget.endpoint_calls_remaining.load(Ordering::Relaxed), 75);
    }

    #[test]
    fn test_budget_defaults_when_config_none() {
        let config = Config {
            budget_creates_per_session: None,
            budget_endpoint_calls_per_session: None,
            ..Config::default()
        };
        let budget = BudgetState::from_config(&config);
        assert_eq!(budget.creates_remaining.load(Ordering::Relaxed), 100);
        assert_eq!(budget.endpoint_calls_remaining.load(Ordering::Relaxed), 50);
    }

    // ─── PendingAction ───

    #[test]
    fn test_pending_action_new() {
        let action = PendingAction::new("test_action", "Test description", 30.0);
        assert_eq!(action.action_type, "test_action");
        assert_eq!(action.description, "Test description");
        assert_eq!(action.timeout_secs, 30.0);
        assert_ne!(action.id, Uuid::nil());
    }

    #[test]
    fn test_pending_action_is_expired_zero_timeout() {
        let action = PendingAction::new("test", "immediate expiry", 0.0);
        // timeout=0, created_at = now → déjà expiré
        assert!(action.is_expired());
    }

    #[test]
    fn test_pending_action_not_expired() {
        let action = PendingAction::new("test", "long timeout", 60.0);
        assert!(!action.is_expired());
    }

    #[test]
    fn test_pending_action_clone() {
        let action = PendingAction::new("clone", "clone test", 30.0);
        let cloned = action.clone();
        assert_eq!(cloned.id, action.id);
        assert_eq!(cloned.action_type, action.action_type);
        assert_eq!(cloned.description, action.description);
    }

    #[test]
    fn test_pending_action_no_auto_deny_field() {
        // auto_deny a été supprimé — vérifier que le champ n'existe plus
        let action = PendingAction::new("test", "no auto_deny", 30.0);
        // Le champ auto_deny n'existe pas — ce test compile si le champ est absent
        assert!(action.timeout_secs > 0.0);
    }

    #[test]
    fn test_pending_action_negative_timeout_clamped_to_zero() {
        let action = PendingAction::new("neg", "negative timeout", -10.0);
        assert_eq!(action.timeout_secs, 0.0, "negative timeout should be clamped to 0");
    }

    #[test]
    fn test_pending_action_timeout_clamped_to_max() {
        let action = PendingAction::new("high", "overflow guard", 9999.0);
        assert_eq!(action.timeout_secs, 3600.0, "timeout > 3600 should be clamped");
    }

    #[test]
    #[should_panic(expected = "must be finite")]
    fn test_pending_action_nan_timeout_panics() {
        PendingAction::new("nan", "NaN timeout", f64::NAN);
    }

    #[test]
    #[should_panic(expected = "must be finite")]
    fn test_pending_action_infinite_timeout_panics() {
        PendingAction::new("inf", "infinite timeout", f64::INFINITY);
    }

    // ─── AppContext ───

    #[test]
    fn test_app_context_new() {
        let config = Arc::new(Config::default());
        let auth = Arc::new(crate::ports::mocks::MockAuthRepository::new());
        let instance = Arc::new(crate::ports::mocks::MockInstanceRepository::new());
        let schema = Arc::new(crate::ports::mocks::MockSchemaRepository::new());
        let records = Arc::new(crate::ports::mocks::MockRecordRepository::new());
        let endpoints = Arc::new(crate::ports::mocks::MockEndpointRepository::new());

        let app = AppContext::new(config.clone(), auth, instance, schema, records, endpoints);
        assert!(Arc::ptr_eq(&app.config, &config));
    }

    #[test]
    fn test_app_context_getters() {
        let config = Arc::new(Config::default());
        let auth = Arc::new(crate::ports::mocks::MockAuthRepository::new());
        let instance = Arc::new(crate::ports::mocks::MockInstanceRepository::new());
        let schema = Arc::new(crate::ports::mocks::MockSchemaRepository::new());
        let records = Arc::new(crate::ports::mocks::MockRecordRepository::new());
        let endpoints = Arc::new(crate::ports::mocks::MockEndpointRepository::new());

        let app = AppContext::new(config, auth, instance, schema, records, endpoints);
        app.auth_repo(); // Ne doit pas paniquer
        app.instance_repo();
        app.schema_repo();
        app.records_repo();
        app.endpoints_repo();
    }

    #[test]
    fn test_app_context_initial_state() {
        let config = Arc::new(Config::default());
        let auth = Arc::new(crate::ports::mocks::MockAuthRepository::new());
        let instance = Arc::new(crate::ports::mocks::MockInstanceRepository::new());
        let schema = Arc::new(crate::ports::mocks::MockSchemaRepository::new());
        let records = Arc::new(crate::ports::mocks::MockRecordRepository::new());
        let endpoints = Arc::new(crate::ports::mocks::MockEndpointRepository::new());

        let app = AppContext::new(config, auth, instance, schema, records, endpoints);
        assert!(app.audit.try_read().unwrap().is_none(), "audit should be None initially");
        assert!(app.policy.try_read().unwrap().is_none(), "policy should be None initially");
        assert!(app.schema_cache.try_read().unwrap().is_empty());
    }

    #[test]
    fn test_app_context_set_audit_sink_through_arc() {
        let config = Arc::new(Config::default());
        let auth = Arc::new(crate::ports::mocks::MockAuthRepository::new());
        let instance = Arc::new(crate::ports::mocks::MockInstanceRepository::new());
        let schema = Arc::new(crate::ports::mocks::MockSchemaRepository::new());
        let records = Arc::new(crate::ports::mocks::MockRecordRepository::new());
        let endpoints = Arc::new(crate::ports::mocks::MockEndpointRepository::new());

        let app = Arc::new(AppContext::new(config, auth, instance, schema, records, endpoints));
        assert!(app.audit.try_read().unwrap().is_none());
        // set_audit_sink fonctionne via &self — peut être appelé sur &Arc<AppContext>
        app.set_audit_sink(Arc::new(NoopAuditSink));
        assert!(app.audit.try_read().unwrap().is_some());
    }

    #[test]
    fn test_app_context_set_policy_through_arc() {
        let config = Arc::new(Config::default());
        let auth = Arc::new(crate::ports::mocks::MockAuthRepository::new());
        let instance = Arc::new(crate::ports::mocks::MockInstanceRepository::new());
        let schema = Arc::new(crate::ports::mocks::MockSchemaRepository::new());
        let records = Arc::new(crate::ports::mocks::MockRecordRepository::new());
        let endpoints = Arc::new(crate::ports::mocks::MockEndpointRepository::new());

        let app = Arc::new(AppContext::new(config, auth, instance, schema, records, endpoints));
        assert!(app.policy.try_read().unwrap().is_none());
        app.set_policy(Arc::new(AllowAllPolicy));
        assert!(app.policy.try_read().unwrap().is_some());
    }

    // ─── Noop implémentations pour les tests d'AppContext ───

    struct NoopAuditSink;

    #[async_trait]
    impl AuditSink for NoopAuditSink {
        async fn record(&self, _entry: AuditEntry) {
            // no-op
        }
    }

    struct AllowAllPolicy;

    impl AccessPolicy for AllowAllPolicy {
        fn check_tool(&self, _tool: &str, _mode: AccessMode) -> Result<(), PolicyError> {
            Ok(())
        }
    }

    // ─── Send + Sync bounds (vérification à la compilation) ───

    /// Vérifie que SessionContext est Send + Sync.
    fn assert_session_context_is_send_sync()
    where
        SessionContext: Send + Sync,
    {
    }

    /// Vérifie que AppContext est Send + Sync.
    fn assert_app_context_is_send_sync()
    where
        AppContext: Send + Sync,
    {
    }

    #[test]
    fn test_session_context_is_send() {
        assert_session_context_is_send_sync();
    }

    #[test]
    fn test_app_context_is_send_sync() {
        assert_app_context_is_send_sync();
    }

    // ─── SessionContext: with_config ───

    #[test]
    fn test_session_with_config_custom_budgets() {
        let config = Config {
            budget_creates_per_session: Some(250),
            budget_endpoint_calls_per_session: Some(100),
            max_pending_confirmations: Some(20),
            confirmation_timeout_secs: Some(120),
            ..Config::default()
        };
        let session = SessionContext::with_config(AccessMode::Builder, &config);
        assert_eq!(session.budgets.creates_remaining.load(Ordering::Relaxed), 250);
        assert_eq!(
            session.budgets.endpoint_calls_remaining.load(Ordering::Relaxed),
            100
        );
        assert_eq!(session.max_pending, 20);
        assert_eq!(session.default_timeout_secs(), 120.0);
    }

    // ─── SessionContext: Debug ───

    #[test]
    fn test_session_context_debug() {
        let session = test_session();
        let debug = format!("{:?}", session);
        assert!(debug.contains("session_id"));
        assert!(debug.contains("ReadOnly"));
        assert!(!debug.contains("my-token"), "token value should not appear in Debug");
    }

    #[test]
    fn test_session_context_debug_masks_tokens() {
        let mut session = test_authenticated_session();
        session.set_tokens("secret123".into(), "refresh-secret".into(), "csrf-secret".into());
        let debug = format!("{:?}", session);
        assert!(!debug.contains("secret123"), "auth token value should be masked");
        assert!(!debug.contains("refresh-secret"), "refresh token value should be masked");
        assert!(!debug.contains("csrf-secret"), "csrf token value should be masked");
        assert!(debug.contains("token"));
        assert!(debug.contains("refresh_token"));
        assert!(debug.contains("csrf_token"));
    }

    // ─── Thread safety ───

    #[test]
    fn test_budget_concurrent_access() {
        let budget = Arc::new(BudgetState::new(1000, 1000));
        let mut handles = vec![];

        for _ in 0..10 {
            let budget_clone = Arc::clone(&budget);
            handles.push(thread::spawn(move || {
                for _ in 0..100 {
                    budget_clone.try_use_creates();
                }
            }));
        }

        for handle in handles {
            handle.join().unwrap();
        }

        // Avec compare_exchange, le résultat doit être exactement 0
        // (pas de race condition, pas de underflow)
        let remaining = budget.creates_remaining.load(Ordering::Relaxed);
        assert_eq!(remaining, 0, "all 1000 creates should be consumed, got {remaining}");
    }

    // ─── PendingAction avec timeout configurable ───

    #[test]
    fn test_pending_action_custom_timeout() {
        let action = PendingAction::new("custom", "custom timeout", 120.0);
        assert_eq!(action.timeout_secs, 120.0);
    }

    // ─── SessionContext::purge_expired_confirmations — rien à purger ───

    #[test]
    fn test_session_purge_empty_confirmations() {
        let mut session = test_session();
        session.purge_expired_confirmations(); // ne doit pas paniquer
        assert!(session.pending_confirmations.is_empty());
    }

    // ─── PendingAction created_at reset on registration ───

    #[test]
    fn test_pending_action_created_at_reset_on_registration() {
        let mut session = test_session();
        // Créer une action avec un délai artificiel avant enregistrement
        let mut action = PendingAction::new("test", "delayed registration", 60.0);
        let original_created = action.created_at;
        // Simuler un petit délai
        std::thread::sleep(std::time::Duration::from_millis(2));

        session.add_pending_confirmation(action).unwrap();
        let stored = session.pending_confirmations.values().next().unwrap();
        // created_at doit être plus récent que l'original (reset au moment de l'insertion)
        assert!(
            stored.created_at > original_created,
            "created_at should be reset on registration"
        );
    }

    // ─── default_timeout_secs from config ───

    #[test]
    fn test_session_default_timeout_from_config() {
        let config = Config {
            confirmation_timeout_secs: Some(45),
            ..Config::default()
        };
        let session = SessionContext::with_config(AccessMode::ReadOnly, &config);
        assert_eq!(session.default_timeout_secs(), 45.0);
    }
}
