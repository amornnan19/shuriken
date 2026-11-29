# Configuration

The file is `~/.shuriken/config.toml`. The complete template, with every key and its comment, is `crates/shuriken-base/src/config/default_file.rs`. Most keys also have an environment override, named in the comment next to the key.

## Sections

| Section | What it controls | Page |
|---|---|---|
| `[provider]` | Default provider and model, effort, failover, retries, timeouts, compression | [Providers](04-providers-models.md) |
| `[tools]` | Tool profile, allow and deny lists, MCP exposure, codemode, auto-background timeout | [Tools](03-tools.md) |
| `[agents]` | Swarm defaults: worker model, effort, spawn mode, caps, stall watchdog | [Swarm](06-swarm-agents.md) |
| `[compaction]`, `[session]` | Context compaction, idle hibernation | [Sessions](05-sessions.md) |
| `[display]` | Diff mode, centering, thinking display, animations, resume picker, notifications in the transcript | [TUI](11-tui.md) |
| `[keybindings]` | Every rebindable key | [TUI](11-tui.md) |
| `[features]` | Switches for memory, swarm, mermaid, auto-poke, message timestamps, update checks | below |
| `[websearch]` | Search engine, fallbacks, native search limits, custom endpoint | [Integrations](16-integrations.md) |
| `[hooks]` | Programs run at turn, session and tool events | [Tools](03-tools.md) |
| `[terminal]` | Where headed sessions open (`spawn_hook`, `focus_hook`, `preferred`) | [Swarm](06-swarm-agents.md) |
| `[notifications]` | Desktop notification when a long turn ends | [Ambient](13-ambient-notifications.md) |
| `[ambient]`, `[safety]`, `[gateway]` | Background agent, remote notification channels, gateway | [Ambient](13-ambient-notifications.md) |
| `[dictation]`, `[jarvis.speech]` | Speech input and output | [Voice](14-voice.md) |
| `[cloud]` | Cloud session access window | [Remote and cloud](15-remote-cloud.md) |
| `[acp]` | Agent Client Protocol adapter | [API](17-api-sdk-acp.md) |
| `[server]` | `wake_mode`: who executes autonomous wake requests (`internal` or `external`) | [Swarm](06-swarm-agents.md) |
| `[power]`, `[companion]`, `[menubar]` | Sleep prevention, desktop helper, menu bar | [Desktop helpers](18-desktop-helpers.md) |

## `[features]`

| Key | Default | Meaning |
|---|---|---|
| `memory` | true | Memory feature |
| `swarm` | true | Swarm feature |
| `mermaid` | true | Render Mermaid diagrams |
| `auto_poke` | true | Nudge the model when todos are incomplete (`Ctrl+P` toggles) |
| `message_timestamps` | true | Timestamps on messages |
| `kv_cache_miss_notices` | true | Tell you when the prompt cache missed |
| `check_updates`, `update_channel` | true, `stable` | Inherited keys (see [Known gaps](99-known-gaps.md)) |

## Instruction files

Instructions are added to the system prompt from, in order: `~/.shuriken/AGENTS.md` (global), then the `AGENTS.md` of the project.

## Editing tips

- `/config` shows the effective configuration.
- Commented lines in the template show the default or an example. Uncomment and change one to set it.
- An invalid value in a safety-relevant setting fails closed where the comment says so.
