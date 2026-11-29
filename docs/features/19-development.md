# Development

## Build and install

```bash
cargo build --profile selfdev -p shuriken --bin shuriken     # development build
cargo install --path . --locked --force --bin shuriken       # install
```

The binary is `shuriken`, the Cargo package is `shuriken`, and state is `~/.shuriken`. There is no release installer. `~/.local/bin/shuriken` is the launcher symlink. It must come before `~/.cargo/bin` in `PATH`.

## Self-dev mode

When you start Shuriken inside its own repository it enters self-dev mode (`--no-selfdev` turns that off). The `selfdev` tool builds, tests, reloads and takes TUI screenshots. A build is inert until the shared daemon is repointed and restarted.

To test a change without touching the shared daemon, run the build on its own socket with a private `SHURIKEN_HOME`, `TMPDIR` and `SHURIKEN_TEST_SESSION=1`. `AGENTS.md` has the exact recipe. Never run benchmark prompts against your normal session storage.

## Tests

```bash
unset SHURIKEN_TEST_SESSION; TMPDIR=$(mktemp -d) RUST_MIN_STACK=67108864 \
  cargo test -p <crate> --lib -- <filter>
```

About 27 library tests were already failing before the separation work, and some fail in parallel but pass alone. The integration suites under `tests/` have not been run. CI does not run tests.

## CI

One `Check` job on pushes to non-main branches: repository rules, dependency boundaries, `cargo fmt --check`, `cargo clippy` (warnings allowed, errors fail). About 4.5 minutes.

## Repository rules

- `main` takes changes only through pull requests (a ruleset, with no bypass).
- Issue titles are `#N subject`, with a Bug, Feature or Task type. The `open-issue` skill does this.
- Commits follow Conventional Commits. Use the configured git identity and add no `Co-Authored-By` line.
- Provider model arrays are offline fallbacks only. A provider with a catalog must discover new model ids without a release.

## Crates

The workspace has about 90 crates. The main ones:

| Crate | Role |
|---|---|
| `shuriken` (root `src/`) | The binary and CLI |
| `shuriken-tui` and `shuriken-tui-*` | The terminal UI |
| `shuriken-app-core` | Server, tools, sessions |
| `shuriken-base` | Config, auth, storage, MCP |
| `shuriken-provider-*` | Model providers |
| `shuriken-protocol`, `shuriken-harness-api` | Wire formats |
| `shuriken-command-risk` | Destructive command assessment |
| `shuriken-codemode` | JavaScript sandbox |
| `shuriken-companion` | Desktop helper |
| `shuriken-docs-data` | Embeds `README.md` and `docs/*.md` |
