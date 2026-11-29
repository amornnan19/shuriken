#!/usr/bin/env python3
"""Fail when non-test Rust code reaches into Claude Code's files.

Shuriken must not read, write or stop anything that belongs to Claude Code.
Moving data between the tools is an explicit sync run by the user. This check
looks for the path literals Claude Code uses (`.claude`, `.claude.json`) in
non-test sources. Prose mentions of model names such as `anthropic.claude-...`
do not match because the literal must start with a dot after a quote or slash.
"""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PATTERN = re.compile(r'''["'/`]\.claude(\.json)?\b''')
# Safety rule that protects the directory from edits by the agent, not a read.
ALLOW = {
    "crates/shuriken-command-risk/src/paths.rs",
    # Worker prompt that tells swarm agents where to append problems. The user
    # keeps that log in the project, so the path is text, not a read.
    "crates/shuriken-app-core/src/server/swarm_todo_link.rs",
}


def is_test(path: str) -> bool:
    return (
        "/tests/" in path
        or path.startswith("tests/")
        or path.endswith("_tests.rs")
        or "/tests.rs" in path
    )


def main() -> int:
    files = subprocess.run(
        ["git", "ls-files", "*.rs"], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout.split()
    bad = []
    for rel in files:
        if is_test(rel) or rel in ALLOW or not (ROOT / rel).exists():
            continue
        for number, line in enumerate((ROOT / rel).read_text(errors="replace").splitlines(), 1):
            if line.strip() == "#[cfg(test)]" or line.startswith("mod tests {"):
                break  # inline test modules sit at the end of the file
            stripped = line.lstrip()
            if stripped.startswith("//"):
                continue
            if PATTERN.search(line):
                bad.append(f"{rel}:{number}: {stripped[:110]}")
    if bad:
        print("Claude Code paths found in non-test code:")
        print("\n".join(bad))
        return 1
    print("ok: no Claude Code paths in non-test code")
    return 0


if __name__ == "__main__":
    sys.exit(main())
