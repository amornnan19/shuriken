# Shuriken documentation

Shuriken is a terminal coding agent with a long-lived server, a TUI client and
a multi-agent swarm. This directory is the home for its documentation.

- [`features/`](features/00-overview.md): one page per feature area (CLI, slash commands, tools, providers, sessions, swarm, memory, skills, MCP, config, TUI, safety, and more). [`features/index.html`](features/index.html) is the same content as one page with a table of contents. Rebuild it with `python3 scripts/build_feature_docs_html.py`.
- [`ssh-slash-commands.md`](ssh-slash-commands.md): slash commands available in an SSH session.
- [`kagi-web-search.md`](kagi-web-search.md): configuring Kagi as the web search backend.

The project README at the repository root covers installation from source.
