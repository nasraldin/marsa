# 01 Vision and scope

## Problem

Marsa aims to reduce idle footprint, start latency and shared-folder overhead while retaining Docker compatibility. Compare equivalent workloads on the same hardware using [the benchmark method](13-testing-and-benchmarks.md). See the [Apple silicon measurements and limits](spikes/M4-29-apple-silicon.md) before comparing results with targets.

The Linux guest runs the upstream engine. The host ships client tools including Compose and Buildx. No Docker Desktop installation is required.

## Vision

A container desktop that starts in seconds, idles near zero, feels native, speaks Arabic as well as it speaks English, and can be driven safely by AI coding agents.

## Principles

| Principle | What it means in practice |
|---|---|
| Reuse the engine, never fork it | The Docker engine binaries run unmodified. Marsa tracks upstream releases. |
| The GUI is optional | The daemon runs headless. Closing the window does not request engine shutdown. VM lifetime depends on active clients, workloads and idle policy. |
| One Rust daemon | All host logic lives in `marsad`. The GUI, CLI and MCP server are clients of the same typed API. |
| Host integration | Apple silicon uses VZ and supports translated amd64 Linux programs. Windows and native Linux follow their own [runtime designs](14-future-platforms.md). |
| Modern platforms only | No legacy OS versions, no Intel Macs. |
| Bilingual desktop | The desktop supports English (US) and Modern Standard Arabic with mirrored layouts. The command-line interface uses English. |
| Secure by default | Least privilege, explicit folder sharing, signed updates, and permission tiers for agents. |
| Correct and complete | No demo-quality features. Each feature ships in every language and theme variant, with tests. |

## Scope of version 1

**Decided.** Version 1 is macOS on Apple silicon, open source.

### In scope

- Run and build native linux/arm64 and translated linux/amd64 containers on Apple silicon (D-039). Use Docker CLI, Compose and Buildx to manage workloads.
- A Docker-compatible socket so IDEs, Testcontainers and Dev Containers work unchanged.
- `marsad`, the `marsa` CLI, the Marsa GUI and the MCP server.
- GUI features listed under "Must have" in [08 GUI](08-gui.md#feature-priorities).
- English (US) and Arabic (MSA), left-to-right and right-to-left, light and dark themes.
- Signed and notarized distribution with signed auto-update.

### Out of scope for version 1

| Item | Status |
|---|---|
| Windows and Linux hosts | Planned after version 1. See [14 Future platforms](14-future-platforms.md). |
| Intel Macs | **Decided:** not supported. |
| Kubernetes | **Decided:** later. |
| AI assistant inside the GUI | Later. The MCP server is in version 1; the in-app assistant is not. |
| Vulnerability scanning, volume backup, local domains with HTTPS, dev containers UI, extensions | Later. |
| Windows containers | Not planned. |
| Independent VM hosting | Deferred until container management is qualified under [D-042](15-decisions.md#d-042-finish-container-management-before-independent-vm-hosting). |

## Target platform

| Item | Value | Status |
|---|---|---|
| Hardware | Apple silicon (arm64) | Decided |
| Minimum macOS | macOS 27 | Decided in [Q-02](16-risks-and-open-questions.md#resolved-platform-and-runner-questions). |
| Container architecture | linux/arm64 and linux/amd64 | Decided |

## Success measures

These are the targets the benchmarks in [13 Testing and benchmarks](13-testing-and-benchmarks.md) must report against. The numbers are goals set during planning, not measurements.

| Measure | Target | Status |
|---|---|---|
| Cold start to first container running | Under 3 seconds | Proposed |
| GUI idle memory | Under 100 MB | Proposed |
| Daemon idle memory, VM stopped | Under 30 MB | Proposed |
| VM idle memory, no containers | Under 400 MB, and returned to the host after load | Proposed |
| Bind-mount file read throughput | Within 2x of native APFS | Proposed |
| GUI window closed | Zero GUI processes | Decided |

## Users

- Developers on Apple silicon Macs who run containers daily and find Docker Desktop heavy.
- Arabic-speaking developers and teams who want a fully Arabic tool.
- Teams using AI coding agents that need controlled access to containers.

## Licence and trademark

- **Decided:** Marsa is open source.
- **Decided:** [MIT](15-decisions.md#d-022-licence-marsa-under-mit) for Marsa. Preserve each upstream component’s licence and notices.
- Marsa may describe itself as "Docker-compatible". It must not use "Docker" in its name, logo or binary names beyond what compatibility requires (for example the bundled upstream `docker` CLI). This is not legal advice; have it reviewed.
