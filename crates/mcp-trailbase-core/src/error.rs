use thiserror::Error;

// ---------------------------------------------------------------------------
// BackendError
// ---------------------------------------------------------------------------

/// Erreur de la couche backend (communication HTTP avec TrailBase).
#[derive(Error, Debug, Clone)]
#[non_exhaustive]
pub enum BackendError {
    #[error("Authentication failed: {0}")]
    Auth(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    /// Erreur réseau (message uniquement — la cause racine est dans le message).
    #[error("Network error: {0}")]
    Network(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

// ---------------------------------------------------------------------------
// PolicyError
// ---------------------------------------------------------------------------

/// Erreur de la couche permissions (policy / guard).
#[derive(Error, Debug, Clone)]
#[non_exhaustive]
pub enum PolicyError {
    #[error("Access denied: {0}")]
    AccessDenied(String),

    #[error("Budget exceeded: {0}")]
    BudgetExceeded(String),

    #[error("Confirmation rejected: {0}")]
    ConfirmationRejected(String),

    #[error("Confirmation timeout: {0}")]
    ConfirmationTimeout(String),

    #[error("Maximum pending confirmations reached: {0}")]
    MaxPendingConfirmations(String),

    #[error("Internal policy error: {0}")]
    Internal(String),
}

// ---------------------------------------------------------------------------
// McpError
// ---------------------------------------------------------------------------

/// Erreur de la couche MCP (exposition au protocole).
/// Les variants correspondent aux 9 types d'erreur standardisés MCP.
#[derive(Error, Debug, Clone)]
#[non_exhaustive]
pub enum McpError {
    #[error("Auth error: {0}")]
    Auth(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Budget exceeded: {0}")]
    BudgetExceeded(String),

    #[error("Confirmation rejected: {0}")]
    ConfirmationRejected(String),

    #[error("Confirmation timeout: {0}")]
    ConfirmationTimeout(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Rate limited: {0}")]
    RateLimited(String),
}

// ===========================================================================
// Conversions (From traits)
// ===========================================================================

// --- BackendError → PolicyError ---

impl From<BackendError> for PolicyError {
    fn from(err: BackendError) -> Self {
        match err {
            BackendError::Auth(msg) => PolicyError::AccessDenied(format!("auth: {msg}")),
            BackendError::Forbidden(msg) => PolicyError::AccessDenied(msg),
            BackendError::Network(msg) => PolicyError::Internal(format!("network error during policy check: {msg}")),
            BackendError::Internal(msg) => PolicyError::Internal(msg),
            // Les erreurs NotFound/Validation n'ont pas d'équivalent
            // direct en policy → Internal avec contexte.
            BackendError::NotFound(msg) => PolicyError::Internal(format!("not found during policy check: {msg}")),
            BackendError::Validation(msg) => PolicyError::Internal(format!("validation error during policy check: {msg}")),
        }
    }
}

// --- BackendError → McpError ---

impl From<BackendError> for McpError {
    fn from(err: BackendError) -> Self {
        match err {
            BackendError::Auth(msg) => McpError::Auth(msg),
            BackendError::Forbidden(msg) => McpError::Forbidden(msg),
            BackendError::NotFound(msg) => McpError::NotFound(msg),
            BackendError::Validation(msg) => McpError::Validation(msg),
            BackendError::Network(msg) => McpError::Network(msg),
            BackendError::Internal(msg) => McpError::Internal(msg),
        }
    }
}

// --- PolicyError → McpError ---

impl From<PolicyError> for McpError {
    fn from(err: PolicyError) -> Self {
        match err {
            PolicyError::AccessDenied(msg) => McpError::Forbidden(msg),
            PolicyError::BudgetExceeded(msg) => McpError::BudgetExceeded(msg),
            PolicyError::ConfirmationRejected(msg) => McpError::ConfirmationRejected(msg),
            PolicyError::ConfirmationTimeout(msg) => McpError::ConfirmationTimeout(msg),
            PolicyError::MaxPendingConfirmations(msg) => {
                McpError::BudgetExceeded(format!("max pending confirmations reached: {msg}"))
            }
            PolicyError::Internal(msg) => McpError::Internal(msg),
        }
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // --- BackendError Display ---

    #[test]
    fn test_backend_error_display_auth() {
        let err = BackendError::Auth("invalid credentials".to_string());
        assert_eq!(err.to_string(), "Authentication failed: invalid credentials");
    }

    #[test]
    fn test_backend_error_display_forbidden() {
        let err = BackendError::Forbidden("no access".to_string());
        assert_eq!(err.to_string(), "Forbidden: no access");
    }

    #[test]
    fn test_backend_error_display_not_found() {
        let err = BackendError::NotFound("table missing".to_string());
        assert_eq!(err.to_string(), "Not found: table missing");
    }

    #[test]
    fn test_backend_error_display_validation() {
        let err = BackendError::Validation("bad input".to_string());
        assert_eq!(err.to_string(), "Validation error: bad input");
    }

    #[test]
    fn test_backend_error_display_internal() {
        let err = BackendError::Internal("something broke".to_string());
        assert_eq!(err.to_string(), "Internal error: something broke");
    }

    // --- PolicyError Display ---

    #[test]
    fn test_policy_error_display_access_denied() {
        let err = PolicyError::AccessDenied("not in mode".to_string());
        assert_eq!(err.to_string(), "Access denied: not in mode");
    }

    #[test]
    fn test_policy_error_display_budget_exceeded() {
        let err = PolicyError::BudgetExceeded("100 ops limit".to_string());
        assert_eq!(err.to_string(), "Budget exceeded: 100 ops limit");
    }

    #[test]
    fn test_policy_error_display_confirmation_rejected() {
        let err = PolicyError::ConfirmationRejected("user said no".to_string());
        assert_eq!(err.to_string(), "Confirmation rejected: user said no");
    }

    #[test]
    fn test_policy_error_display_confirmation_timeout() {
        let err = PolicyError::ConfirmationTimeout("took too long".to_string());
        assert_eq!(err.to_string(), "Confirmation timeout: took too long");
    }

    #[test]
    fn test_policy_error_display_max_pending() {
        let err = PolicyError::MaxPendingConfirmations("too many".to_string());
        assert_eq!(err.to_string(), "Maximum pending confirmations reached: too many");
    }

    #[test]
    fn test_policy_error_display_internal() {
        let err = PolicyError::Internal("policy engine failed".to_string());
        assert_eq!(err.to_string(), "Internal policy error: policy engine failed");
    }

    // --- McpError Display ---

    #[test]
    fn test_mcp_error_display_auth() {
        let err = McpError::Auth("session expired".to_string());
        assert_eq!(err.to_string(), "Auth error: session expired");
    }

    #[test]
    fn test_mcp_error_display_forbidden() {
        let err = McpError::Forbidden("no rights".to_string());
        assert_eq!(err.to_string(), "Forbidden: no rights");
    }

    #[test]
    fn test_mcp_error_display_not_found() {
        let err = McpError::NotFound("table gone".to_string());
        assert_eq!(err.to_string(), "Not found: table gone");
    }

    #[test]
    fn test_mcp_error_display_budget_exceeded() {
        let err = McpError::BudgetExceeded("limit hit".to_string());
        assert_eq!(err.to_string(), "Budget exceeded: limit hit");
    }

    #[test]
    fn test_mcp_error_display_rate_limited() {
        let err = McpError::RateLimited("too fast".to_string());
        assert_eq!(err.to_string(), "Rate limited: too fast");
    }

    // --- Error trait (std::error::Error) ---

    #[test]
    fn test_backend_error_is_std_error() {
        fn assert_std_error<E: std::error::Error>() {}
        assert_std_error::<BackendError>();
    }

    #[test]
    fn test_policy_error_is_std_error() {
        fn assert_std_error<E: std::error::Error>() {}
        assert_std_error::<PolicyError>();
    }

    #[test]
    fn test_mcp_error_is_std_error() {
        fn assert_std_error<E: std::error::Error>() {}
        assert_std_error::<McpError>();
    }

    // --- From<BackendError> for PolicyError ---

    #[test]
    fn test_from_backend_auth_to_policy() {
        let backend = BackendError::Auth("bad token".to_string());
        let policy: PolicyError = backend.into();
        assert!(matches!(policy, PolicyError::AccessDenied(_)));
        assert!(policy.to_string().contains("auth"));
    }

    #[test]
    fn test_from_backend_forbidden_to_policy() {
        let backend = BackendError::Forbidden("blocked".to_string());
        let policy: PolicyError = backend.into();
        assert!(matches!(policy, PolicyError::AccessDenied(_)));
    }

    #[test]
    fn test_from_backend_internal_to_policy() {
        let backend = BackendError::Internal("cache fail".to_string());
        let policy: PolicyError = backend.into();
        assert!(matches!(policy, PolicyError::Internal(_)));
    }

    #[test]
    fn test_from_backend_not_found_to_policy() {
        let backend = BackendError::NotFound("missing".to_string());
        let policy: PolicyError = backend.into();
        assert!(matches!(policy, PolicyError::Internal(_)));
    }

    // --- From<BackendError> for McpError ---

    #[test]
    fn test_from_backend_auth_to_mcp() {
        let backend = BackendError::Auth("bad".to_string());
        let mcp: McpError = backend.into();
        assert!(matches!(mcp, McpError::Auth(_)));
    }

    #[test]
    fn test_from_backend_forbidden_to_mcp() {
        let backend = BackendError::Forbidden("no".to_string());
        let mcp: McpError = backend.into();
        assert!(matches!(mcp, McpError::Forbidden(_)));
    }

    #[test]
    fn test_from_backend_not_found_to_mcp() {
        let backend = BackendError::NotFound("gone".to_string());
        let mcp: McpError = backend.into();
        assert!(matches!(mcp, McpError::NotFound(_)));
    }

    #[test]
    fn test_from_backend_validation_to_mcp() {
        let backend = BackendError::Validation("bad".to_string());
        let mcp: McpError = backend.into();
        assert!(matches!(mcp, McpError::Validation(_)));
    }

    #[test]
    fn test_from_backend_network_to_mcp() {
        let backend = BackendError::Network("timeout reached".to_string());
        let mcp: McpError = backend.into();
        assert!(matches!(mcp, McpError::Network(_)));
        assert!(mcp.to_string().contains("timeout reached"));
    }

    #[test]
    fn test_from_backend_network_to_policy() {
        let backend = BackendError::Network("connection refused:443".to_string());
        let policy: PolicyError = backend.into();
        assert!(matches!(policy, PolicyError::Internal(_)));
        assert!(policy.to_string().contains("connection refused:443"));
    }

    #[test]
    fn test_from_backend_internal_to_mcp() {
        let backend = BackendError::Internal("crash".to_string());
        let mcp: McpError = backend.into();
        assert!(matches!(mcp, McpError::Internal(_)));
    }

    // --- From<PolicyError> for McpError ---

    #[test]
    fn test_from_policy_access_denied_to_mcp() {
        let policy = PolicyError::AccessDenied("no".to_string());
        let mcp: McpError = policy.into();
        assert!(matches!(mcp, McpError::Forbidden(_)));
    }

    #[test]
    fn test_from_policy_budget_exceeded_to_mcp() {
        let policy = PolicyError::BudgetExceeded("limit".to_string());
        let mcp: McpError = policy.into();
        assert!(matches!(mcp, McpError::BudgetExceeded(_)));
    }

    #[test]
    fn test_from_policy_confirmation_rejected_to_mcp() {
        let policy = PolicyError::ConfirmationRejected("nope".to_string());
        let mcp: McpError = policy.into();
        assert!(matches!(mcp, McpError::ConfirmationRejected(_)));
    }

    #[test]
    fn test_from_policy_confirmation_timeout_to_mcp() {
        let policy = PolicyError::ConfirmationTimeout("too slow".to_string());
        let mcp: McpError = policy.into();
        assert!(matches!(mcp, McpError::ConfirmationTimeout(_)));
    }

    #[test]
    fn test_from_policy_internal_to_mcp() {
        let policy = PolicyError::Internal("engine".to_string());
        let mcp: McpError = policy.into();
        assert!(matches!(mcp, McpError::Internal(_)));
    }

    // --- Clone ---

    #[test]
    fn test_backend_error_clone() {
        let err = BackendError::Network("timeout".to_string());
        let cloned = err.clone();
        assert_eq!(err.to_string(), cloned.to_string());
    }

    #[test]
    fn test_policy_error_clone() {
        let err = PolicyError::AccessDenied("no".to_string());
        let cloned = err.clone();
        assert_eq!(err.to_string(), cloned.to_string());
    }

    #[test]
    fn test_mcp_error_clone() {
        let err = McpError::RateLimited("slow down".to_string());
        let cloned = err.clone();
        assert_eq!(err.to_string(), cloned.to_string());
    }
}
