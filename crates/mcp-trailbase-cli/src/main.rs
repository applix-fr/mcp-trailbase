fn main() {
    println!("mcp-trailbase CLI");
}

#[cfg(test)]
mod tests {
    /// Vérifie que le CLI peut importer et utiliser les types du core.
    #[test]
    fn test_can_import_core_types() {
        // Types de domaine
        let _mode = mcp_trailbase_core::AccessMode::ReadOnly;
        let _risk = mcp_trailbase_core::RiskLevel::Safe;
        let _caps = mcp_trailbase_core::Capabilities::empty();
        let _id = mcp_trailbase_core::RecordId("test".to_string());

        // Types d'erreur
        let _be = mcp_trailbase_core::BackendError::Auth("x".to_string());
        let _pe = mcp_trailbase_core::PolicyError::AccessDenied("x".to_string());
        let _me = mcp_trailbase_core::McpError::NotFound("x".to_string());

        // Intention
        let _int = mcp_trailbase_core::Intention::new("test").unwrap();

        // RecordData
        let _rd = mcp_trailbase_core::RecordData::from(serde_json::json!({"k": "v"}));

        // TableInfo
        let _ti = mcp_trailbase_core::TableInfo::new("t", "table", true, 3);
    }
}
