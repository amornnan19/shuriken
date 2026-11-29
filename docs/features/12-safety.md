# Safety

## Destructive command gate

Every `bash` command goes through a deterministic gate before it runs (`crates/shuriken-app-core/src/tool/bash_destructive_gate.rs`, using `shuriken-command-risk`). It is the barrier between a model's `rm -rf` and your data.

1. **Blast-radius assessment.** The command is assessed in the working directory and with the scratch directory the child shell will actually get.
2. **Verdict.** A risky command that is not catastrophic gets a *confirm* verdict. The tool refuses it and returns a reflection prompt that a blind retry cannot satisfy. The model has to resend the command with a `justification`.
3. **Catastrophic targets are denied outright.** The root directory, `$HOME`, credential stores and device nodes.

The agent cannot lift the refusal by itself. If the gate refuses a command that you do want run, run it yourself.

## Permissions for background work

An ambient run cannot ask you in the terminal. It uses the `request_permission` tool, and the request waits for you in `shuriken permissions` or in a notification channel. See [Ambient mode](13-ambient-notifications.md).

## Hooks as policy

`[hooks] pre_tool` can run your own program before each tool call. `pre_tool_transform` can rewrite tool input first. `post_tool_feedback` can feed lint output back to the model. Timeouts are configurable.

## Project rules enforced in CI

- `scripts/check_no_claude_paths.py` fails the build when core code reads Claude Code directories.
- Dependency boundaries and `cargo fmt --check` run on every branch push. Clippy runs and fails on errors.
- The `main` branch needs a pull request. No bypass actors, no force push, no deletion.

## What is not a sandbox

Shuriken runs tools as your user. The gate lowers the chance of a destructive command but is not isolation. The `macos_computer_use` tool, `browser` and `gmail` act with your real accounts.
