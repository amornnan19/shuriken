# Repository Guidelines

## Repository Scope

- The desktop app is in a separate repository.

## TUI style

- UI chrome must not wrap: startup headers, account rows, status labels, and
  other compact UI rows should fit their available terminal-cell width or
  truncate with an ellipsis. Count Unicode display cells, not characters.
  Preserve one logical row per visual row, including at narrow widths.
  Chat prose and other intentionally multiline content may wrap normally.
- Reuse the info widget's limit-bar renderer for usage indicators instead of
  introducing a different bar glyph, color, or used/remaining convention.

## Development Workflow

- **Commit only when asked** - Make small, scoped commits when the user (or an
  approved plan) authorizes them. Do not push unless the user asks. Preserve
  unrelated changes and never force-push unless the user explicitly authorizes it.
- **Use the user's Git identity** - Create commits with the configured
  `user.name` and `user.email`. Do not override them with `Shuriken`, `Shuriken agent`,
  or a fabricated agent email. Preserve existing contributor attribution when
  integrating work. If no identity is configured, ask rather than inventing one.
- **Welcome pull requests from everyone** - Review contributions on their merits,
  regardless of whether the author is a maintainer, an existing contributor, a
  first-time contributor, or an agent. Good PRs can be merged directly after review
  and validation. Do not require a maintainer-authored rewrite merely because of
  who submitted the change.
- **Prefer master/main** - Work directly on the repository's primary branch
  (`master` or `main`) by default. Do not create a branch or worktree merely to
  start a task. Only do so when the user explicitly requests it or isolation is
  genuinely necessary, and explain the concrete reason first.
- **Keep work scoped** - Preserve unrelated work. If already on a branch with
  ongoing changes, finish and integrate safely rather than switching blindly.
  When the user asks you to review or integrate a PR or branch, you may inspect,
  test, and integrate that contribution regardless of author status. Do not pull
  in unrelated branches or merge a PR without user authorization.

## Provider model discovery

- Model arrays are offline fallbacks, not release allowlists. Providers with a
  catalog must discover new model IDs without a Shuriken release and expose them
  through switching lists and structured model routes.
- Implement both cached prefetch and explicit refresh. Explicit refresh must
  bypass fresh caches. Preserve the last good catalog on network, authentication,
  or malformed-response failures, and scope persistent caches to their endpoint.
- Wire new providers into the shared refresh fanout and model-update publication,
  including long-lived sessions, not only startup or login.
- Regression tests must discover an arbitrary future model absent from all
  fallback arrays, using the provider's actual response schema. Check picker
  routes, forced refresh with a fresh cache, and last-good behavior on failure.
- If a backend has no discovery API, document that limitation instead of
  presenting a hardcoded list or a no-op refresh as live discovery.

## Install Notes
- The binary is `shuriken` (Cargo package `shuriken`, `--bin shuriken`). State lives in `~/.shuriken`.
- `~/.local/bin/shuriken` is the launcher symlink used from `PATH`.
- `~/.shuriken/builds/current/shuriken` is the active local/source-build channel; self-dev builds point the launcher here.
- `~/.shuriken/builds/versions/<version>/shuriken` stores immutable binaries.
- `~/.shuriken/builds/canary/shuriken` still exists for canary/testing flows, but it is not the primary self-dev install path.
- On Windows, the equivalents live under `%LOCALAPPDATA%\\shuriken\\bin\\shuriken.exe` and `%LOCALAPPDATA%\\shuriken\\builds\\...`.
- There is no release installer. Build from source (`cargo install --path . --locked --bin shuriken`).
- Ensure `~/.local/bin` is **before** `~/.cargo/bin` in `PATH`.

## Verifying a change at runtime

### Keep benchmark sessions out of user history

For synthetic prompts and streaming/CPU/power benchmarks, set a dedicated
`SHURIKEN_HOME` and `SHURIKEN_TEST_SESSION=1` for both the server and its clients,
in addition to using a unique `--socket`. A private socket alone isolates the
daemon, not persisted sessions. Never run synthetic benchmark prompts against
the user's normal session storage. On Unix, also give the server and clients the
same private `TMPDIR`: background task status and output use the OS temp
folder (`$TMPDIR/shuriken-bg-tasks`), not `SHURIKEN_HOME`. Without this, an isolated
benchmark and the regular daemon can see each other's background tasks.

`cargo build` alone proves nothing about behavior. `shuriken run` and interactive
sessions are served by the long-lived daemon at
`~/.shuriken/builds/shared-server/shuriken`, which is a symlink into
`~/.shuriken/builds/versions/<version>/`. Until that symlink is repointed and the
daemon restarted (`shuriken self-dev --build`), a freshly built binary is inert and
every runtime check silently measures the old code.

To test a change without disturbing the shared daemon or the caller's session,
run your build against its own socket:

```bash
cargo build --profile selfdev
(
  root=$(mktemp -d) || exit 1
  export SHURIKEN_HOME="$root/home" TMPDIR="$root/tmp" SHURIKEN_TEST_SESSION=1
  mkdir -m 700 "$SHURIKEN_HOME" "$TMPDIR" || exit 1
  printf 'Isolated run directory: %s\n' "$root"
  ./target/selfdev/shuriken run --no-update --socket "$root/server.sock" '<prompt>'
)
```

Remove the printed directory only after the isolated daemon and its background
tasks have stopped and you no longer need their output.

Two things that waste time otherwise:

- `crate::logging::info` writes to a log file, not stderr, so instrumenting a
  code path with it produces no visible output under `--trace`. Use `eprintln!`
  for throwaway diagnostics and delete it before committing.
- Confirm which binary you are actually inspecting. `strings` on
  `builds/shared-server/shuriken` reads a 70-byte symlink, not a program; resolve it
  with `readlink -f` first.

## Shuriken invariants

Every change must keep these true:

- No code path may obtain, refresh, send or carry a Claude OAuth token. Claude
  is used through an Anthropic API key only.
- The program makes no telemetry, cloud, subscription, discovery or update
  request, and downloads no release.
- The program never replaces its own binaries (no self-update, no auto pull and
  rebuild, no bridge auto-update).
- State is `~/.shuriken` and sockets are `shuriken*.sock`. Nothing is read from
  or shared with any other agent harness's directories.

When disabling one of these, disable the **source** function (credential loader,
login/refresh, URL fetch) with an unconditional first-statement bail, then grep
for every other reader of the same credential, URL or path. Disabling one caller
is not enough.
