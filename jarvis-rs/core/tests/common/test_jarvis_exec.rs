use jarvis_login::JARVIS_API_KEY_ENV_VAR;
use std::path::Path;
use tempfile::TempDir;
use wiremock::MockServer;

pub struct TestJarvisExecBuilder {
    home: TempDir,
    cwd: TempDir,
}

impl TestJarvisExecBuilder {
    pub fn cmd(&self) -> assert_cmd::Command {
        let mut cmd = assert_cmd::Command::new(
            jarvis_utils_cargo_bin::cargo_bin("jarvis-exec")
                .expect("should find binary for jarvis-exec"),
        );
        cmd.current_dir(self.cwd.path())
            .env("JARVIS_HOME", self.home.path())
            .env("JARVIS_SQLITE_HOME", self.home.path())
            .env(JARVIS_API_KEY_ENV_VAR, "dummy");
        cmd
    }
    pub fn cmd_with_server(&self, server: &MockServer) -> assert_cmd::Command {
        let mut cmd = self.cmd();
        let base = format!("{}/v1", server.uri());
        cmd.arg("-c")
            .arg(format!("openai_base_url={}", toml_string_literal(&base)));
        cmd
    }

    pub fn cwd_path(&self) -> &Path {
        self.cwd.path()
    }
    pub fn home_path(&self) -> &Path {
        self.home.path()
    }
}

fn toml_string_literal(value: &str) -> String {
    serde_json::to_string(value).expect("serialize TOML string literal")
}

pub fn test_jarvis_exec() -> TestJarvisExecBuilder {
    TestJarvisExecBuilder {
        home: TempDir::new().expect("create temp home"),
        cwd: TempDir::new().expect("create temp cwd"),
    }
}
