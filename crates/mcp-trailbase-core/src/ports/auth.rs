use async_trait::async_trait;
use serde_json::Value;

use crate::error::BackendError;

/// Port pour l'authentification TrailBase (email/password v1).
///
/// # Token ownership
/// Le token n'est PAS stocké dans l'implémentation. Il est passé
/// à chaque appel via le paramètre `token`. Voir SessionContext (Story 1.5).
///
/// # Auth flow
/// Contrairement aux autres traits qui utilisent `token: Option<&str>`,
/// AuthRepository suit le pattern auth-flow :
/// - `login()` n'a PAS de token — elle sert à l'obtenir
/// - `refresh_session()` prend un `refresh_token` dédié (pas un token d'accès)
/// - `logout()` REQUIERT un token actif (`&str` non-optionnel)
#[async_trait]
pub trait AuthRepository: Send + Sync {
    /// Login email/password.
    /// Retourne les tokens (auth, csrf, refresh) dans un objet JSON.
    /// Note : pas de paramètre token car login sert à l'obtenir.
    async fn login(&self, email: &str, password: &str) -> Result<Value, BackendError>;

    /// Refresh session avec un refresh token valide.
    /// Retourne de nouveaux tokens.
    async fn refresh_session(&self, refresh_token: &str) -> Result<Value, BackendError>;

    /// Logout — invalide la session côté serveur.
    /// Nécessite un token auth (session_token) valide — pas le refresh_token.
    async fn logout(&self, token: &str) -> Result<(), BackendError>;
}
