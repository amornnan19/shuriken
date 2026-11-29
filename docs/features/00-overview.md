# Overview

Shuriken is a terminal coding agent. You talk to a model in a full-screen TUI, and the model reads, searches, edits and runs commands in your project through a set of built-in tools. The help banner of the binary describes it as a coding agent for Claude (API key) and ChatGPT Pro, and it can also talk to many other providers (see [Providers and models](04-providers-models.md)).

How these pages were made: they were written from the source tree, the config template and the help text of the installed binary. Behaviour that was not run is not claimed. Anything that looks inconsistent with how Shuriken is meant to work is collected in [Known gaps](99-known-gaps.md).

## The pieces

```text
  you ── TUI client ──┐
  you ── TUI client ──┼── Unix socket ── server (daemon) ── provider APIs
  SDK / ACP client ───┘                       │
                                              ├── tools (bash, read, edit, ...)
                                              ├── sessions, memory, skills
                                              └── swarm of helper agents
  companion  ── desktop effects (open URL, new terminal, lid override)
  menubar    ── session counter in the macOS menu bar
```

- **Server (daemon).** `shuriken serve` runs a long-lived process. Every session, tool call and swarm agent lives in it. Clients attach over a local socket.
- **TUI client.** Plain `shuriken` starts (or attaches to) the server and shows a session. Closing a client does not stop the session.
- **Companion.** `shuriken companion` runs in your login session and does the things a daemon should not: open URLs, open terminal windows, keep the machine awake, push-to-talk.
- **Menu bar.** `shuriken menubar` shows running and streaming session counts on macOS.
- **Protocols.** Clients speak newline-delimited JSON. The internal protocol is `shuriken-protocol`. A smaller, versioned public one is `shuriken-harness-api`, served by `shuriken api-bridge`. See [API, SDK and ACP](17-api-sdk-acp.md).

## Where things live

| Path | Contents |
|---|---|
| `~/.shuriken/config.toml` | Configuration ([Configuration](10-config.md)) |
| `~/.shuriken/AGENTS.md` | Your global instructions, added to every session |
| `<project>/AGENTS.md` | Project instructions |
| `~/.shuriken/skills/<name>/SKILL.md` | Global skills ([Skills](08-skills.md)) |
| `<project>/.shuriken/skills/` | Project skills |
| `~/.shuriken/mcp.json`, `<project>/.shuriken/mcp.json` | MCP servers ([MCP](09-mcp.md)) |
| `~/.shuriken/sessions/` | Saved sessions |
| `~/.shuriken/memory/` | Memory store ([Memory](07-memory.md)) |
| `~/.shuriken/logs/` | Logs, rotated automatically |
| `$TMPDIR/shuriken.sock` | Server socket (`shuriken*.sock`) |

Shuriken keeps all state under `~/.shuriken`. It does not read the directories of other coding agents on its own. Moving data from Claude Code is an explicit step you run (see [Skills](08-skills.md) and [Memory](07-memory.md)).

## What it can do, at a glance

| Area | Page |
|---|---|
| Command line | [CLI](01-cli.md) |
| In-session commands | [Slash commands](02-slash-commands.md) |
| What the model can do | [Tools](03-tools.md) |
| Which models | [Providers and models](04-providers-models.md) |
| Saving, resuming, forking | [Sessions](05-sessions.md) |
| Many agents at once | [Swarm and agents](06-swarm-agents.md) |
| Remembering across sessions | [Memory](07-memory.md) |
| Reusable instructions | [Skills](08-skills.md) |
| External tools | [MCP](09-mcp.md) |
| Settings | [Configuration](10-config.md) |
| Screen, keys, widgets | [TUI](11-tui.md) |
| Protection against bad commands | [Safety](12-safety.md) |
| Background agent, notifications | [Ambient mode](13-ambient-notifications.md) |
| Speaking to it | [Voice](14-voice.md) |
| Other machines | [Remote and cloud](15-remote-cloud.md) |
| Browser, mail, search, scripting | [Integrations](16-integrations.md) |
| Building on top of it | [API, SDK and ACP](17-api-sdk-acp.md) |
| Helpers on your desktop | [Companion, menu bar, power](18-desktop-helpers.md) |
| Working on Shuriken itself | [Development](19-development.md) |

## Rules the project holds itself to

These are written in the repository's `AGENTS.md` and checked where possible:

- No code path obtains, refreshes, sends or carries a Claude OAuth token. Claude is used with an Anthropic API key.
- The program makes no telemetry, cloud, subscription, discovery or update request, and downloads no release.
- The program never replaces its own binaries.
- State is `~/.shuriken` and sockets are `shuriken*.sock`.
- Nothing in the core reads `~/.claude`. CI runs `scripts/check_no_claude_paths.py` to enforce that.

Several features listed in the pages below were inherited and still mention services that no longer exist for this project. They are flagged in [Known gaps](99-known-gaps.md) rather than hidden.
