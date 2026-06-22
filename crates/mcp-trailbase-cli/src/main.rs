use clap::Parser;
use mcp_trailbase_core::config::Config;
use std::str::FromStr;

/// Valide que le mode est l'une des valeurs autorisées (délègue à AccessMode).
fn parse_mode(s: &str) -> Result<String, String> {
    mcp_trailbase_core::AccessMode::from_str(s)
        .map(|_| s.to_string())
        .map_err(|_| format!(
            "invalid mode '{s}': expected one of read-only, builder, admin"
        ))
}

/// Valide que le transport est "stdio" (seul supporté en v1).
fn parse_transport(s: &str) -> Result<String, String> {
    let trimmed = s.trim();
    if trimmed == "stdio" {
        Ok(trimmed.to_string())
    } else {
        Err(format!(
            "invalid transport '{s}': only 'stdio' is supported in v1"
        ))
    }
}

/// mcp-trailbase — MCP server for TrailBase
#[derive(Parser, Debug)]
#[command(name = "mcp-trailbase")]
#[command(version, about = "MCP server for TrailBase BaaS", long_about = None)]
struct CliArgs {
    /// Access mode: read-only, builder, or admin
    #[arg(long, value_name = "MODE", value_parser = parse_mode)]
    mode: Option<String>,

    /// TrailBase instance URL (e.g., http://localhost:4000)
    #[arg(long, value_name = "URL")]
    url: Option<String>,

    /// MCP transport (stdio for v1)
    #[arg(long, value_name = "TRANSPORT", value_parser = parse_transport)]
    transport: Option<String>,

    /// Path to TOML config file
    #[arg(long, value_name = "PATH")]
    config: Option<String>,

    /// TrailBase account password.
    /// Can also be provided via MCP_TRAILBASE_PASSWORD environment variable.
    #[arg(long, value_name = "PASSWORD")]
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
        if !password.is_empty() {
            config.password = Some(password);
        }
    }

    // 5. Validate final config
    if let Err(e) = config.validate() {
        eprintln!("Config error: {e}");
        std::process::exit(1);
    }

    // 6. Display resolved config and exit
    // On masque le mot de passe dans la sortie pour éviter les fuites de secrets
    config.password = None;
    println!("{}", serde_json::to_string_pretty(&config)?);
    Ok(())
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
        let _id = mcp_trailbase_core::RecordId::new("test").unwrap();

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

        // Config
        let _config = mcp_trailbase_core::Config::default();
        let _error = mcp_trailbase_core::ConfigError::MissingField("test");
    }
}
