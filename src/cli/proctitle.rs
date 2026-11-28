//! Mapping from parsed CLI arguments to an initial process title.
//!
//! This logic depends on the clap `Args`/`Command` types defined in `cli`, so
//! it lives in the CLI layer. The low-level title-setting primitives it uses
//! (`compact_process_title`, `session_name`, `set_title`) live in the
//! `process_title` core module.

use crate::cli::args::{AmbientCommand, Args, Command};
use crate::process_title::{compact_process_title, session_name, set_title};

pub(crate) fn initial_title(args: &Args) -> String {
    match &args.command {
        Some(Command::Serve { .. }) => "shu:server".to_string(),
        Some(Command::Acp) => "shuriken acp".to_string(),
        Some(Command::Server { .. }) => "shuriken server".to_string(),
        Some(Command::Connect) => "shu:client".to_string(),
        #[cfg(unix)]
        Some(Command::ApiBridge { .. }) => "shuriken api-bridge".to_string(),
        Some(Command::Run { .. }) => "shuriken run".to_string(),
        Some(Command::Login { .. }) => "shuriken login".to_string(),
        Some(Command::Account { .. }) => "shuriken account".to_string(),
        Some(Command::Mobile { .. }) => "shuriken mobile".to_string(),
        Some(Command::Mcp { .. }) => "shuriken mcp".to_string(),
        Some(Command::Repl) => "shuriken repl".to_string(),
        Some(Command::Update { .. }) => "shuriken update".to_string(),
        Some(Command::Version { .. }) => "shuriken version".to_string(),
        Some(Command::Usage { .. }) => "shuriken usage".to_string(),
        Some(Command::Telemetry(_)) => "shuriken telemetry".to_string(),
        Some(Command::SelfDev { .. }) => "shu:selfdev".to_string(),
        Some(Command::Debug { .. }) => "shuriken debug".to_string(),
        Some(Command::Auth(_)) => "shuriken auth".to_string(),
        Some(Command::Provider(_)) => "shuriken provider".to_string(),
        Some(Command::Memory(_)) => "shuriken memory".to_string(),
        Some(Command::Session(_)) => "shuriken session".to_string(),
        Some(Command::Ambient(subcommand)) => match subcommand {
            AmbientCommand::RunVisible => "shuriken ambient visible".to_string(),
            _ => "shuriken ambient".to_string(),
        },
        Some(Command::Cloud(_)) => "shuriken cloud".to_string(),
        Some(Command::Pair { .. }) => "shuriken pair".to_string(),
        Some(Command::Permissions) => "shuriken permissions".to_string(),
        Some(Command::Transcript { .. }) => "shuriken transcript".to_string(),
        Some(Command::Companion { .. }) => "shuriken companion".to_string(),
        Some(Command::Dictate { .. }) => "shuriken dictate".to_string(),
        Some(Command::SetupHotkey {
            listen_macos_hotkey,
            notify_cli_launch,
            listen_windows_hotkey,
            uninstall,
        }) => {
            if *listen_macos_hotkey || *listen_windows_hotkey {
                "shuriken hotkey listener".to_string()
            } else if notify_cli_launch.is_some() {
                "shuriken shortcut reminder".to_string()
            } else if *uninstall {
                "shuriken hotkey uninstall".to_string()
            } else {
                "shuriken hotkey setup".to_string()
            }
        }
        Some(Command::Browser { .. }) => "shuriken browser".to_string(),
        Some(Command::Replay { .. }) => "shuriken replay".to_string(),
        Some(Command::Model(_)) => "shuriken model".to_string(),
        Some(Command::ProviderTestCoverage { .. }) => "shuriken provider-test-coverage".to_string(),
        Some(Command::ProviderDoctor { .. }) => "shuriken provider-doctor".to_string(),
        Some(Command::AuthTest { .. }) => "shuriken auth-test".to_string(),
        Some(Command::Restart { .. }) => "shuriken restart".to_string(),
        Some(Command::Menubar { .. }) => "shuriken menubar".to_string(),
        Some(Command::SetupLauncher) => "shuriken setup-launcher".to_string(),
        None => {
            if let Some(resume) = args.resume.as_deref().filter(|resume| !resume.is_empty()) {
                let prefix = if crate::cli::selfdev::client_selfdev_requested() {
                    "shu:d:"
                } else {
                    "shu:c:"
                };
                compact_process_title(prefix, Some(&session_name(resume)))
            } else if crate::cli::selfdev::client_selfdev_requested() {
                "shu:selfdev".to_string()
            } else {
                "shu:client".to_string()
            }
        }
    }
}

pub(crate) fn set_initial_title(args: &Args) {
    set_title(initial_title(args));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::lock_test_env;
    use clap::Parser;

    const SELFDEV_ENV: &str = shuriken_selfdev_types::CLIENT_SELFDEV_ENV;

    fn with_selfdev_env_removed<T>(f: impl FnOnce() -> T) -> T {
        let _guard = lock_test_env();
        let previous = std::env::var_os(SELFDEV_ENV);
        crate::env::remove_var(SELFDEV_ENV);
        let result = f();
        if let Some(value) = previous {
            crate::env::set_var(SELFDEV_ENV, value);
        }
        result
    }

    #[test]
    fn initial_title_labels_server() {
        with_selfdev_env_removed(|| {
            let args = Args::parse_from(["shuriken", "serve"]);
            assert_eq!(initial_title(&args), "shu:server");
        });
    }

    #[test]
    fn initial_title_labels_resume_client_with_short_name() {
        with_selfdev_env_removed(|| {
            let args = Args::parse_from(["shuriken", "--resume", "session_fox_123"]);
            assert_eq!(initial_title(&args), "shu:c:fox");
        });
    }

    #[test]
    fn initial_title_labels_selfdev_command() {
        with_selfdev_env_removed(|| {
            let args = Args::parse_from(["shuriken", "self-dev"]);
            assert_eq!(initial_title(&args), "shu:selfdev");
        });
    }

    #[test]
    fn initial_title_labels_windows_hotkey_listener() {
        let args = Args::parse_from(["shuriken", "setup-hotkey", "--listen-windows-hotkey"]);
        assert_eq!(initial_title(&args), "shuriken hotkey listener");
    }

    #[test]
    fn initial_title_labels_hotkey_uninstall() {
        let args = Args::parse_from(["shuriken", "setup-hotkey", "--uninstall"]);
        assert_eq!(initial_title(&args), "shuriken hotkey uninstall");
    }
}
