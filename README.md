<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo/bilingual-dark.svg">
    <img src="assets/brand/logo/bilingual-light.svg" alt="Marsa · مرسى" width="248">
  </picture>
</h1>

<p align="center">
  <a href="docs/user/README.md">User guide</a> · <a href="docs/user/ar/README.md">دليل الاستخدام</a> · <a href="docs/reference/brand.md">Brand assets</a>
</p>

Marsa (Arabic: مرسى, "harbour") is a fast, lightweight, open-source desktop app for running Docker containers. It replaces the heavy parts of Docker Desktop (the Electron GUI and the general-purpose VM stack) and keeps the open-source Docker engine unmodified.

**Status:** [Beta 1](https://github.com/nasraldin/marsa/releases/tag/v0.1.0-beta.1) is available for Apple silicon. The [implementation plan](docs/plan/README.md) tracks the remaining compatibility, desktop, security and release gates.

## What Marsa is

- The unmodified Docker engine (dockerd, containerd, runc, BuildKit, Compose) running in a minimal Linux VM.
- A small Rust host daemon (`marsad`) that owns the VM, networking, file sharing and the Docker socket.
- A native, GPU-rendered GUI built with GPUI, in English (US) and Arabic (Modern Standard), with full left-to-right and right-to-left layouts and light and dark themes.
- A CLI (`marsa`) and an MCP server so AI coding agents can drive containers safely.

## First release target

| Item | Decision |
|---|---|
| Platform | macOS on Apple silicon only |
| Container images | Native linux/arm64 and translated linux/amd64 (M4-14 qualification in progress) |
| Hypervisor | Apple Virtualization.framework (libkrun evaluated as a second backend) |
| Guest | Alpine-based minimal root filesystem, read-only, with a separate data disk |
| GUI | GPUI with gpui-component and [Marsa’s design tokens](docs/08-gui.md#design-tokens) |
| Licence | [MIT](LICENSE) |

Windows (WSL2) and Linux (native engine) follow after the macOS release, on the same daemon.

## Documentation

Start with [docs/README.md](docs/README.md). It indexes the architecture, every component design, the decision records and the task-by-task implementation plan.

Read [AGENTS.md](AGENTS.md) before picking up a task. The [Manta identity guide](docs/reference/brand.md) covers the official artwork, accessible coral controls and reusable exports.

For a product logo, use the outlined [Marsa and مرسى wordmarks](assets/brand/status/wordmarks). The [engine status guide](assets/brand/status/README.md) shows how to keep the name fixed while the ray swims, rests or turns grey. [Preview all four language and theme combinations](assets/brand/proofs/status.gif).

See the [contribution guide](CONTRIBUTING.md), [Code of Conduct](CODE_OF_CONDUCT.md), and [security policy](SECURITY.md).

## Naming

| Thing | Name |
|---|---|
| Product | Marsa |
| GUI app | `Marsa.app` |
| Host daemon | `marsad` |
| CLI | `marsa` |
| Guest init | `marsa-init` |
| Guest agent | `marsa-agent` |

Marsa is Docker-compatible. It is not affiliated with Docker, Inc., and "Docker" is a trademark of Docker, Inc.
