use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

// ---------------------------------------------------------------------------
// AccessMode
// ---------------------------------------------------------------------------

/// Mode d'accès de l'agent. Détermine la visibilité et l'exécutabilité
/// des opérations (introspection progressive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum AccessMode {
    ReadOnly,
    Builder,
    Admin,
}

impl AccessMode {
    /// Retourne tous les modes valides (utile pour les messages d'erreur).
    pub fn all() -> &'static [AccessMode] {
        &[AccessMode::ReadOnly, AccessMode::Builder, AccessMode::Admin]
    }
}

impl FromStr for AccessMode {
    type Err = ParseAccessModeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "read-only" | "ro" => Ok(AccessMode::ReadOnly),
            "builder" | "b" => Ok(AccessMode::Builder),
            "admin" | "a" => Ok(AccessMode::Admin),
            _ => Err(ParseAccessModeError {
                provided: s.to_string(),
                valid: "read-only, builder, admin".to_string(),
            }),
        }
    }
}

impl fmt::Display for AccessMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessMode::ReadOnly => write!(f, "read-only"),
            AccessMode::Builder => write!(f, "builder"),
            AccessMode::Admin => write!(f, "admin"),
        }
    }
}

/// Erreur levée quand une chaîne ne correspond à aucun mode valide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseAccessModeError {
    pub provided: String,
    pub valid: String,
}

impl fmt::Display for ParseAccessModeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid access mode '{}': expected one of {}",
            self.provided, self.valid
        )
    }
}

impl std::error::Error for ParseAccessModeError {}

// ---------------------------------------------------------------------------
// RiskLevel
// ---------------------------------------------------------------------------

/// Niveau de risque d'une opération, déterminé par l'analyse heuristique
/// du contenu (mots-clés SQL, endpoint configuré, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum RiskLevel {
    Safe,
    Risky,
    Critical,
}

impl fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RiskLevel::Safe => write!(f, "safe"),
            RiskLevel::Risky => write!(f, "risky"),
            RiskLevel::Critical => write!(f, "critical"),
        }
    }
}

impl FromStr for RiskLevel {
    type Err = ParseRiskLevelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "safe" | "s" => Ok(RiskLevel::Safe),
            "risky" | "r" => Ok(RiskLevel::Risky),
            "critical" | "c" => Ok(RiskLevel::Critical),
            _ => Err(ParseRiskLevelError {
                provided: s.to_string(),
                valid: "safe, risky, critical".to_string(),
            }),
        }
    }
}

/// Erreur levée quand une chaîne ne correspond à aucun niveau de risque valide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseRiskLevelError {
    pub provided: String,
    pub valid: String,
}

impl fmt::Display for ParseRiskLevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid risk level '{}': expected one of {}",
            self.provided, self.valid
        )
    }
}

impl std::error::Error for ParseRiskLevelError {}

// ---------------------------------------------------------------------------
// Intention
// ---------------------------------------------------------------------------

/// Description textuelle de l'intention de l'agent, utilisée pour l'audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intention(String);

impl Intention {
    /// Crée une nouvelle intention si la chaîne n'est pas vide.
    pub fn new(s: &str) -> Result<Self, ParseIntentionError> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            Err(ParseIntentionError {
                reason: "intention cannot be empty".to_string(),
            })
        } else {
            Ok(Intention(trimmed.to_string()))
        }
    }

    /// Retourne une référence à la chaîne interne.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Intention {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Intention {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Erreur levée quand une intention est invalide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIntentionError {
    pub reason: String,
}

impl fmt::Display for ParseIntentionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid intention: {}", self.reason)
    }
}

impl std::error::Error for ParseIntentionError {}

// ---------------------------------------------------------------------------
// Capabilities
// ---------------------------------------------------------------------------

