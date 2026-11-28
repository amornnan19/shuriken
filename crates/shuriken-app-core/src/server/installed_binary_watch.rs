//! Restart the daemon onto a freshly installed binary.
//!
//! `cargo install` and launcher repoints put a *new* file at the path the daemon
//! was started from, but the running process keeps executing the old image, so
//! every client talks to stale code until someone restarts it by hand. This
//! watches the launch path and, once a different, settled binary is there and the
//! server is idle, hands off to the existing graceful reload (sessions are
//! persisted and recovered exactly as for a self-dev reload).
//!
//! The process never writes or replaces any binary: it only notices that another
//! tool did and re-executes into it.

use super::*;
use std::sync::Mutex as StdMutex;
use std::time::SystemTime;

/// How often the launch path is checked.
const CHECK_EVERY: Duration = Duration::from_secs(5);

/// A replacement must be untouched this long before it is started, so a
/// half-finished install is never executed.
const SETTLE: Duration = Duration::from_secs(3);

/// On-disk identity of an executable: `(device, inode, modified)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ExeIdentity {
    dev: u64,
    ino: u64,
    modified: SystemTime,
}

#[cfg(unix)]
pub(super) fn exe_identity(path: &std::path::Path) -> Option<ExeIdentity> {
    use std::os::unix::fs::MetadataExt;

    // `metadata` follows symlinks, so a repointed launcher symlink also counts.
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.mode() & 0o111 == 0 {
        return None;
    }
    Some(ExeIdentity {
        dev: meta.dev(),
        ino: meta.ino(),
        modified: meta.modified().ok()?,
    })
}

#[cfg(not(unix))]
pub(super) fn exe_identity(_path: &std::path::Path) -> Option<ExeIdentity> {
    None
}

/// True when the launch path now holds a different, settled file.
pub(super) fn installed_binary_changed(
    started: ExeIdentity,
    current: Option<ExeIdentity>,
    now: SystemTime,
) -> bool {
    let Some(current) = current else {
        // Missing or not executable (uninstall, mid-install): keep running.
        return false;
    };
    if (current.dev, current.ino) == (started.dev, started.ino) {
        return false;
    }
    now.duration_since(current.modified)
        .is_ok_and(|age| age >= SETTLE)
}

static INSTALLED_BINARY: StdMutex<Option<PathBuf>> = StdMutex::new(None);

/// The freshly installed binary the next reload must exec into, if the watcher
/// asked for one. Takes priority over the channel candidates, which can still
/// point at an older build than the one just installed.
pub(super) fn installed_binary_override() -> Option<PathBuf> {
    INSTALLED_BINARY
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
        .filter(|path| path.exists())
}

fn set_installed_binary_override(path: PathBuf) {
    if let Ok(mut slot) = INSTALLED_BINARY.lock() {
        *slot = Some(path);
    }
}

fn session_status_is_busy(status: &str) -> bool {
    status == "running"
}

pub(super) async fn watch_installed_binary(members: Arc<RwLock<HashMap<String, SwarmMember>>>) {
    // Tests and isolated runs start servers from throwaway binaries.
    if std::env::var("SHURIKEN_TEST_SESSION")
        .map(|value| {
            let trimmed = value.trim();
            !trimmed.is_empty() && trimmed != "0" && !trimmed.eq_ignore_ascii_case("false")
        })
        .unwrap_or(false)
    {
        return;
    }
    let Some(launch_exe) = super::util::running_server_binary() else {
        return;
    };
    let Some(started) = exe_identity(&launch_exe) else {
        return;
    };

    loop {
        tokio::time::sleep(CHECK_EVERY).await;
        if !installed_binary_changed(started, exe_identity(&launch_exe), SystemTime::now()) {
            continue;
        }
        // Never cut a running turn short for an install: wait for idle.
        let busy = members
            .read()
            .await
            .values()
            .any(|member| session_status_is_busy(&member.status));
        if busy {
            continue;
        }
        crate::logging::info(&format!(
            "Server: newer binary installed at {}, reloading onto it",
            launch_exe.display()
        ));
        set_installed_binary_override(launch_exe.clone());
        let hash = "installed".to_string();
        let _ = super::send_reload_signal(hash, None, false);
        return;
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn identity(ino: u64, modified: SystemTime) -> ExeIdentity {
        ExeIdentity {
            dev: 1,
            ino,
            modified,
        }
    }

    #[test]
    fn same_file_is_never_a_change() {
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let now = t + Duration::from_secs(60);
        assert!(!installed_binary_changed(
            identity(1, t),
            Some(identity(1, t)),
            now
        ));
    }

    #[test]
    fn new_file_counts_only_once_it_has_settled() {
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let fresh = identity(2, t);
        assert!(!installed_binary_changed(
            identity(1, t),
            Some(fresh),
            t + Duration::from_secs(1)
        ));
        assert!(installed_binary_changed(
            identity(1, t),
            Some(fresh),
            t + SETTLE + Duration::from_secs(1)
        ));
    }

    #[test]
    fn missing_binary_keeps_the_server_running() {
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        assert!(!installed_binary_changed(
            identity(1, t),
            None,
            t + Duration::from_secs(60)
        ));
    }

    #[test]
    fn only_running_sessions_block_the_restart() {
        assert!(session_status_is_busy("running"));
        assert!(!session_status_is_busy("ready"));
        assert!(!session_status_is_busy("completed"));
    }
}
