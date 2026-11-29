# Ambient mode and notifications

## Ambient mode

Ambient mode is a background agent that wakes on a schedule and works while you are away. It is off by default (`[ambient] enabled = false`).

```bash
shuriken ambient status
shuriken ambient log
shuriken ambient trigger
shuriken ambient stop
shuriken permissions      # review pending permission requests
```

| Key | Default | Meaning |
|---|---|---|
| `enabled` | false | Turn it on |
| `provider`, `model` | unset | What the ambient agent uses |
| `allow_api_keys` | false | Let it spend API-key money |
| `api_daily_budget` | unset | Token budget per day when API keys are allowed |
| `min_interval_minutes`, `max_interval_minutes` | 5, 120 | Wake interval range |
| `pause_on_active_session` | true | Stay quiet while you are working |
| `proactive_work` | true | Do useful work, not only maintenance |
| `work_branch_prefix` | `ambient/` | Branch names for its work |
| `visible` | unset | Show it in a window |

Tools for it: `schedule_ambient`, `end_ambient_cycle`, `request_permission`, `send_message`. `schedule` queues independent future tasks.

## Desktop notifications

`[notifications]` covers interactive sessions: a notification when a long turn ends, with the session name, the duration, todo progress and a snippet of the last message. It fires by default only for turns of 120 seconds or more and while the terminal is unfocused.

`[safety] desktop_notifications = true` covers ambient mode.

## Remote channels for ambient mode

In `[safety]`, each off by default:

| Channel | Keys |
|---|---|
| ntfy | `ntfy_topic`, `ntfy_server` |
| Email | `email_enabled`, `email_to`, `email_from`, SMTP and IMAP settings, `email_reply_enabled` |
| Telegram | `telegram_enabled`, bot token, chat id, `telegram_reply_enabled` |
| Discord | `discord_enabled`, bot token, channel id, `discord_reply_enabled` |
| Cloud relay | `jade_relay_*` (see [Known gaps](99-known-gaps.md)) |

When a `*_reply_enabled` key is on, your reply becomes a directive for the agent. Keep bot tokens in the environment variables the comments name, not in the file.

## Gateway

`[gateway]` (off by default, port 7643, bind `0.0.0.0`) is a gateway for mobile and web clients, paired with `shuriken pair`. Binding to all interfaces is the default when you turn it on, so set `bind_addr` yourself.
