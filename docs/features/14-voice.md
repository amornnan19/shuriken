# Voice

These are optional and off unless you configure them.

## Dictation

`shuriken dictate` runs your configured speech-to-text command and sends the result to the prompt. `shuriken transcript [TEXT]` injects text from any other source into the active TUI.

`[dictation]`:

| Key | Default | Meaning |
|---|---|---|
| `command` | empty | Your program, which prints the transcript on stdout |
| `mode` | `send` | What to do with the result |
| `key` | `off` | Push-to-talk key |
| `timeout_secs` | 90 | Stop waiting after this |
| `vocabulary` | unset | Words to bias recognition toward |
| `recorder` | unset | Recorder command (Linux example uses `arecord`) |
| `global_devices` | `[]` | Input devices for global hotkeys (Linux) |
| `composer_preview` | unset | Preview the transcript before sending |

`/dictate` and `/voice` are the in-session commands.

## Jarvis

Experimental voice conversation: `--jarvis`, `--jarvis-always-on`, `--jarvis-screen`. Speech output is configured in `[jarvis.speech]`. With the companion, a held Fn key (or Right Shift) can talk to an always-on Jarvis from any window. That part is Linux only.

## Not verified

No voice feature was run while writing this page.
