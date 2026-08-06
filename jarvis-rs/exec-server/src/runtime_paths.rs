use std::path::PathBuf;

use jarvis_utils_absolute_path::AbsolutePathBuf;

/// Runtime paths needed by exec-server child processes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecServerRuntimePaths {
    /// Stable path to the Jarvis executable used to launch hidden helper modes.
    pub jarvis_self_exe: AbsolutePathBuf,
    /// Path to the Linux sandbox helper alias used when the platform sandbox
    /// needs to re-enter Jarvis by argv0.
    pub jarvis_linux_sandbox_exe: Option<AbsolutePathBuf>,
}

impl ExecServerRuntimePaths {
    pub fn from_optional_paths(
        jarvis_self_exe: Option<PathBuf>,
        jarvis_linux_sandbox_exe: Option<PathBuf>,
    ) -> std::io::Result<Self> {
        let jarvis_self_exe = jarvis_self_exe.ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Jarvis executable path is not configured",
            )
        })?;
        Self::new(jarvis_self_exe, jarvis_linux_sandbox_exe)
    }

    pub fn new(
        jarvis_self_exe: PathBuf,
        jarvis_linux_sandbox_exe: Option<PathBuf>,
    ) -> std::io::Result<Self> {
        Ok(Self {
            jarvis_self_exe: absolute_path(jarvis_self_exe)?,
            jarvis_linux_sandbox_exe: jarvis_linux_sandbox_exe.map(absolute_path).transpose()?,
        })
    }
}

fn absolute_path(path: PathBuf) -> std::io::Result<AbsolutePathBuf> {
    AbsolutePathBuf::from_absolute_path(path.as_path())
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidInput, err))
}
