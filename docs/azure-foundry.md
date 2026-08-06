# Azure AI Foundry provider

Jarvis supports pluggable [custom model providers](./config.md) via
`model_providers.<id>` in `~/.jarvis/config.toml`. This page documents a
ready-to-use provider for **Azure AI Foundry**, so this fork can talk to
Azure-hosted OpenAI-family model deployments instead of `api.openai.com`.

The values below (resource name, deployment names) match one specific Azure AI
Foundry project the owner set this fork up against. If you fork this further
for a different Azure account, swap in your own resource/deployment names.

- Foundry resource: `useshellgendevaif`
- Azure OpenAI-compatible endpoint: `https://useshellgendevaif.openai.azure.com`
- Foundry project (agents/assistants) endpoint, for reference only — not used
  by this provider, which talks to the Azure OpenAI-compatible surface instead:
  `https://useshellgendevaif.services.ai.azure.com/api/projects/useshellgendevprojectaif`
- OpenAI-family deployments usable through this provider: `gpt-5.6-sol`,
  `gpt-5.5`, `gpt-5.4`, `azure-devop-gpt-5.4-mini`

## Why `wire_api = "responses"`, and which base URL shape

Jarvis speaks exactly one wire protocol to model providers:
`wire_api = "responses"` (the OpenAI Responses API). `wire_api = "chat"` was
removed upstream — configuring it raises a hard config error pointing to
[openai/codex#7782](https://github.com/openai/codex/discussions/7782). So any
custom provider, Azure included, must speak the Responses API, not the older
Chat Completions API.

Azure OpenAI resources can expose an OpenAI-Responses-API-compatible surface
in two different URL shapes. Both were verified in this repo (config parses,
`azure_foundry` provider resolves, `jarvis doctor` / `jarvis exec` show the
right `model`/`provider`) — only the actual network call couldn't be tested
end-to-end, since no API key was available while preparing this change (see
[Known limitations](#known-limitations-not-implemented) and
[Smoke test](#smoke-test-run-this-once-you-have-a-key) below).

1. **Versioned endpoint + explicit `api-version` (used below, recommended).**
   `base_url = "https://<resource>.openai.azure.com/openai"` with
   `query_params = { api-version = "..." }`. This is the exact shape Jarvis's
   own [advanced config docs](https://developers.openai.com/codex/config-advanced)
   document as the canonical "Azure provider" example for
   `wire_api = "responses"`, so it's the best-tested path and the one this
   fork defaults to.
2. **Unified `/v1` endpoint (documented fallback).**
   `base_url = "https://<resource>.openai.azure.com/openai/v1"`, Azure's newer
   surface that mirrors `api.openai.com/v1` and drops the explicit
   `api-version` query param. Use this instead if your Azure OpenAI resource
   is only provisioned against the newer v1 preview surface, or if option 1
   above 404s for your resource — see [Switching endpoint shapes](#switching-endpoint-shapes)
   below.

## 1. Get an API key

This fork does not (and must never) ship a real key. Get your own:

1. Open the [Azure AI Foundry portal](https://ai.azure.com/) and select the
   `useshellgendevaif` resource (or your own resource, if you forked this
   further).
2. Go to **Keys and Endpoint** in the resource's left nav.
3. Copy **KEY 1** (or **KEY 2**).

If your Azure identity doesn't have permission to view keys, you (or an
admin) need the `Microsoft.CognitiveServices/accounts/OpenAI/*` data-plane
action — typically granted via the built-in **Cognitive Services OpenAI User**
(read-only, can call inference) or **Cognitive Services OpenAI Contributor**
(can also manage keys/deployments) RBAC role on the resource. If you'd rather
not manage a static key at all, see [Alternative: Azure AD token auth](#alternative-azure-ad-entra-id-token-auth-instead-of-a-static-key).

## 2. Export the key locally — never commit it

```shell
# e.g. in ~/.zshrc, ~/.bashrc, or ~/.config/fish/config.fish
export AZURE_AI_FOUNDRY_API_KEY="<your key from the portal>"
```

Open a new shell (or `source` your shell profile) so `jarvis` can see it.
**Do not** put this value in any file inside this repo, in `config.toml`, or
in a fixture/test file — `env_key` (below) tells Jarvis to read it from the
environment at runtime instead.

## 3. Provider config

Add this to `~/.jarvis/config.toml` (create the file/directory if it doesn't
exist yet):

```toml
model_provider = "azure_foundry"
model = "gpt-5.6-sol"

[model_providers.azure_foundry]
name = "Azure AI Foundry"
base_url = "https://useshellgendevaif.openai.azure.com/openai"
env_key = "AZURE_AI_FOUNDRY_API_KEY"
query_params = { api-version = "2025-04-01-preview" }
wire_api = "responses"
request_max_retries = 4
stream_max_retries = 10
stream_idle_timeout_ms = 300000
```

`api-version = "2025-04-01-preview"` is the version Jarvis's own documented
Azure example uses. Azure API versions are periodically deprecated — if
requests fail with a 404/`DeploymentNotFound`-style error once you have a real
key, check the **Keys and Endpoint** or **Model deployments** blade for the
resource's currently supported API version and update this value.

`azure_foundry` is not a reserved provider id (`openai`, `ollama`,
`lmstudio`, and `amazon-bedrock` are reserved for built-in providers and
can't be overridden), so this id is safe to use as-is.

### Switching endpoint shapes

If the config above 404s against your resource, try the unified `/v1` form
instead — replace the `base_url` and `query_params` lines with:

```toml
base_url = "https://useshellgendevaif.openai.azure.com/openai/v1"
# no query_params needed for the /v1 surface
```

## 4. Per-deployment profiles

Jarvis profiles live at `${JARVIS_HOME}/<name>.config.toml` (i.e.
`~/.jarvis/<name>.config.toml`) — flat files with plain top-level keys that
layer on top of `config.toml`, selected with `--profile <name>` /
`-p <name>`. (The older `[profiles.<name>]` table inside a single
`config.toml` is deprecated — use one file per profile instead.)

Profile names are restricted to letters, digits, `_`, and `-` (no dots), so
the deployment names below (which contain dots) become their profile-name
equivalent with dots replaced by hyphens. The `model` value *inside* each
file still uses the real deployment name:

`~/.jarvis/gpt-5-5.config.toml`:

```toml
model_provider = "azure_foundry"
model = "gpt-5.5"
```

`~/.jarvis/gpt-5-4.config.toml`:

```toml
model_provider = "azure_foundry"
model = "gpt-5.4"
```

`~/.jarvis/azure-devop-gpt-5-4-mini.config.toml`:

```toml
model_provider = "azure_foundry"
model = "azure-devop-gpt-5.4-mini"
```

Use them with, e.g.:

```shell
jarvis --profile gpt-5-5 "explain this repo"
jarvis exec --profile azure-devop-gpt-5-4-mini "run the test suite and summarize failures"
```

(`model_provider` is repeated in each profile so the profile is fully
self-contained; it's harmless if `config.toml` already sets the same
default.)

## Alternative: Azure AD (Entra ID) token auth instead of a static key

Instead of a long-lived static key, Jarvis also supports command-backed
auth: it runs a command you provide and uses its trimmed stdout as the
bearer token, re-running it periodically to refresh. This lets you rely on
your own `az login` session and the **Cognitive Services OpenAI User** RBAC
role instead of managing a secret.

This is documented here as an **optional, untested-in-this-change**
alternative — the auth mechanism is validated for correctness against
Jarvis's source (`ModelProviderAuthInfo`), but was not exercised against
real Azure AI Foundry traffic in this sandbox.

Replace the `env_key` line in the `[model_providers.azure_foundry]` block
above with an `[model_providers.azure_foundry.auth]` sub-table (`auth` and
`env_key` are mutually exclusive — use one or the other, not both):

```toml
[model_providers.azure_foundry]
name = "Azure AI Foundry"
base_url = "https://useshellgendevaif.openai.azure.com/openai"
query_params = { api-version = "2025-04-01-preview" }
wire_api = "responses"

[model_providers.azure_foundry.auth]
command = "az"
args = ["account", "get-access-token", "--resource", "https://cognitiveservices.azure.com", "--query", "accessToken", "-o", "tsv"]
# Optional; shown here with sensible values for this use case.
# timeout_ms defaults to 5000, refresh_interval_ms defaults to 300000 (5 min).
timeout_ms = 10000
refresh_interval_ms = 1800000
```

The `--query accessToken -o tsv` flags matter: Jarvis uses the command's
entire trimmed stdout as the token, so the command must print *only* the
raw token — not the full JSON object `az account get-access-token` prints by
default. Grant yourself the **Cognitive Services OpenAI User** role on the
`useshellgendevaif` resource (`az role assignment create --role "Cognitive
Services OpenAI User" --assignee <you> --scope <resource-id>`) before this
will work; the owner's identity used while preparing this change did not yet
have that role.

## Known limitations (not implemented)

- **Claude models** (`claude-opus-4-8`, `claude-sonnet-5`) — these are served
  from the Foundry model catalog over a different, non-OpenAI-compatible wire
  protocol. Jarvis's provider mechanism (`model_providers.<id>`) only speaks
  the OpenAI Responses API, so these are not usable through `azure_foundry`
  (or any custom provider) as-is. Wiring them up would need a new,
  Claude-API-shaped client, which is out of scope here — flagging as a
  future-work item rather than blocking on it.
- **`text-embedding-3-small`** — an embeddings model, not applicable to the
  chat/agent provider this document configures.

## Smoke test (run this once you have a key)

```shell
export AZURE_AI_FOUNDRY_API_KEY="<your key>"
jarvis doctor
```

`doctor` loads config, resolves the `azure_foundry` provider, and confirms
the env-key auth is present — all without making a model request. Look for
`auth.credentials` and `config.load` reporting `ok`, with `model provider:
azure_foundry`.

Then try an actual request:

```shell
jarvis exec "say hi in exactly three words"
```

If this succeeds, you should see a banner with `model: gpt-5.6-sol` /
`provider: azure_foundry` followed by the model's reply. A 401/403 means the
key or `api-version` is wrong; a 404 means the deployment name, resource
name, or endpoint shape (see [Switching endpoint shapes](#switching-endpoint-shapes))
doesn't match your Foundry project.
