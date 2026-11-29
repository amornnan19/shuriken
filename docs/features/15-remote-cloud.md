# Remote and cloud

## SSH

Run the TUI against a Shuriken server on another machine:

```bash
shuriken --ssh user@host
```

Related flags: `--ssh-binary` (the remote binary), `--ssh-server-socket` (the remote socket), `--remote-working-dir`. In the TUI, `/ssh` connects using the system SSH, and `/remote` lets you reach the current session from another machine. Which slash commands work in an SSH session is listed in [`../ssh-slash-commands.md`](../ssh-slash-commands.md).

## Connecting to a server

`shuriken connect` attaches to a running server. `shuriken serve` starts one. `--socket <PATH>` picks a custom socket, which also gives you an isolated server for testing.

## Cloud commands

`/cloud` moves a session and its swarm to cloud, `/local` brings it back, and `/mobile` moves to Shuriken Cloud and pushes a notification to resume on a phone. `shuriken pair` creates a pairing code for an iOS or web client. `[cloud] local_access_seconds` (default 86400) bounds the local resource access after a handoff.

These commands belong to a hosted service that this project does not run. They are inherited code and are listed in [Known gaps](99-known-gaps.md). The project rule is that the program makes no cloud request.

## Restoring windows after a reboot

`shuriken restart save | restore | status | clear` saves the set of open windows and reopens them.
