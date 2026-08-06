# Containerized Development

We provide two container paths:

- `devcontainer.json` keeps the existing Jarvis contributor setup for working on this repository.
- `devcontainer.secure.json` adds a customer-oriented profile with stricter outbound network controls.

## Jarvis contributor profile

Use `devcontainer.json` when you are developing Jarvis itself. This is the same lightweight arm64 container that already exists in the repo.

## Secure customer profile

Use `devcontainer.secure.json` when you want a stricter runtime profile for running Jarvis inside a project container:

- installs the Jarvis CLI plus common build tools
- installs bubblewrap in setuid mode for Jarvis's Linux sandbox
- disables Docker's outer seccomp and AppArmor profiles so bubblewrap can construct Jarvis's inner sandbox
- enables firewall startup with an allowlist-driven outbound policy
- blocks IPv6 by default so the allowlist cannot be bypassed over AAAA routes
- requires `NET_ADMIN` and `NET_RAW` so the firewall can be installed at startup

This profile keeps the stricter networking isolated to the customer path instead of changing the default Jarvis contributor container.

Start it from the CLI with:

```bash
devcontainer up --workspace-folder . --config .devcontainer/devcontainer.secure.json
```

In VS Code, choose **Dev Containers: Open Folder in Container...** and select `.devcontainer/devcontainer.secure.json`.

## Docker

To build the contributor image locally for x64 and then run it with the repo mounted under `/workspace`:

```shell
JARVIS_DOCKER_IMAGE_NAME=jarvis-linux-dev
docker build --platform=linux/amd64 -t "$JARVIS_DOCKER_IMAGE_NAME" ./.devcontainer
docker run --platform=linux/amd64 --rm -it -e CARGO_TARGET_DIR=/workspace/jarvis-rs/target-amd64 -v "$PWD":/workspace -w /workspace/jarvis-rs "$JARVIS_DOCKER_IMAGE_NAME"
```

Note that `/workspace/target` will contain the binaries built for your host platform, so we include `-e CARGO_TARGET_DIR=/workspace/jarvis-rs/target-amd64` in the `docker run` command so that the binaries built inside your container are written to a separate directory.

For arm64, specify `--platform=linux/arm64` instead for both `docker build` and `docker run`.

Currently, the contributor `Dockerfile` works for both x64 and arm64 Linux, though you need to run `rustup target add x86_64-unknown-linux-musl` yourself to install the musl toolchain for x64.

The secure profile's capability, seccomp, and AppArmor options are required when you want Jarvis's bubblewrap sandbox to run inside Docker as the non-root devcontainer user. Without them, Docker's default runtime profile can block bubblewrap's namespace setup before Jarvis's own seccomp filter is installed. This keeps the Docker relaxation explicit in the profile that is meant to run Jarvis inside a project container, while the default contributor profile stays lightweight.
