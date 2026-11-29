# Known gaps

Places where these docs, or the code behind them, do not match the project's rules or were not checked. Nothing here is hidden to make the pages look cleaner.

## Code that conflicts with the project invariants

The rules say there is no telemetry, cloud, subscription, discovery or update request, no self-replacement of binaries, and no reading of other agents' directories. Issue #7 is the plan for removing what is not needed. These items are still present:

| Item | Where | State |
|---|---|---|
| `shuriken update`, `--auto-update`, `/update`, `[features] check_updates`, `update_channel` | CLI, config, `shuriken-update-core` | Present. `shuriken update --help` still says it updates to the latest version. Whether it makes a network request was not tested |
| `shuriken telemetry`, `/telemetry`, `/feedback`, `maintainer_feedback` | CLI, TUI, tool | `shuriken telemetry status` printed `Usage telemetry: disabled` and `Content sharing: disabled`. `TELEMETRY.md` says the paths are disabled at the source. No network capture was done |
| `/cloud`, `/local`, `/mobile`, `[safety] jade_relay_*`, `/subscription`, `/subscribe`, `shuriken pair`, `[gateway]` | TUI, config | Inherited from a hosted service this project does not have. Not removed |
| `[companion] browser_updates` | config | The comment says hourly browser bridge auto-update. Not checked |
| `integration_tools` | tool | A directory of third-party tools. Off by default |
| Network and port defaults | `[gateway]` | Off by default, but `bind_addr` defaults to `0.0.0.0` once enabled |

## Reading other tools' data

Claude Code data is no longer read. Data of other tools still is: sessions of Codex, Pi, Cursor and OpenCode in the resume picker, a one-time import of Codex CLI's MCP config, a Codex hook, and OpenCode credentials. A separate issue was offered and has not been decided.

## Not verified

- The invariant "no telemetry, update or cloud request" was never checked with a network capture.
- About 27 `--lib` tests were already failing before the separation work, and some are flaky in parallel. The `tests/` integration suites were never run. CI runs formatting and clippy, not tests.
- `/sync-memory` was written but not exercised.
- The TypeScript SDK, `packaging/` and benchmark folders are present and their CI was removed. Whether they still build was not checked.
- Voice, ambient mode, gateway, notification channels, the browser bridge, Gmail, Calendar and computer use were not run for these docs.
- Features in these pages were described from source, config comments and `--help`. The slash command and tool lists were extracted from the code by script. The prose around them was written by hand and can drift.
