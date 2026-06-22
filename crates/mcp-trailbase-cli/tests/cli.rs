//! Tests d'intégration CLI pour mcp-trailbase.
//!
//! Ces tests utilisent le binaire compilé et vérifient les codes de sortie
//! et les messages d'erreur pour divers scénarios de configuration.

use std::process::Command;

/// Chemin vers le binaire compilé (fourni par Cargo pour les tests d'intégration).
fn binary_path() -> String {
    std::env::var("CARGO_BIN_EXE_mcp-trailbase-cli")
        .unwrap_or_else(|_| "mcp-trailbase-cli".to_string())
}

#[test]
fn test_cli_smoke_valid_config() {
    let output = Command::new(binary_path())
        .args([
            "--mode",
            "read-only",
            "--transport",
            "stdio",
            "--url",
            "http://localhost:4000",
        ])
        .output()
        .expect("failed to execute binary");
    assert!(
        output.status.success(),
        "expected exit 0, got {}",
        output.status
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mode"), "stdout should contain 'mode'");
    assert!(
        stdout.contains("read-only"),
        "stdout should contain 'read-only'"
    );
    // Le mot de passe ne doit pas apparaître dans stdout
    assert!(!stdout.contains("password"), "password should NOT appear in stdout");
}

#[test]
fn test_cli_invalid_mode_rejected() {
    let output = Command::new(binary_path())
        .args([
            "--mode",
            "super-admin",
            "--url",
            "http://localhost:4000",
        ])
        .output()
        .expect("failed to execute binary");
    assert!(
        !output.status.success(),
        "expected non-zero exit for invalid mode"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    // clap formate l'erreur avec "invalid mode" dans le message
    assert!(
        stderr.contains("invalid mode") || stderr.contains("super-admin"),
        "stderr should mention the invalid mode\ngot: {stderr}"
    );
}

#[test]
fn test_cli_missing_mode_rejected() {
    let output = Command::new(binary_path())
        .args(["--url", "http://localhost:4000"])
        .output()
        .expect("failed to execute binary");
    assert!(
        !output.status.success(),
        "expected non-zero exit for missing mode"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("mode"),
        "stderr should mention missing mode\ngot: {stderr}"
    );
}

#[test]
fn test_cli_invalid_transport_rejected() {
    let output = Command::new(binary_path())
        .args([
            "--mode",
            "read-only",
            "--transport",
            "http",
            "--url",
            "http://localhost:4000",
        ])
        .output()
        .expect("failed to execute binary");
    assert!(
        !output.status.success(),
        "expected non-zero exit for invalid transport"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("transport") || stderr.contains("stdio"),
        "stderr should mention invalid transport\ngot: {stderr}"
    );
}

#[test]
fn test_cli_non_local_http_rejected() {
    let output = Command::new(binary_path())
        .args([
            "--mode",
            "read-only",
            "--transport",
            "stdio",
            "--url",
            "http://example.com",
        ])
        .output()
        .expect("failed to execute binary");
    assert!(
        !output.status.success(),
        "expected non-zero exit for non-local http URL"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("HTTPS"),
        "stderr should mention HTTPS requirement\ngot: {stderr}"
    );
}

#[test]
fn test_cli_resolved_config_output_is_valid_json() {
    let output = Command::new(binary_path())
        .args([
            "--mode",
            "admin",
            "--transport",
            "stdio",
            "--url",
            "http://localhost:4000",
        ])
        .output()
        .expect("failed to execute binary");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Vérifie que la sortie est du JSON valide
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("stdout should be valid JSON");
    assert_eq!(parsed["mode"], "admin");
    assert_eq!(parsed["url"], "http://localhost:4000");
    assert_eq!(parsed["transport"], "stdio");
}

#[test]
fn test_cli_password_not_in_output() {
    let output = Command::new(binary_path())
        .args([
            "--mode",
            "read-only",
            "--transport",
            "stdio",
            "--url",
            "http://localhost:4000",
            "--password",
            "s3cret!",
        ])
        .output()
        .expect("failed to execute binary");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Le mot de passe ne doit JAMAIS apparaître dans la sortie
    assert!(!stdout.contains("s3cret!"), "password leaked into stdout!");
    assert!(
        !stdout.contains("password"),
        "password field should not appear in stdout"
    );
}
