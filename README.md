# Shuriken

Shuriken is a multi-agent coding harness with a terminal UI, released under the
MIT license (see `LICENSE`).

## Principles

- **No telemetry.** Nothing is sent to any analytics or tracking service.
- **No subscription OAuth for Claude.** Claude is available through an Anthropic
  API key only.
- **No self-update.** Shuriken never downloads releases and never replaces its
  own binaries. You update it by rebuilding.
- **No cloud service.** Account, subscription and discovery backends are
  disabled and fail fast with a clear message.

ChatGPT/Codex OAuth and all other providers keep working.

## Build

```bash
cargo install --path . --locked --bin shuriken
```

This installs the `shuriken` binary. State lives in `~/.shuriken` (override with
`SHURIKEN_HOME`). Config lives in `~/.config/shuriken`. Make sure `~/.local/bin`
comes before `~/.cargo/bin` in `PATH`.

## Use Claude

```bash
shuriken login --provider anthropic-api
```

`--provider claude` and `--provider anthropic` resolve to the same API-key flow.
You can also export `ANTHROPIC_API_KEY`.

## Updating

Shuriken never updates itself: rebuild and reinstall from source. Long-lived
helpers (the daemon, `shuriken companion` and `shuriken menubar`) restart themselves onto a
newly installed binary.
