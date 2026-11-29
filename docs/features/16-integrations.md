# Integrations

## Web search

The `websearch` tool uses the provider's own server-side search when `prefer_native` is true (default) and the provider has one. Otherwise it uses `[websearch] engine`. The defaults are:

| Key | Default |
|---|---|
| `prefer_native` | true |
| `engine` | `duckduckgo` |
| `fallback_engines` | `["bing"]` |
| `bing_market` | `en-US` |

Other engines: Kagi (`kagi_api_key_env`, see [`../kagi-web-search.md`](../kagi-web-search.md)), SearXNG (`searxng_url`), and a custom JSON endpoint (`endpoint`, `method`, `query_param`, `params`, `headers`, `header_env`, and JSON pointers for results, title, url and snippet). Native search can be limited with `native_max_uses`, `native_allowed_domains` and `native_blocked_domains`.

## Browser

`shuriken browser setup | status | detect [BROWSER]` installs and checks the bridge for firefox, chrome, chromium, edge, brave or safari. The `browser` tool then drives that browser. `[tools] browser_handoff` is an opt-in extra.

## Gmail and Google Calendar

`shuriken login google` signs in. The `gmail` tool reads, drafts and sends. The `calendar` tool lists, views, creates, updates and deletes events. Sending mail and changing events act as you.

## Codemode

`codemode` runs JavaScript written by the model in a QuickJS sandbox. Inside it, `tools.<name>(args)` calls other tools, and `Promise.all` runs calls in parallel. Only the values it returns and what it logs reach the conversation. It has no filesystem, network or timers of its own. Limits: 64 MB heap, 300 seconds, 2000 tool calls. Turn it off with `[tools] codemode = false` or `SHURIKEN_CODEMODE=0`.

## Computer use (macOS)

`macos_computer_use` can screenshot, run OCR, read the UI tree, click and type, and press UI elements through Accessibility in the background. It needs the Screen Recording and Accessibility permissions. It acts on your real desktop.

## Documentation search

`shuriken_docs` searches the Markdown in `README.md` and `docs/*.md` that is embedded into the binary at build time. Files in subfolders such as `docs/features/` are not part of that corpus.

## Memory-adjacent and optional crates

Embeddings, PDF reading and Mermaid rendering are separate crates (`shuriken-embedding`, `shuriken-pdf`, `shuriken-mermaid-render`).
