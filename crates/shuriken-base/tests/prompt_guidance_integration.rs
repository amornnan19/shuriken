//! Exercise the public prompt builders with real cwd/HOME resolution, without
//! changing the parent test process's environment or using provider mocks.
#![cfg(unix)]

use shuriken_base::prompt::{build_system_prompt_full, build_system_prompt_split};
use std::path::Path;
use std::process::Command;

const AGENTS: &str = "PROMPT_ACCEPTANCE_AGENTS_MARKER\n";
const OVERLAY: &str = "PROMPT_ACCEPTANCE_OVERLAY_MARKER\n";
const TOOLS: &str = "PROMPT_ACCEPTANCE_TOOLS_MARKER\n";
const UPSTREAM: &str = "PROMPT_ACCEPTANCE_UPSTREAM_SHURIKEN_MARKER\n";

/// `config_dir` is `.shuriken` for the global home and `.shuriken` for a project.
fn write_guidance(dir: &Path, config_dir: &str) {
    let config = dir.join(config_dir);
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(dir.join("AGENTS.md"), AGENTS).unwrap();
    std::fs::write(config.join("prompt-overlay.md"), OVERLAY).unwrap();
    std::fs::write(config.join("preferred-tools.md"), TOOLS).unwrap();
}

#[test]
fn public_prompt_builders_deduplicate_home_and_aliases_but_preserve_distinct_files() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("home");
    let alias = temp.path().join("alias");
    let distinct = temp.path().join("distinct");
    // Global guidance lives in `~/.shuriken`. With cwd = home there is no project
    // `.shuriken`, so the files load once as global. An alias project `.shuriken`
    // that resolves to the same files must be deduplicated.
    write_guidance(&home, ".shuriken");
    write_guidance(&distinct, ".shuriken");
    std::fs::create_dir(&alias).unwrap();
    std::os::unix::fs::symlink(home.join(".shuriken"), alias.join(".shuriken")).unwrap();
    std::os::unix::fs::symlink(home.join("AGENTS.md"), alias.join("AGENTS.md")).unwrap();

    for (case, cwd) in [("home", &home), ("alias", &alias), ("distinct", &distinct)] {
        run_child(case, cwd, &home);
    }
}

#[test]
fn upstream_home_shuriken_is_not_loaded_as_project_guidance() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("home");
    write_guidance(&home, ".shuriken");
    // An upstream shuriken install's data directory with guidance-shaped files.
    let upstream = home.join(".shuriken");
    std::fs::create_dir_all(&upstream).unwrap();
    for name in ["prompt-overlay.md", "preferred-tools.md", "system-prompt.md"] {
        std::fs::write(upstream.join(name), UPSTREAM).unwrap();
    }
    run_child("upstream_home", &home, &home);
}

fn run_child(case: &str, cwd: &Path, home: &Path) {
    // Fresh processes also exercise working_dir=None and avoid races with
    // other tests that consult HOME or cache configuration.
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "prompt_guidance_child",
            "--ignored",
            "--nocapture",
        ])
        .current_dir(cwd)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env_remove("SHURIKEN_HOME")
        .env("SHURIKEN_PROMPT_ACCEPTANCE_CASE", case)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{case}: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{case}: full/split prompt contents, headings, and counts passed");
}

#[test]
#[ignore = "invoked in an isolated HOME/cwd by the parent acceptance test"]
fn prompt_guidance_child() {
    let case = std::env::var("SHURIKEN_PROMPT_ACCEPTANCE_CASE").unwrap();
    let copies = if case == "distinct" { 2 } else { 1 };
    let (full, full_info) = build_system_prompt_full(None, &[], false, None, None);
    let (split, split_info) = build_system_prompt_split(None, &[], false, None, None);

    for prompt in [&full, &split.static_part] {
        for marker in [AGENTS, OVERLAY, TOOLS] {
            assert_eq!(prompt.matches(marker.trim()).count(), copies, "{case}");
        }
        assert!(!prompt.contains(UPSTREAM.trim()), "{case}: upstream ~/.shuriken leaked");
        // With cwd = home there is no project `.shuriken`: the single copy is global.
        let home_case = matches!(case.as_str(), "home" | "upstream_home");
        for heading in ["Prompt Overlay", "Preferred Tools"] {
            assert_eq!(
                prompt.contains(&format!("# Project {heading}")),
                !home_case,
                "{case}: {heading}"
            );
            assert_eq!(
                prompt.contains(&format!("# Global {heading}")),
                copies == 2 || home_case,
                "{case}: {heading}"
            );
        }
        assert!(prompt.contains("# Project Instructions"));
        assert_eq!(prompt.contains("# Global Instructions"), copies == 2);
    }
    for info in [full_info, split_info] {
        assert!(info.has_project_agents_md);
        assert_eq!(info.has_global_agents_md, copies == 2);
        assert_eq!(info.project_agents_md_chars, AGENTS.len());
        assert_eq!(info.global_agents_md_chars, (copies - 1) * AGENTS.len());
        assert_eq!(info.prompt_overlay_chars, copies * OVERLAY.len());
        assert_eq!(info.preferred_tools_chars, copies * TOOLS.len());
    }
}
