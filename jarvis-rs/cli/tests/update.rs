use anyhow::Result;
use predicates::str::contains;
use std::path::Path;
use tempfile::TempDir;

fn jarvis_command(jarvis_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(jarvis_utils_cargo_bin::cargo_bin("jarvis")?);
    cmd.env("JARVIS_HOME", jarvis_home);
    Ok(cmd)
}

#[cfg(debug_assertions)]
#[tokio::test]
async fn update_does_not_start_interactive_prompt() -> Result<()> {
    let jarvis_home = TempDir::new()?;

    jarvis_command(jarvis_home.path())?
        .arg("update")
        .assert()
        .failure()
        .stderr(contains("`jarvis update` is not available in debug builds"));

    Ok(())
}
