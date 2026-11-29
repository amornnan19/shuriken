# Swarm and agents

One session can start helper agents that work in parallel and report back. The `swarm` tool is what the model calls. The `/swarm`, `/agents` and `/subagent` commands are for you.

## Roles

- **Coordinator.** The root session. It spawns workers, reads their reports and owns the outcome.
- **Workers.** Helper sessions given one task lane each. They report to the coordinator.
- **Subagents and sidecars.** Short helpers started by a tool, not by the todo plan.

## The swarm tool

Actions: `spawn`, `message`, `status`, `plan_status`, `list`, `summary`, `await_members`, `stop`, `resume`, `retry`, `list_models`, `list_swarms`. Messages can go to one agent, to a channel, or to everyone, and may notify, interrupt or wake the receiver.

## The todo plan

Work is tracked as a phased plan. Phases run in order, lanes inside a phase run in parallel, and items inside a lane run in order. A lane can be owned by `self` or by a `worker` that spawns when the lane is ready. Every item has a status and a confidence level. See the `todo` tool in [Tools](03-tools.md).

## Settings

In `[agents]` ([Configuration](10-config.md)):

| Key | Default | Meaning |
|---|---|---|
| `swarm_model` | inherit | Model for spawned workers. Unset means they use the spawner's model |
| `swarm_model_selection` | `false` | Let an agent choose a worker model |
| `swarm_model_allowlist` | `[]` | Exact model or route strings an agent may choose |
| `swarm_root_effort` | `low` | Reasoning effort of the root while `/effort swarm` is selected |
| `swarm_spawn_mode` | `inline` | How agents are opened. Other values open visible windows or run headless |
| `swarm_max_concurrent_agents` | 32 | Cap on live workers in one swarm. 0 disables the guard |
| `swarm_stall_after_secs` | 600 | A worker with no activity for this long is flagged as stalled |

Environment overrides exist for each, such as `SHURIKEN_SWARM_MODEL` and `SHURIKEN_SWARM_MAX_CONCURRENT_AGENTS`.

`[features] swarm = true` turns the whole feature on. `[terminal] spawn_hook` decides where visible agent windows open (for example `tmux new-window`).

## Automatic review and judging

`/autoreview` and `/autojudge` show or toggle automatic end-of-turn review and judging. `/review` and `/judge` launch a one-shot headed review or judge session. `/test` verifies a claim or the current changes with layered tests. `/improve` autonomously improves the repository, and `/refactor` runs a safe refactor loop.

## Overnight and initiatives

`/overnight` runs a supervised overnight coordinator. `/initiatives` and the `initiative` tool keep durable goals across sessions. `/goals` is a legacy alias for `/initiatives`.
