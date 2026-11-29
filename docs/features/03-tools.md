# Tools

Tools are what the model can do. There are 43 built-in tool names in the source (`crates/shuriken-app-core/src/tool/`). Which ones a session actually sees depends on the tool profile and the allow and deny lists (see [Choosing tools](#choosing-tools)).

## Files and code

| Tool | What it does |
|---|---|
| `read` | Read a file. Handles text, images and PDFs |
| `write` | Write a whole file |
| `edit` | Atomic edit with a non-empty list of exact replacements. Each `old_string` must match once unless `replace_all` is set |
| `apply_patch` | Multi-file patch in the Codex `*** Begin Patch` format or a unified diff |
| `patch` | Apply a unified diff (`---` and `+++` headers). `apply_patch` is preferred |
| `agentgrep` | Search code and file names. Modes: grep (default), find, outline, trace |
| `bash` | Run a shell command. Long calls are handed to the background after a timeout ([Configuration](10-config.md), `auto_background_timeout_ms`). Guarded by the [destructive command gate](12-safety.md) |
| `bg` | Manage background tasks: list, status, output, tail, cancel, wait |
| `batch` | Run independent tool calls in parallel |
| `codemode` | Run model-written JavaScript in an embedded QuickJS sandbox that can call the other tools. See [Integrations](16-integrations.md) |

## Conversation, planning and agents

| Tool | What it does |
|---|---|
| `todo` | The session todo list with phases and lanes ([Swarm and agents](06-swarm-agents.md)) |
| `initiative` | Durable initiatives that outlive one session |
| `swarm` | Spawn and talk to helper agents, await them, stop and resume them |
| `user_response` | Ask the user a question and wait for the answer |
| `session_search` | Search past sessions (Shuriken's own) |
| `conversation_search` | Search the history of the current conversation |
| `memory` | Remember, recall, search, list, forget, tag and link memories ([Memory](07-memory.md)) |
| `skill_manage` | List, load, read and reload skills ([Skills](08-skills.md)) |
| `shuriken_docs` | Search the documentation bundled into the executable |

## The web and the outside world

| Tool | What it does |
|---|---|
| `websearch` | Web search. Uses the provider's own server-side search when available, or Kagi / a custom backend ([Integrations](16-integrations.md)) |
| `webfetch` | Fetch a URL as text, markdown or HTML |
| `browser` | Drive your browser through a bridge |
| `gmail` | Read, draft and send mail |
| `calendar` | Google Calendar: list, view, create, update, delete events |
| `mcp` | Search and call tools of connected MCP servers, or manage servers ([MCP](09-mcp.md)) |
| `open` | Open or reveal a file, folder or URL for the user |
| `macos_computer_use` | Control the macOS desktop: screenshot, OCR, accessibility tree, click and type, background Accessibility actions |

## Display

| Tool | What it does |
|---|---|
| `panel` | Open desktop panels from Markdown content or a Markdown/PDF file |
| `side_panel` | Show content in the TUI side panel |
| `applet` | Declarative interactive UI hosted by Shuriken Desktop (the Desktop app lives in a separate repository) |

## Scheduling and ambient work

| Tool | What it does |
|---|---|
| `schedule` | Schedule independent future tasks |
| `schedule_ambient` | Schedule an ambient task |
| `end_ambient_cycle` | End the current ambient cycle |
| `request_permission` | Ask the user for permission from an ambient run |
| `send_message` | Send the user a message from an ambient run |

See [Ambient mode](13-ambient-notifications.md).

## Developing Shuriken itself

| Tool | What it does |
|---|---|
| `selfdev` | Build, test, reload and screenshot Shuriken from its own checkout |
| `desktop_selfdev` | The same for Shuriken Desktop |
| `debug_socket` | Send commands to the debug socket |
| `exec-worker` | Internal worker for remote execution |
| `maintainer_feedback` | Send product feedback to the maintainer (see [Known gaps](99-known-gaps.md)) |
| `integration_tools` | Directory of third-party tools (off by default, see [Known gaps](99-known-gaps.md)) |

## Choosing tools

The `[tools]` section of the config and these flags decide what the model sees:

| Setting | Effect |
|---|---|
| `profile = "full"` | All built-in tools (default) |
| `profile = "minimal"` (or `lite`) | Core coding tools only. The template comment lists bash, read, write, edit, apply_patch, patch, agentgrep and a few more. It also names `multiedit`, `glob`, `grep` and `ls`, which are not tool names in this source tree |
| `profile = "none"` | No built-in tools |
| `enabled = [...]` | Allow-list. `["*"]` means everything |
| `disabled = [...]` | Hide tools after the profile and allow-list are applied |
| `disable_base_tools = true` | No built-in tools unless `enabled` is set |
| `codemode = true` | The `codemode` tool (default on). Env: `SHURIKEN_CODEMODE=0` turns it off |
| `browser_handoff` | Opt-in browser handoff (default off) |

Command line equivalents: `--tool-profile`, `--tools`, `--disabled-tools`, `--disable-base-tools`.

## Hooks around tools

Lifecycle hooks let outside programs watch or gate the agent: `turn_start`, `turn_end`, `session_start`, `session_end`, `pre_tool`, `post_tool`, plus `pre_tool_transform` to rewrite tool input before policy gates run. See the `[hooks]` section in [Configuration](10-config.md).
