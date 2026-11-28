#![cfg_attr(test, allow(clippy::items_after_test_module))]

pub use shuriken_storage::*;

use anyhow::Result;
use serde::de::DeserializeOwned;
use std::path::Path;

/// Project-local `.shuriken/` files (prompt overlays, skills, MCP config) are
/// ignored when the project directory is the user's home: there `~/.shuriken` is an
/// upstream shuriken install's data directory, not Shuriken project configuration.
/// Shuriken's own global directory is `~/.shuriken`.
pub fn project_shuriken_dir_allowed(project_dir: &Path) -> bool {
    let Some(home) = dirs::home_dir() else {
        return true;
    };
    match (
        std::fs::canonicalize(project_dir),
        std::fs::canonicalize(home),
    ) {
        (Ok(project), Ok(home)) => project != home,
        _ => true,
    }
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    shuriken_storage::read_json_with_recovery_handler(path, |event| match event {
        shuriken_storage::StorageRecoveryEvent::CorruptPrimary { path, error } => {
            crate::logging::warn(&format!(
                "Corrupt JSON at {}, trying backup: {}",
                path.display(),
                error
            ));
        }
        shuriken_storage::StorageRecoveryEvent::RecoveredFromBackup { backup_path } => {
            crate::logging::info(&format!("Recovered from backup: {}", backup_path.display()));
        }
    })
}

#[cfg(any(test, feature = "test-support"))]
use std::sync::{Mutex, MutexGuard, OnceLock};

#[cfg(any(test, feature = "test-support"))]
pub fn test_env_lock() -> &'static Mutex<()> {
    static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    ENV_LOCK.get_or_init(|| Mutex::new(()))
}

#[cfg(any(test, feature = "test-support"))]
pub fn lock_test_env() -> MutexGuard<'static, ()> {
    test_env_lock()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests;
