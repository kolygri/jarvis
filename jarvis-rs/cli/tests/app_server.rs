use std::path::Path;

use anyhow::Result;
use app_test_support::app_server_json_shutdown_event;
use predicates::str::contains;
use pretty_assertions::assert_eq;
use serde_json::json;
use tempfile::TempDir;

fn jarvis_command(jarvis_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(jarvis_utils_cargo_bin::cargo_bin("jarvis")?);
    cmd.env("JARVIS_HOME", jarvis_home);
    Ok(cmd)
}

#[test]
fn strict_config_rejects_unknown_config_fields_for_app_server() -> Result<()> {
    let jarvis_home = TempDir::new()?;
    std::fs::write(
        jarvis_home.path().join("config.toml"),
        r#"
foo = "bar"
"#,
    )?;

    let mut cmd = jarvis_command(jarvis_home.path())?;
    cmd.args(["app-server", "--strict-config", "--listen", "off"])
        .assert()
        .failure()
        .stderr(contains("unknown configuration field"));

    Ok(())
}

#[test]
fn app_server_emits_json_info_events() -> Result<()> {
    let jarvis_home = TempDir::new()?;
    let event = app_server_json_shutdown_event("jarvis", &["app-server"], jarvis_home.path())?;

    assert_eq!(
        event,
        json!({
            "level": "INFO",
            "fields": {
                "message": "processor task exited",
                "exit_reason": "stdio_connection_closed",
                "remaining_connection_count": 0,
                "shutdown_forced": false,
            },
            "target": "jarvis_app_server",
        })
    );

    Ok(())
}
