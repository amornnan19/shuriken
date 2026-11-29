# Slash commands

Every slash command registered in the TUI, grouped by purpose. Descriptions are the strings the TUI itself shows. A command marked *(alias)* is another name for the one in its description. Commands marked *(remote)* are only offered in a client connected to a server.

The registry is `crates/shuriken-tui/src/tui/app/state_ui_input_helpers.rs`. The test `ssh_slash_capability_matrix_covers_entire_registry` keeps [`../ssh-slash-commands.md`](../ssh-slash-commands.md) complete.

## Help and information

| Command | What it does |
|---|---|
| `/help` | Show help and keyboard shortcuts |
| `/?` | Show help and keyboard shortcuts |
| `/commands` | Alias for /help *(alias)* |
| `/version` | Show current version |
| `/changelog` | Show recent changes in this build |
| `/info` | Show session info and tokens |
| `/context` | Show the full session context snapshot |
| `/config` | Show or edit configuration |
| `/log` | Mark the current location in the Shuriken logs |
| `/hotkeys` | List hotkeys with your personal usage |
| `/keys` | Show keybinding conflicts with your terminal and OS (/keys refresh to rescan) |
| `/skills` | Show loaded skills and shuriken-endorsed recommendations |
| `/usage` | Show connected provider usage limits |
| `/reset` | Review and confirm an OpenAI or Claude usage limit reset |
| `/cache` | Show cache stats; extend/5m saves Anthropic TTL |
| `/productivity` | Generate a shareable usage report + dashboard image |
| `/wrapped` | Alias for /productivity *(alias)* |

## Models, providers and accounts

| Command | What it does |
|---|---|
| `/model` | List or switch models |
| `/models` | Alias for /model *(alias)* |
| `/provider-test-coverage` | Show live-test evidence for the current provider/model |
| `/refresh-model-list` | Refresh provider model catalogs |
| `/effort` | Show or change reasoning effort (see `/effort` help in the TUI) |
| `/fast` | Toggle fast mode |
| `/transport` | Show/change connection transport |
| `/auth` | Show authentication status |
| `/login` | Login to a provider |
| `/logout` | Log out of a provider |
| `/account` | Open the combined account picker |
| `/accounts` | Alias for /account *(alias)* |

## Conversation control

| Command | What it does |
|---|---|
| `/cancel` | Cancel the current prompt or operation |
| `/clear` | Clear conversation history |
| `/cls` | Clear the view only, keeping context |
| `/rewind` | Rewind conversation to previous message |
| `/compact` | Compact context |
| `/fix` | Recover when the model cannot continue |
| `/poke` | Poke model to resume with incomplete todos |
| `/plan` | Create a plan-only response as a plan card |
| `/btw` | Ask a side question in the side panel |
| `/transcript` | Open the current session transcript file |
| `/transfer` | Compact context into a fresh handoff session |

## Agents, review and automation

| Command | What it does |
|---|---|
| `/agents` | Configure models for agent roles |
| `/subagent` | Launch a subagent manually |
| `/subagent-model` | Show/change subagent model policy |
| `/swarm` | Toggle swarm feature |
| `/swarm-prompt` | Open the active swarm routing prompt in your editor |
| `/autoreview` | Show/toggle automatic end-of-turn review |
| `/autojudge` | Show/toggle automatic end-of-turn judging |
| `/review` | Launch a one-shot headed review session |
| `/judge` | Launch a one-shot headed judge session |
| `/test` | Verify a claim/current changes with layered tests |
| `/improve` | Autonomously improve the repository |
| `/refactor` | Run a safe refactor loop |
| `/overnight` | Run a supervised overnight coordinator |
| `/initiatives` | Open initiatives overview / resume tracked initiatives |
| `/goals` | Legacy alias for /initiatives |
| `/triage` | Triage new GitHub issues and autonomously fix the safe ones |
| `/memory` | Toggle memory feature |
| `/todos` | Show the session todo list as a card in the chat |

## Git and releases

| Command | What it does |
|---|---|
| `/git` | Show git status for the session working directory |
| `/commit` | Make logical commits from current changes |
| `/commit-push` | Make logical commits from current changes, then push |
| `/merge` | Merge current branch into main/master and switch to it (no push) |
| `/fast-release` | Publish Linux immediately from the warm selfdev cache; CI adds other platforms |
| `/fast-macos-release` | Publish a prepared macOS arm64 build immediately; CI adds other platforms |
| `/remote-release` | Push the release tag immediately; CI builds and publishes every platform |
| `/merge-remote-release` | Merge into main/master, validate, push, and release remotely |

## Sessions and workspace

