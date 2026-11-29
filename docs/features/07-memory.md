# Memory

Memory lets the agent keep facts between sessions. It is on by default (`[features] memory = true`).

## What is stored

Memories are small typed notes with tags and links. Project memory belongs to one repository. Global memory applies everywhere. Everything is saved locally under `~/.shuriken`.

## The memory tool

The model can remember, recall, search, list, forget, tag and link memories. You can do the same from the shell:

```bash
shuriken memory list
shuriken memory search <query>
shuriken memory export
shuriken memory import
shuriken memory stats
```

In the TUI, `/memory` toggles the memory feature.

## Recall

Recall uses typed decisions made by a provider the config names (`auto`, `shuriken`, `openrouter`, `typesafe`, `laya`, `aimlapi`), not embeddings. Without any key, local list, search, remember and forget still work. When a recall provider is used, the query and candidate memories are sent to it. Choose carefully if that matters to you.

The optional extraction of new memories by a model is a separate setting (`SHURIKEN_MEMORY_SIDECAR_ENABLED`).

## Related settings

| Key | Meaning |
|---|---|
| `[features] memory` | Turn memory on or off |
| `[features] persist_memory_injections` | Keep injected memories in the transcript |

## Bringing memory from Claude Code

There is no automatic import. The global skill `/sync-memory` (kept in `~/.shuriken/skills/`, not in the repository) reads Claude's project memory and saves it through the `memory` tool. It is one way and was not yet exercised at the time of writing.