/// Capacités exposées par le serveur MCP pour le mode courant.
/// Chaque champ liste les opérations disponibles dans sa catégorie.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    pub read: Vec<String>,
    pub write: Vec<String>,
    pub migrate: Vec<String>,
    pub endpoints: Vec<String>,
    pub auth: Vec<String>,
    pub prompts: Vec<String>,
}

impl Capabilities {
    /// Crée des capacités vides (deny-by-default).
    pub fn empty() -> Self {
        Capabilities {
            read: Vec::new(),
            write: Vec::new(),
            migrate: Vec::new(),
            endpoints: Vec::new(),
            auth: Vec::new(),
            prompts: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// TableInfo
// ---------------------------------------------------------------------------

/// Information sommaire sur une table TrailBase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
    pub table_type: String,
    pub record_api: bool,
    pub columns_count: usize,
}

impl TableInfo {
    pub fn new(name: &str, table_type: &str, record_api: bool, columns_count: usize) -> Self {
        TableInfo {
            name: name.to_string(),
            table_type: table_type.to_string(),
            record_api,
            columns_count,
        }
    }
}

// ---------------------------------------------------------------------------
// RecordId
// ---------------------------------------------------------------------------

/// Identifiant unique d'un enregistrement TrailBase.
///
/// Validation: la chaîne interne ne peut pas être vide.
/// Construire via [`RecordId::new`] ou [`RecordId::from`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecordId(String);

impl RecordId {
    /// Crée un `RecordId` si la chaîne n'est pas vide.
    pub fn new(id: impl Into<String>) -> Result<Self, ParseRecordIdError> {
        let s = id.into();
        if s.is_empty() {
            Err(ParseRecordIdError {
                reason: "record ID cannot be empty".to_string(),
            })
        } else {
            Ok(RecordId(s))
        }
    }

    /// Retourne une référence à la chaîne interne.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consomme le `RecordId` et retourne la chaîne interne.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for RecordId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for RecordId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Erreur levée quand un ID d'enregistrement est invalide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseRecordIdError {
    pub reason: String,
}

impl fmt::Display for ParseRecordIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid record ID: {}", self.reason)
    }
}

impl std::error::Error for ParseRecordIdError {}

// ---------------------------------------------------------------------------
// RecordData
// ---------------------------------------------------------------------------

/// Wrapper pour les données d'un enregistrement sérialisé en JSON.
/// Newtype pattern pour éviter la confusion entre `serde_json::Value` générique
/// et une donnée d'enregistrement structurée.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordData(pub serde_json::Value);

impl From<serde_json::Value> for RecordData {
    fn from(value: serde_json::Value) -> Self {
        RecordData(value)
    }
}

impl AsRef<serde_json::Value> for RecordData {
    fn as_ref(&self) -> &serde_json::Value {
        &self.0
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // --- AccessMode ---

    #[test]
    fn test_access_mode_from_str_valid() {
        assert_eq!("read-only".parse::<AccessMode>().unwrap(), AccessMode::ReadOnly);
        assert_eq!("ro".parse::<AccessMode>().unwrap(), AccessMode::ReadOnly);
        assert_eq!("builder".parse::<AccessMode>().unwrap(), AccessMode::Builder);
        assert_eq!("b".parse::<AccessMode>().unwrap(), AccessMode::Builder);
        assert_eq!("admin".parse::<AccessMode>().unwrap(), AccessMode::Admin);
        assert_eq!("a".parse::<AccessMode>().unwrap(), AccessMode::Admin);
    }

    #[test]
    fn test_access_mode_from_str_invalid() {
        let err = "invalid".parse::<AccessMode>().unwrap_err();
        assert!(err.to_string().contains("invalid access mode"));
        assert!(err.to_string().contains("'invalid'"));
        assert!(err.to_string().contains("read-only, builder, admin"));
    }

    #[test]
    fn test_access_mode_display() {
        assert_eq!(AccessMode::ReadOnly.to_string(), "read-only");
        assert_eq!(AccessMode::Builder.to_string(), "builder");
        assert_eq!(AccessMode::Admin.to_string(), "admin");
    }

    #[test]
    fn test_access_mode_serde_roundtrip() {
        let json = serde_json::to_string(&AccessMode::ReadOnly).unwrap();
        assert_eq!(json, "\"read-only\"");
        let deserialized: AccessMode = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, AccessMode::ReadOnly);

        let json = serde_json::to_string(&AccessMode::Builder).unwrap();
        assert_eq!(json, "\"builder\"");
        let deserialized: AccessMode = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, AccessMode::Builder);

