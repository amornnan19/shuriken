# Sessions

A session is one conversation with its tools, todo list, working directory and model. Sessions live in the server, so closing a client does not end one, and you can attach again later.

## Starting and resuming

| Action | How |
|---|---|
| New session | `shuriken` |
| List and pick a saved session | `shuriken --resume`, or `/resume` and `/sessions` in the TUI |
| Resume one by id | `shuriken --resume <id>` |
| Resume all open sessions | `/resumeall` (an alias for `/continue`) |
| Replay a finished session | `shuriken replay <session>` |
| Rename | `shuriken session rename`, or `/rename` |
| Bookmark a session, or remove the bookmark | `/save`, `/unsave` |
| Fork a session into a new window | `/fork` |
| Rewind to an earlier point | `/rewind` |
| Go back to the previous Catch Up session | `/back` |
| Show live sessions, working or ready | `/active` |
| Open the Catch Up picker | `/catchup` |

The commands are listed with their descriptions in [Slash commands](02-slash-commands.md).

## Context size

When the conversation nears the model's window, Shuriken compacts it: older turns are summarised and recent ones kept. `/compact` does it on demand. The `[compaction]` section controls it:

| Key | Default | Meaning |
|---|---|---|
| `mode` | `reactive` | When to compact |
| `reactive_threshold` | 0.80 | Fraction of the window that triggers compaction |
| `reactive_threshold_tokens` | 400000 | Absolute token cap for that trigger |
| `proactive_floor` | 0.40 | Lowest fraction at which proactive compaction may start |
| `proactive_floor_tokens` | 150000 | Absolute token floor for that |

`/context` shows what is using the window, and `/cache` shows prompt cache behaviour.

## Idle sessions

`[session]` sets `hibernation_idle_secs` (default 1800) and `hibernation_mode` (default `caches`). An idle session drops its caches to save memory and wakes when you return.

## Picker options

In `[display]`: `resume_project_scope`, `resume_recent_close_seconds`, `resume_open_elsewhere`, `resume_time`, `external_sessions` and `active_sessions_manager` change what the resume picker shows. The commented defaults in the config template describe each.

## Other agents' sessions

The picker has code to list sessions of other coding tools (Codex, Pi, Cursor, OpenCode). Claude Code session discovery was removed and returns nothing. See [Known gaps](99-known-gaps.md).
