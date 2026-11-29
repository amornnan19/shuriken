# Command line

Usage: `shuriken [OPTIONS] [COMMAND]`. With no command it opens the TUI. The list below is the help text of the installed binary (`shuriken --help` and `shuriken <command> --help`).

## Commands

| Command | Purpose |
|---|---|
| *(none)* | Open the TUI and start or attach to the server |
| `run <MESSAGE>` | Send one message, print the result, exit |
| `repl` | Simple line-based REPL, no TUI |
| `connect` | Connect to a running server |
| `serve` | Start the agent server (background daemon) |
| `server start \| promote \| reload \| stop` | Manage the daemon: start it, pin the shared channel to an installed version, reload onto the newest binary gracefully, stop it and clear the socket |
| `login [PROVIDER]` | Log in to a provider (OAuth, API key or local credentials) |
| `auth status \| doctor \| import` | Show auth state, diagnose auth problems, import one selected OAuth login from a trusted client (never overwrites a store) |
| `auth-test` | End to end auth test: login (optional), credential probe, refresh, provider smoke |
| `provider list \| current \| add` | List provider ids, show the requested and resolved provider, add a named OpenAI-compatible profile |
| `provider-doctor <PROVIDER>` | Walk the checkpoints for an OpenAI-compatible provider: catalog, picker, model switch, chat, streaming, tools |
| `provider-test-coverage [PROVIDER] [MODEL]` | Show which providers and models have live verification |
| `model list` | List model names you can pass to `-m` |
| `usage [--json]` | Usage limits for connected providers |
| `memory list \| search \| export \| import \| stats \| clear-test` | Manage stored memories |
| `session rename` | Rename a saved session |
| `replay <SESSION>` | Replay a saved session in the TUI |
| `mcp test \| list \| login \| logout` | Inspect MCP servers, test one, manage remote-server OAuth |
| `ambient status \| log \| trigger \| stop` | Control ambient mode |
| `permissions` | Review pending ambient permission requests |
| `pair` | Generate a pairing code for an iOS or web client |
| `transcript [TEXT]` | Inject externally transcribed text into the active TUI (reads stdin if omitted) |
| `dictate` | Run configured dictation |
| `companion` | Desktop helper for the shared server |
| `menubar` | macOS menu bar indicator |
| `setup-hotkey` | Install the global launch hotkey |
| `setup-launcher` | Install platform launcher integration |
| `browser [setup \| status \| detect] [BROWSER]` | Browser automation setup (firefox, chrome, chromium, edge, brave, safari, or auto) |
| `restart save \| restore \| status \| clear` | Save and restore the set of open windows across a reboot |
| `acp` | Run as an Agent Client Protocol adapter backed by the daemon |
| `api-bridge` | Serve the stable harness API on a Unix socket for SDK clients |
| `self-dev` | Self-development mode (canary session on the shared server) |
| `debug [COMMAND] [ARG]` | Debug socket CLI for a running server |
| `update` | Update command (see [Known gaps](99-known-gaps.md)) |
| `telemetry status \| enable \| disable` | Telemetry command (see [Known gaps](99-known-gaps.md)) |
| `version [--json]` | Build and version information |

## Global options

| Option | Meaning |
|---|---|
| `-p, --provider <PROVIDER>` | Initial provider (see [Providers](04-providers-models.md)); `auto` picks the best configured one |
| `-m, --model <MODEL>` | Model to use |
| `--provider-profile <NAME>` | Use a named provider profile |
| `-C, --cwd <CWD>` | Working directory |
| `--resume [<ID>]` | Resume a session by id, or list sessions when no id is given |
| `--socket <PATH>` | Custom socket for server and client |
| `--debug-socket` | Enable the debug socket |
| `--ssh <HOST>`, `--ssh-binary`, `--ssh-server-socket`, `--remote-working-dir` | Run against a server on another machine ([Remote](15-remote-cloud.md)) |
| `--tools <LIST>`, `--disabled-tools <LIST>`, `--disable-base-tools`, `--tool-profile <PROFILE>` | Choose which built-in tools the model sees ([Tools](03-tools.md)) |
| `--mcp-tools <MODE>`, `--mcp-tools-token-threshold <N>` | How MCP tools are exposed ([MCP](09-mcp.md)) |
| `--jarvis`, `--jarvis-always-on`, `--jarvis-screen` | Experimental voice conversation modes ([Voice](14-voice.md)) |
| `--trace` | Log tool inputs, outputs and token usage to stderr |
| `--quiet` | Suppress non-error output for scripts |
| `--no-selfdev` | Do not auto-detect the Shuriken repository and enter self-dev mode |
| `--no-update`, `--auto-update` | Update-check flags (see [Known gaps](99-known-gaps.md)) |
| `--onboarding-sim`, `--update-sim` | Rehearse the first-run or update UI |
| `-h, --help`, `-V, --version` | Help and version |

## Examples

```bash
shuriken                         # open the TUI
shuriken run "explain this repo" # one shot
shuriken --resume                # list sessions
shuriken --resume <id>           # resume one
shuriken -p claude -m <model>    # pick provider and model
shuriken usage --json            # usage limits as JSON
shuriken mcp list                # configured MCP servers
shuriken server reload           # move the daemon onto the newest binary
```

Running `server reload`, `server stop` or `serve` affects every attached session, because they share one daemon.
