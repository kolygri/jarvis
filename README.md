> **This is a personal fork.** Jarvis is a rebrand of [openai/codex](https://github.com/openai/codex) (the open-source Codex CLI), maintained independently for personal use and wired up to use [Azure AI Foundry](https://ai.azure.com/)-hosted models by default instead of OpenAI's API — see [`docs/azure-foundry.md`](./docs/azure-foundry.md). It is **not affiliated with or endorsed by OpenAI**. All original OpenAI copyright/license notices are preserved unmodified (see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE)); only product-name branding has been changed. For the official, OpenAI-maintained tool, use the upstream repository instead.

<p align="center"><strong>Jarvis CLI</strong> is a coding agent, forked from OpenAI's Codex CLI, that runs locally on your computer.
<p align="center">
  <img src="https://github.com/kolygri/jarvis/blob/main/.github/jarvis-cli-splash.png" alt="Jarvis CLI splash" width="80%" />
</p>
</br>
This fork focuses on the CLI/TUI experience described below. The upstream IDE extension, desktop app, and cloud-based "Codex Web" agent are OpenAI products this fork does not build or publish; see the [upstream project](https://github.com/openai/codex) if you want those.</p>

---

## Quickstart

### Installing and running Jarvis CLI

This fork isn't published to `chatgpt.com`, npm, or Homebrew, so build it from source:

```shell
git clone https://github.com/kolygri/jarvis.git
cd jarvis/jarvis-rs
cargo build --release
# The binary is now at target/release/jarvis
```

See [**Installing & building**](./docs/install.md) for full toolchain setup (Rust, `just`, `cargo-nextest`, etc.) and other build options.

<details>
<summary>Once you publish your own GitHub Releases for this fork, you can also download prebuilt binaries from the <a href="https://github.com/kolygri/jarvis/releases/latest">latest release</a>.</summary>

Each GitHub Release contains many executables, but in practice, you likely want one of these:

- macOS
  - Apple Silicon/arm64: `jarvis-aarch64-apple-darwin.tar.gz`
  - x86_64 (older Mac hardware): `jarvis-x86_64-apple-darwin.tar.gz`
- Linux
  - x86_64: `jarvis-x86_64-unknown-linux-musl.tar.gz`
  - arm64: `jarvis-aarch64-unknown-linux-musl.tar.gz`

Each archive contains a single entry with the platform baked into the name (e.g., `jarvis-x86_64-unknown-linux-musl`), so you likely want to rename it to `jarvis` after extracting it.

The bundled `scripts/install/install.sh` / `install.ps1` installers also work standalone once release assets exist on `github.com/kolygri/jarvis/releases` — they default to GitHub Releases for this fork (set `JARVIS_INSTALLER_USE_RELEASES_OPENAI_COM=true` only if you specifically want to test against OpenAI's upstream `releases.openai.com/codex` channel instead).

</details>

### Model providers: Azure AI Foundry (default) or OpenAI

Jarvis ships with a ready-to-use **Azure AI Foundry** model provider — see [**Azure AI Foundry setup**](./docs/azure-foundry.md) for the one environment variable you need to set and how to switch between deployments.

You can still use Jarvis with the original OpenAI API/ChatGPT sign-in this fork inherited from Codex: run `jarvis` and select **Sign in with ChatGPT**, or use an OpenAI API key ([additional setup](https://developers.openai.com/codex/auth#sign-in-with-an-api-key)). [Learn more about what's included in your ChatGPT plan](https://help.openai.com/en/articles/11369540-codex-in-chatgpt).

## Docs

- [**Azure AI Foundry setup**](./docs/azure-foundry.md) — this fork's default model provider
- [**Upstream Codex Documentation**](https://developers.openai.com/codex) — most CLI behavior is unchanged from upstream; ignore any "Codex"-branded UI/product surfaces (desktop app, IDE extension, Codex Web) this fork doesn't ship
- [**Contributing**](./docs/contributing.md)
- [**Installing & building**](./docs/install.md)
- [**Open source fund**](./docs/open-source-fund.md)

This repository is licensed under the [Apache-2.0 License](LICENSE). It is a derivative fork of [openai/codex](https://github.com/openai/codex); see [`NOTICE`](NOTICE) for upstream attribution.
