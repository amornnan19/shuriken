# MCP

Shuriken is a client of the Model Context Protocol. MCP servers add tools beyond the built-in ones.

## Config files

| File | Scope |
|---|---|
| `~/.shuriken/mcp.json` | All projects |
| `<project>/.shuriken/mcp.json` | One project (only when the project is allowed to use a `.shuriken` directory) |
| `<project>/.mcp.json` | One project |

The files of Claude Code (`~/.claude.json`, `~/.claude/mcp.json`, `.claude/mcp.json`) are no longer read. A one-time import from Codex CLI's MCP config still exists (see [Known gaps](99-known-gaps.md)).

## Commands

```bash
shuriken mcp list              # configured servers
shuriken mcp test <server>     # connect and list its tools
shuriken mcp login <server>    # OAuth for a remote server
shuriken mcp logout <server>
```

The `mcp` tool lets the model search tools by server, name or description and call them. OAuth login is only done from the command line.

## How tools are shown to the model

Set `mcp_tools` in `[tools]` or pass `--mcp-tools`:

| Value | Meaning |
|---|---|
| `auto` (default) | Expose tools directly until their estimated size reaches `mcp_tools_token_threshold` (default 8000 tokens), then switch to deferred |
| `eager` | Always expose every MCP tool directly |
| `deferred` | Hide them behind the `mcp` tool's search and call actions |

MCP servers run as your user and can do whatever their code does. Add only ones you trust.
