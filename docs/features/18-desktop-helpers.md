# Desktop helpers

## Companion

`shuriken companion` is a per-login helper that does desktop work for the shared server. It starts in the background when a client launches and none is running (`[companion] autostart = true`). Changes to its toggles apply when it restarts.

| Toggle | Default | What it does |
|---|---|---|
| `voice`, `voice_waveform`, `voice_notifications` | true | Push-to-talk and its indicators (Linux) |
| `jarvis_fn_key`, `jarvis_key`, `jarvis_fn_launch`, `jarvis_fn_launch_args` | false, `fn` | Hold a key to talk to an always-on Jarvis (Linux) |
| `open` | true | Open URLs and files on behalf of the server |
| `spawn_terminal` | true | Open new terminal windows for the server |
| `lid` | true | Lid-close override while agents work |
| `browser_updates` | true | Hourly browser bridge auto-update (see [Known gaps](99-known-gaps.md)) |

## Menu bar (macOS)

`shuriken menubar` shows the session count in the menu bar. `[menubar] enabled = false` stops it, as does `SHURIKEN_NO_MENUBAR=1`.

## Power

`[power]`:

| Key | Default | Meaning |
|---|---|---|
| `prevent_sleep_while_streaming` | true | Keep the machine awake while a session is working. The display may sleep. `SHURIKEN_DISABLE_POWER_INHIBIT=1` forces it off |
| `block_lid_close` | true | Keep working when the lid closes. On macOS this runs `sudo -n pmset -a disablesleep 1` and needs a passwordless sudoers rule for `/usr/bin/pmset`, otherwise it is skipped. Original settings are saved to `~/.shuriken/lid_override.json` and restored afterwards |

## Launching

`shuriken setup-hotkey` installs the global launch hotkey (`Cmd+;` on macOS) and `shuriken setup-launcher` installs launcher integration. `[terminal] preferred` picks the terminal the hotkey opens: ghostty, iterm2, wezterm, warp, alacritty, vscode or terminal. Re-run `setup-hotkey` after changing it.

## Restarting

The daemon is shared, so restarting it ends the work of every attached session. `shuriken server reload` restarts it gracefully onto the newest binary.
