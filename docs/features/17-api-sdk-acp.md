# API, SDK and ACP

## Harness API

`shuriken api-bridge` serves a stable, versioned client API on a Unix socket. It is smaller than the internal `shuriken-protocol`: only curated, stable surface lives in `shuriken-harness-api`.

Rules of the format:

- Every frame is one JSON object on one line (NDJSON).
- Every frame carries `v`, the major version.
- Clients ignore unknown fields and skip unknown event kinds.
- Additive changes bump the minor version. Breaking changes bump the major version and are negotiated in the handshake.

The bridge is restarted through `selfdev reload-bridge` when working on Shuriken itself.

## SDK

`crates/shuriken-sdk` is a Rust client, `sdk/typescript` is a TypeScript client, and `sdk/npm` holds per-platform binary packages. The SDK CI job was removed from this project. Whether the TypeScript package still builds was not checked. See [Known gaps](99-known-gaps.md).

## ACP

`shuriken acp` runs Shuriken as an Agent Client Protocol adapter backed by the daemon, for editors that speak ACP. `[acp]`:

| Key | Default | Meaning |
|---|---|---|
| `profile` | `standard` | `standard` emits only spec-compatible messages. `extended` and `full` also emit ignorable `_shuriken/*` notifications |
| `tool_profile` | `full` | Tool profile requested when `shuriken acp` starts the daemon. Use `minimal` for fewer tools |

## Debug socket

`--debug-socket` (or `[display] debug_socket`) opens a debug socket on the server. `shuriken debug [COMMAND] [ARG]` talks to it, and the `debug_socket` tool exposes it to the agent.