| Command | What it does |
|---|---|
| `/resume` | Open session picker |
| `/sessions` | Alias for /resume *(alias)* |
| `/session` | Alias for /resume *(alias)* |
| `/active` | Manage live sessions (working vs ready) |
| `/catchup` | Open Catch Up picker |
| `/back` | Return to the previous Catch Up session |
| `/save` | Bookmark session for easy access |
| `/unsave` | Remove bookmark from session |
| `/rename` | Rename current session |
| `/fork` | Fork session into a new window (optional prompt) |
| `/workspace` | Niri-style session workspace |
| `/continue` | Continue every interrupted live session that would auto-resume *(remote)* |
| `/resumeall` | Alias for /continue *(alias)* |
| `/quit` | Exit Shuriken |

## Remote, cloud and devices

| Command | What it does |
|---|---|
| `/ssh` | Connect to a remote machine using system SSH |
| `/remote` | Reach this session from another machine |
| `/cloud` | Move this session and swarm to cloud, or /cloud replace to copy local code |
| `/local` | Bring a cloud session back to this machine |
| `/mobile` | Move to Shuriken Cloud and send a push to resume on mobile |
| `/desktop` | Open this session in Shuriken Desktop |

## Display and input

| Command | What it does |
|---|---|
| `/colors` | List, configure, and score every TUI color |
| `/diff` | Cycle or set diff display mode (off/inline/full/file) |
| `/splitview` | Mirror the current chat in the side panel |
| `/split-view` | Alias for /splitview *(alias)* |
| `/observe` | Show the latest tool context in the side panel |
| `/alignment` | Show/change default text alignment |
| `/compact-notifications` | Show/toggle single-line swarm/file-activity notifications |
| `/show-agentgrep-output` | Show/toggle full agentgrep search output inline in chat |
| `/tool-call-details` | Show/toggle dimmed technical details on tool rows with an intent |
| `/latex` | Toggle LaTeX images (on/off/status/none/unicode/image) |
| `/thinking-display` | Show/hide the model's thinking text (off/full/current) |
| `/terminal-setup` | Fix Shift+Enter newlines |
| `/voice` | Voice input: speak, then send (Ctrl+Space) |
| `/dictate` | Run configured external dictation command |
| `/dictation` | Alias for /dictate *(alias)* |

## Install, reload and development

| Command | What it does |
|---|---|
| `/reload` | Reload into newest available binary |
| `/restart` | Restart with current binary |
| `/rebuild` | Background rebuild and auto reload |
| `/selfdev` | Open a new self-dev Shuriken session |
| `/update` | Update and live-reload (optional: prerelease|stable) |
| `/update-sim` | Preview update UI safely (Alt+_) |
| `/client-reload` | Force reload client binary *(remote)* |
| `/server-reload` | Force reload server binary *(remote)* |
| `/onboarding-preview` | Preview the first-run onboarding screen |
| `/onboarding-sim` | Rehearse real first-run onboarding as a new user (Alt+5 restart, Cmd+5 toggle) |
| `/debug-visual` | Toggle visual debug overlay |
| `/screenshot-mode` | Toggle screenshot capture mode |
| `/screenshot` | Capture a screenshot debug state |
| `/record` | Record a demo capture |

## Feedback, support and subscription

| Command | What it does |
|---|---|
| `/feedback` | Send feedback about Shuriken |
| `/telemetry` | Show or change what Shuriken sends |
| `/support` | Email support with diagnostics prefilled |
| `/subscription` | Show shuriken subscription status |
| `/subscribe` | Why and how to subscribe to shuriken |

## Hidden commands

Registered but not shown in the command list. Most are alternate names.

| Command | What it does |
|---|---|
| `/model-status` | Alias for /provider-test-coverage |
| `/todo` | Alias for /todos |
| `/color` | Alias for /colors |
| `/commit-and-push` | Alias for /commit-push |
| `/cut-release` | Alias for /fast-release |
| `/commit-push-release` | Alias for /cut-release |
| `/thinking` | Alias for /thinking-display |
| `/reasoning` | Alias for /thinking-display |
| `/clear-view` | Alias for /cls |
| `/keybindings` | Alias for /keys |
| `/update-rehearsal` | Self-dev: run the real updater against a fake local release in a sandbox (Alt+Shift+U) |
| `/split` | Alias for /fork |
| `/resume-all` | Alias for /continue |
| `/z` | Secret premium-mode command |
| `/zz` | Secret premium-mode command |
| `/zzz` | Secret premium-mode command |
| `/zstatus` | Secret premium-mode status command |

*Counts: 120 listed commands and 17 hidden ones, 137 in total, read from the registry.*