        let json = serde_json::to_string(&AccessMode::Admin).unwrap();
        assert_eq!(json, "\"admin\"");
        let deserialized: AccessMode = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, AccessMode::Admin);
    }

    #[test]
    fn test_access_mode_all() {
        let all = AccessMode::all();
        assert_eq!(all.len(), 3);
        assert!(all.contains(&AccessMode::ReadOnly));
        assert!(all.contains(&AccessMode::Builder));
        assert!(all.contains(&AccessMode::Admin));
    }

    // --- RiskLevel ---

    #[test]
    fn test_risk_level_display() {
        assert_eq!(RiskLevel::Safe.to_string(), "safe");
        assert_eq!(RiskLevel::Risky.to_string(), "risky");
        assert_eq!(RiskLevel::Critical.to_string(), "critical");
    }

    #[test]
    fn test_risk_level_serde() {
        let json = serde_json::to_string(&RiskLevel::Safe).unwrap();
        assert_eq!(json, "\"safe\"");
        let deserialized: RiskLevel = serde_json::from_str("\"safe\"").unwrap();
        assert_eq!(deserialized, RiskLevel::Safe);

        let json = serde_json::to_string(&RiskLevel::Critical).unwrap();
        assert_eq!(json, "\"critical\"");
        let deserialized: RiskLevel = serde_json::from_str("\"critical\"").unwrap();
        assert_eq!(deserialized, RiskLevel::Critical);
    }

    #[test]
    fn test_risk_level_debug_clone_copy() {
        let level = RiskLevel::Risky;
        let cloned = level;
        assert_eq!(format!("{:?}", cloned), "Risky");
    }

    // --- Intention ---

    #[test]
    fn test_intention_new_valid() {
        let intention = Intention::new("Create a test record").unwrap();
        assert_eq!(intention.as_str(), "Create a test record");
        assert_eq!(intention.to_string(), "Create a test record");
    }

    #[test]
    fn test_intention_new_empty() {
        let err = Intention::new("").unwrap_err();
        assert!(err.to_string().contains("cannot be empty"));
    }

    #[test]
    fn test_intention_new_whitespace() {
        let err = Intention::new("   ").unwrap_err();
        assert!(err.to_string().contains("cannot be empty"));
    }

    #[test]
    fn test_intention_as_ref() {
        let intention = Intention::new("explore").unwrap();
        let s: &str = intention.as_ref();
        assert_eq!(s, "explore");
    }

    // --- Capabilities ---

    #[test]
    fn test_capabilities_empty() {
        let caps = Capabilities::empty();
        assert!(caps.read.is_empty());
        assert!(caps.write.is_empty());
        assert!(caps.migrate.is_empty());
        assert!(caps.endpoints.is_empty());
        assert!(caps.auth.is_empty());
        assert!(caps.prompts.is_empty());
    }

    #[test]
    fn test_capabilities_serde() {
        let caps = Capabilities {
            read: vec!["get_record".to_string()],
            write: vec![],
            migrate: vec![],
            endpoints: vec![],
            auth: vec!["login".to_string()],
            prompts: vec![],
        };
        let json = serde_json::to_string(&caps).unwrap();
        assert!(json.contains("get_record"));
        assert!(json.contains("login"));

        let deserialized: Capabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.read, vec!["get_record"]);
    }

    // --- TableInfo ---

    #[test]
    fn test_table_info_new() {
        let table = TableInfo::new("users", "table", true, 5);
        assert_eq!(table.name, "users");
        assert_eq!(table.table_type, "table");
        assert!(table.record_api);
        assert_eq!(table.columns_count, 5);
    }

    #[test]
    fn test_table_info_serde() {
        let table = TableInfo::new("products", "view", false, 3);
        let json = serde_json::to_string(&table).unwrap();
        let deserialized: TableInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.name, "products");
        assert!(!deserialized.record_api);
    }

    // --- RecordId ---

    #[test]
    fn test_record_id_display() {
        let id = RecordId("abc-123".to_string());
        assert_eq!(id.to_string(), "abc-123");
    }

    #[test]
    fn test_record_id_as_ref() {
        let id = RecordId("xyz-789".to_string());
        let s: &str = id.as_ref();
        assert_eq!(s, "xyz-789");
    }

    #[test]
    fn test_record_id_hash_eq() {
        use std::collections::HashSet;
        let id1 = RecordId("same-id".to_string());
        let id2 = RecordId("same-id".to_string());
        let id3 = RecordId("other-id".to_string());
        let mut set = HashSet::new();
        set.insert(id1.clone());
        assert!(set.contains(&id1));
        assert!(set.contains(&id2));
        assert!(!set.contains(&id3));
    }

    // --- RecordData ---

    #[test]
    fn test_record_data_from_value() {
        let value = serde_json::json!({"name": "Alice", "age": 30});
        let data: RecordData = value.clone().into();
        let inner: &serde_json::Value = data.as_ref();
        assert_eq!(inner, &value);
    }

    #[test]
    fn test_record_data_serde_roundtrip() {
        let data = RecordData(serde_json::json!({"key": "val", "count": 42}));
        let json = serde_json::to_string(&data).unwrap();
        let deserialized: RecordData = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.0, data.0);
    }

    // --- RiskLevel FromStr ---

    #[test]
    fn test_risk_level_from_str_valid() {
        assert_eq!("safe".parse::<RiskLevel>().unwrap(), RiskLevel::Safe);
        assert_eq!("s".parse::<RiskLevel>().unwrap(), RiskLevel::Safe);
        assert_eq!("risky".parse::<RiskLevel>().unwrap(), RiskLevel::Risky);
        assert_eq!("r".parse::<RiskLevel>().unwrap(), RiskLevel::Risky);
        assert_eq!("critical".parse::<RiskLevel>().unwrap(), RiskLevel::Critical);
        assert_eq!("c".parse::<RiskLevel>().unwrap(), RiskLevel::Critical);
    }

    #[test]
    fn test_risk_level_from_str_invalid() {
        let err = "unknown".parse::<RiskLevel>().unwrap_err();
        assert!(err.to_string().contains("invalid risk level"));
        assert!(err.to_string().contains("'unknown'"));
        assert!(err.to_string().contains("safe, risky, critical"));
    }

    // --- ParseAccessModeError ---

    #[test]
    fn test_parse_access_mode_error_is_std_error() {
        fn assert_std_error<E: std::error::Error>() {}
        assert_std_error::<ParseAccessModeError>();
    }

    // --- ParseIntentionError ---

    #[test]
    fn test_parse_intention_error_is_std_error() {
        fn assert_std_error<E: std::error::Error>() {}
        assert_std_error::<ParseIntentionError>();
    }

    // --- ParseRiskLevelError ---

    #[test]
    fn test_parse_risk_level_error_is_std_error() {
        fn assert_std_error<E: std::error::Error>() {}
        assert_std_error::<ParseRiskLevelError>();
    }

    // --- ParseRecordIdError ---

    #[test]
    fn test_parse_record_id_error_is_std_error() {
        fn assert_std_error<E: std::error::Error>() {}
        assert_std_error::<ParseRecordIdError>();
    }
}
