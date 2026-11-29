# TUI

The terminal interface is built with ratatui. It shows the conversation, a prompt box, a status line and optional side widgets.

## Layout

- **Transcript.** User messages, assistant text, reasoning (when shown), tool calls with their output, and diffs.
- **Prompt box.** Multi-line input. Queue mode (`[display] queue_mode`) lets you type while the agent works.
- **Info widget.** A docked column with model, usage-limit bars, todos, swarm state and the Commits box. `info_widget_dock` and `Alt+I` control it. When the column is aligned to the top, Commits comes first, and its footer shows `↓N behind` when the remote is ahead.
- **Side panel.** Markdown, diagrams or content pushed by the `side_panel` tool (`Alt+M`).
- **Diagram pane.** Mermaid diagrams (`Alt+T`).
- **Swarm panel.** Focus with `Alt+N`.
- **Workspace map.** Navigate sessions in a grid with `Alt+H/J/K/L`.
- **Overlays.** Pickers for models, sessions, accounts and usage.

Chrome rows (headers, account rows, status labels) are kept to one visual row and truncated with an ellipsis instead of wrapping. Chat prose wraps normally.

## Default keys

From `[keybindings]`. Every one can be changed.

| Key | Action |
|---|---|
| `Ctrl+K` / `Ctrl+J` | Scroll up and down |
| `Alt+U` / `Alt+D` | Scroll a page |
| `Ctrl+[` / `Ctrl+]` | Jump to the previous or next prompt |
| `Ctrl+G` | Scroll bookmark |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next and previous model |
| `Alt+Up` / `Alt+Down` | Speed up or down |
| `Alt+C` | Toggle centered layout |
| `Ctrl+P` | Toggle auto-poke |
| `Alt+H/J/K/L` | Workspace navigation |
| `Alt+M` | Side panel |
| `Alt+Y` | Copy selection mode |
| `Alt+T` | Diagram pane |
| `Alt+Shift+M` | Diagram pane visibility |
| `Alt+S` | Typing scroll lock |
| `Alt+G` | Commit log |
| `Alt+I` | Info widget |
| `Alt+N` | Swarm panel focus |

The effort keys depend on the terminal. Use `/hotkeys` to see the bindings in effect.

## Display settings

In `[display]`: `diff_mode` (`inline` by default), `centered`, `mouse_capture`, `pin_images`, `usage_display`, `show_thinking`, `reasoning_display`, `markdown_spacing`, `latex_rendering`, `emoji`, `idle_animation`, `prompt_entry_animation`, `compact_notifications`, `show_bash_output`, `tool_call_details`, `keybinding_hints`, `disabled_animations`.

Slash commands for these: `/colors`, `/diff`, `/splitview`, `/alignment`, `/thinking-display`, `/latex`, `/tool-call-details`, `/compact-notifications`.

## Usage bars

Usage-limit bars share one renderer, one glyph and one used-versus-remaining convention, in the info widget, the usage overlay and the account rows.

## Images and diagrams

Terminal image protocols are used when available. Mermaid rendering is built in and can be turned off with `[features] mermaid`.
