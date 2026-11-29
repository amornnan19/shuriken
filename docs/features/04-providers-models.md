# Providers and models

`shuriken provider list` prints the providers you can pass to `-p/--provider`. The list below is that output, with the credential kind each one uses.

| Id | Name | Credential |
|---|---|---|
| `claude` | Anthropic API | Direct Anthropic Messages API with an API key |
| `openai` | OpenAI | ChatGPT Plus or Pro subscription |
| `openrouter` | OpenRouter | API key, pay per token, 200+ models |
| `azure` | Azure OpenAI | Microsoft Entra ID or an Azure OpenAI API key |
| `opencode`, `opencode-go` | OpenCode Zen and Go | API key |
| `zai` | Z.AI | Coding Plan API key |
| `kimi` | Kimi Code | API key, dedicated coding endpoint |
| `conifer` | Conifer | API key, cost-routed gateway with local models |
| `groq`, `mistral`, `perplexity`, `togetherai`, `deepinfra`, `novita`, `xai`, `chutes`, `cerebras` | Hosted model APIs | API key |
| `grok-build` | Grok Build | Grok Build subscription through the Grok CLI transport |
| `alibaba-coding-plan` | Alibaba Cloud Coding Plan | API key, dedicated endpoint |
| `openai-compatible` | Any OpenAI-compatible endpoint | Base URL first, then API key |
| `cursor` | Cursor | Browser login or API key |
| `copilot` | GitHub Copilot | GitHub device flow |
| `gemini` | Gemini Code Assist (Cloud) | Paid Code Assist plan; needs `GOOGLE_CLOUD_PROJECT` |
| `antigravity` | Google (Antigravity) | Google account |
| `google` | Google / Gmail | Read, draft and send mail (used by the `gmail` tool) |
| `auto` | Auto-detect | Pick the best configured provider |

The `-p` option accepts more ids than this list (for example `bedrock`, `deepseek`, `nvidia-nim`, `lmstudio`, `ollama`, `huggingface`, `scaleway`, `stackit`, `nebius`, `openai-api`, `anthropic-api`). `shuriken --help` shows them all.

## Claude

In this project Claude is used with an Anthropic API key and nothing else. The Claude OAuth paths are disabled at their source, and the code that read Claude Code's credentials, Keychain item and `~/.claude.json` has been removed. Put the key in `ANTHROPIC_API_KEY` or run `shuriken login claude`.

## Switching models

| How | What happens |
|---|---|
| `/model` (or `/models`) | List and switch models in the picker |
| `-m <MODEL>` on the command line | Start with a model |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next and previous model |
| `Ctrl+B` in the picker | Save the choice as the default model |
| `/refresh-model-list` | Refresh the provider catalogs now |
| `/effort`, `/fast` | Reasoning effort and speed tier |
| `/transport` | Show or change the connection transport |

Model lists come from the providers' catalogs when a provider has one, with built-in lists only as an offline fallback. A new model id is picked up without a new Shuriken release.

## Useful settings

All in `[provider]` ([Configuration](10-config.md)):

| Key | Meaning |
|---|---|
| `default_provider`, `default_model` | What to start with |
| `model_picker_providers` | Only list these providers in `/model` |
| `anthropic_reasoning_effort`, `openai_reasoning_effort` | Default effort |
| `cross_provider_failover` | `countdown` (3 seconds, Esc cancels) or `manual` |
| `same_provider_account_failover` | Try another account of the same provider first |
| `stream_idle_timeout_secs` | How long to wait for streamed data (default 180) |
| `max_retries`, `retry_backoff_cap_secs` | Retry policy for 429, 5xx and network errors |
| `request_compression` | `auto`, `always` or `off` |

## Accounts and usage

- `/login`, `/logout`, `/auth`, `/account` (the combined account picker).
- `shuriken usage` and `/usage` show limits for connected providers. `/reset` reviews and confirms a usage-limit reset.
- Several accounts of one provider can be kept in a pool. Shuriken tries another account of the same provider before switching provider, unless you turn that off.

## Diagnosing a provider

- `shuriken auth status` and `shuriken auth doctor`.
- `shuriken provider-doctor <id>` walks catalog, picker, model switch, chat, streaming and tools for an OpenAI-compatible provider.
- `shuriken provider-test-coverage` shows which providers and models have live verification.
- `shuriken auth-test` runs login, credential probe, refresh and a provider smoke test.

## Credentials you must supply yourself

The Gemini and Antigravity logins no longer carry built-in OAuth client credentials. They need `GEMINI_CLIENT_ID` and `GEMINI_CLIENT_SECRET`, or `SHURIKEN_ANTIGRAVITY_CLIENT_ID` and `SHURIKEN_ANTIGRAVITY_CLIENT_SECRET`, in the environment. An error names the missing variable.
