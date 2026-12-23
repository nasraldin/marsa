# 02 Architecture overview

This is the Apple silicon runtime. [Host matrix](14-future-platforms.md) separates the Windows and Linux designs from shipping code. [Runtime checks](reference/runtime-qualification.md) link the implementation and verification steps.

## Container and machine ownership

[Decision D-042](15-decisions.md#d-042-finish-container-management-before-independent-vm-hosting) keeps the product focused on containers. Desktop, CLI and MCP issue engine operations through the client. Only the daemon coordinates the local container environment. A native Linux backend can supply the same Docker operations without implementing a fake virtual machine.

| Resource | Current owner | Boundary for later work |
|---|---|---|
| Managed containers, Compose projects and volumes | Docker Engine inside the managed guest | Resolve by endpoint and resource ID. Revalidate destructive operations against live state |
| Shared Linux guest | Local engine supervisor | Only its attached clients and workloads participate in idle stop. Never infer ownership from a display name |
| External Docker endpoint | Its administrator | Never include its storage, services or VM in local shutdown, recovery or reset |
| Independent user VM | Deferred | Separate service API, machine ID, image directory, grants and lifecycle. No shared reset transaction or container idle timer |

**Future design.** Share backend capabilities, scheduling and host resource accounting where useful. Keep the VM catalog out of Docker inventory. A user VM running Docker may later be selected through an explicit context. Disconnecting that context must leave the VM running. Test with two identically named workloads on different endpoints and a user VM that remains active through container shutdown. There is no independent VM service in this release.

**Before revisiting hosting**, qualify container and Compose lifecycles, builds, logs and exec, networking, mounts, restart recovery, and the [long-running workload](reference/runtime-qualification.md#resource-accounting) on supported hosts. Record outstanding issues per backend.

The desktop derives view rows from immutable client inventory maps. A projection belongs to one selected environment and cannot authorize a Docker operation. [D-043](15-decisions.md#d-043-scope-desktop-work-to-the-current-inventory) describes the proposed performance checks. The opt-in native fixture injects data at the client boundary. The [packaged exercise](../tests/bench/README.md) goes through the normal daemon, guest and socket paths.

## 1. System context

Who and what talks to Marsa.

```mermaid
flowchart LR
    dev["Developer"]
    agent["AI coding agent"]
    ide["IDEs, Testcontainers,<br/>Dev Containers, CI scripts"]
    reg["Container registries"]
    upd["Marsa update server"]

    subgraph marsa["Marsa on the Mac"]
        gui["Marsa GUI"]
        cli["marsa CLI"]
        dcli["docker CLI + Compose + Buildx"]
        mcp["MCP server"]
        d["marsad host daemon"]
        vm["Linux VM with Docker engine"]
    end

    dev --> gui
    dev --> cli
    dev --> dcli
    agent --> mcp
    ide -->|Docker socket| d
    gui --> d
    cli --> d
    dcli -->|Docker socket| d
    mcp --> d
    d --> vm
    vm -->|pull and push| reg
    d -.->|planned signed updates| upd
```

## 2. Layered architecture

This is the diagram from the planning whiteboard, narrowed to the macOS release. Colours follow the whiteboard: blue is new code, green is reused upstream, yellow is the native OS layer.

```mermaid
flowchart TB
    subgraph clients["Clients"]
        gui["Marsa GUI (optional)<br/>GPUI + gpui-component, all Rust"]
        dcli["Marsa wrapper + upstream CLI<br/>Compose and Buildx plugins"]
        agents["Separate MCP process<br/>stdio from agent"]
        mcli["marsa CLI"]
    end

    daemon["Host daemon marsad: Rust, headless, tray icon<br/>Docker proxy · owner API · restricted AgentOps"]

    subgraph native["Native virtualization (macOS, Apple silicon)"]
        vz["Virtualization.framework<br/>virtiofs · vsock · NAT<br/>default backend"]
        krun["libkrun on Hypervisor.framework<br/>blocked experiment"]
    end

    subgraph guest["Linux guest (arm64)"]
        init["marsa-init + marsa-agent (Rust)"]
        engine["Docker engine, unmodified (Go)<br/>dockerd · containerd · runc · BuildKit"]
        os["Alpine-based minimal rootfs, read-only<br/>own minimal kernel · separate data disk"]
    end

    gui --> daemon
    dcli --> daemon
    agents --> daemon
    mcli --> daemon
    daemon --> vz
    daemon -.-> krun
    vz --> guest
    krun -.-> guest

    classDef newcode fill:#dbeafe,stroke:#1d4ed8,color:#0f172a
    classDef upstream fill:#dcfce7,stroke:#15803d,color:#0f172a
    classDef nativeos fill:#fef9c3,stroke:#a16207,color:#0f172a
    class gui,daemon,mcli,init newcode
    class dcli,engine,os upstream
    class vz,krun nativeos
```

## 3. Processes and channels

What actually runs on the machine, and how the pieces talk.

```mermaid
flowchart LR
    subgraph host["macOS host (user session, no root)"]
        gui["Marsa.app<br/>GUI process"]
        cli["marsa"]
        dcli["docker"]
        d["marsad"]
        fwd["port forwarder<br/>(inside marsad)"]
        sock[("~/.marsa/run/docker.sock")]
        api[("~/.marsa/run/marsad.sock")]
    end

    subgraph vm["Linux VM"]
        agent["marsa-agent"]
        dockerd["dockerd"]
        ctr["containers"]
    end

    mcp["marsa-mcp"] -->|delegated RPC| restricted[("~/.marsa/run/agent.sock")]
    restricted --- d
    gui -->|typed API| api
    cli -->|typed API| api
    api --- d
    gui -->|Docker via marsa-client| sock
    dcli -->|Docker Engine API| sock
    sock --- d
    d ==>|vsock 5000 control| agent
    d ==>|vsock 5001| agent
    agent -->|guest Unix socket| dockerd
    d -.->|virtiofs: shared folders| ctr
    fwd -->|TCP and UDP| ctr
    dockerd --> ctr
```

| Channel | Transport | Carries |
|---|---|---|
| Typed API | Owner Unix socket, gRPC | VM lifecycle, settings, sharing, diagnostics, events and owner approval decisions |
| AgentOps | Separate private Unix socket, gRPC, delegated capability | Scoped agent reads. Mutation providers must bind the operation to the identity reviewed by the owner. |
| Docker socket | Unix socket, HTTP | The standard Docker Engine API, proxied byte-for-byte to dockerd |
| Control | vsock | Time sync, port events, mounts, certificates, shutdown, stats |
| Docker API stream | vsock | The proxied Docker Engine API |
| Shared folders | virtiofs | Bind-mounted host directories |
| Published ports | TCP and UDP | Traffic from `localhost` on the Mac to containers |

## 4. Key flow: `docker run -p 8080:80 -v ~/app:/app nginx`

```mermaid
sequenceDiagram
    autonumber
    participant U as docker CLI
    participant D as marsad
    participant A as marsa-agent
    participant E as dockerd
    participant C as container

    U->>D: Connect to private Docker socket
    D->>D: Check peer and acquire activity lease
    opt Engine stopped
        D->>A: Boot once and negotiate control
        D->>E: Check /_ping via guest bridge
    end
    U->>D: Create with resolved bind and port configuration
    D->>E: Relay over the guest bridge
    E->>A: Authorize explicit bind sources
    A->>D: Check mounted shares and policy
    D-->>A: Allow or deny
    A-->>E: Authorization result
    alt Allowed and image available
        E-->>U: 201 Created with ID via proxy
        U->>D: POST /containers/{id}/start
        D->>E: Relay start
        E->>C: Start workload
        E-->>U: 204 via proxy on successful start
        A-->>D: Report published ports asynchronously
    else Denied
        E-->>U: Engine error via proxy
    end
```

This example assumes a pre-pulled image and a mounted, approved directory. The CLI can also negotiate the API, pull an image and attach. A successful create does not start a container. A start response alone does not prove host port reachability. Test the listener separately. [Engine API](https://docs.docker.com/reference/api/engine/version/v1.57/) · [Bind policy](07-file-sharing-and-storage.md) · [Networking](06-networking.md).

## 5. Component map

| Component | Language | Runs on | Doc |
|---|---|---|---|
| `marsad` | Rust | Host | [03](03-host-daemon.md) |
| VM backends (`vz`, experimental `krun`) | Rust, with a thin Apple bridge | Host | [04](04-virtualization-macos.md) |
| Guest image (kernel, rootfs) | Build scripts | Guest | [05](05-guest-image.md) |
| `marsa-init`, `marsa-agent` | Rust | Guest | [05](05-guest-image.md) |
| Networking and port forwarder | Rust | Host and guest | [06](06-networking.md) |
| File sharing and data disk | Rust | Host and guest | [07](07-file-sharing-and-storage.md) |
| Marsa GUI | Rust (GPUI) | Host | [08](08-gui.md) |
| `marsa` CLI and Docker compatibility | Rust, bundled upstream binaries | Host | [09](09-cli-and-docker-compat.md) |
| MCP server | Rust | Host | [10](10-mcp-server.md) |
| Docker engine | Go, upstream | Guest | [05](05-guest-image.md) |

## 6. Repository layout

One Cargo workspace. The tree below groups responsibilities. See [Cargo.toml](../Cargo.toml) for actual members.

```text
marsa/
├── AGENTS.md
├── README.md
├── Cargo.toml                  # workspace
├── crates/
│   ├── marsa-core/             # shared types, config, errors, paths
│   ├── marsa-proto/            # protobuf: host API and guest control protocol
│   ├── marsa-vm/               # Hypervisor trait and VM model
│   ├── marsa-vm-vz/            # Virtualization.framework backend
│   ├── marsa-vm-krun/          # reserved for blocked libkrun work
│   ├── marsa-net/              # port forwarder, DNS, network modes
│   ├── marsa-share/            # shared-folder allowlist, virtiofs mapping
│   ├── marsa-dockerproxy/      # Docker socket proxy and policy hooks
│   ├── marsad/                 # host daemon binary
│   ├── marsa-l10n/             # shared Fluent catalogs and typed message keys
│   ├── marsa-client/           # typed API client used by GUI, CLI, MCP
│   ├── marsa-cli/              # `marsa` binary
│   ├── marsa-mcp/              # MCP server
│   ├── marsa-ui/               # design tokens, direction, i18n, components
│   ├── marsa-gui/              # GUI binary
│   ├── marsa-agent/            # guest agent (linux/arm64, musl)
│   └── marsa-init/             # guest init (linux/arm64, musl)
├── guest/
│   ├── kernel/                 # kernel config and build
│   ├── rootfs/                 # Alpine-based rootfs recipe
│   └── image/                  # disk image assembly
├── packaging/
│   └── macos/                  # app bundle, entitlements, signing, notarization
├── locales/                    # en-US and ar translation files
├── xtask/                      # build, package and release automation
├── tests/                      # integration, conformance, benchmarks
└── docs/
```

## 7. Crate dependencies

```mermaid
flowchart TD
    core["marsa-core"]
    proto["marsa-proto"]
    vm["marsa-vm"]
    vz["marsa-vm-vz"]
    krun["marsa-vm-krun"]
    net["marsa-net"]
    share["marsa-share"]
    dproxy["marsa-dockerproxy"]
    d["marsad"]
    l10n["marsa-l10n"]
    client["marsa-client"]
    cli["marsa-cli"]
    mcp["marsa-mcp"]
    ui["marsa-ui"]
    gui["marsa-gui"]
    agent["marsa-agent"]
    init["marsa-init"]

    proto --> core
    vm --> core
    vz --> vm
    vz --> core
    vz --> proto
    krun --> vm
    net --> core
    share --> core
    dproxy --> core
    d --> vm
    d --> vz
    d --> krun
    d --> net
    d --> share
    d --> dproxy
    d --> proto
    d --> core
    d --> l10n
    client --> proto
    client --> l10n
    cli --> client
    mcp --> client
    gui --> client
    gui --> ui
    ui --> core
    ui --> l10n
    agent --> proto
    agent --> core
    init --> core
```

Rules the dependency graph enforces:

- The CLI and MCP server depend only on `marsa-client` among workspace crates. The GUI also uses `marsa-ui`. All three access the daemon through the client.
- Guest crates (`marsa-agent`, `marsa-init`) never depend on host-only crates.
- `marsa-vm` defines the trait. Backends depend on it, never the reverse.

## 8. Technology choices

| Area | Choice | Status |
|---|---|---|
| Host language | Rust | Decided |
| Engine | Upstream Docker engine, unmodified | Decided |
| GUI framework | GPUI with gpui-component | Decided in [D-023](15-decisions.md#d-023-choose-gpui-for-the-desktop) |
| Hypervisor (macOS) | Virtualization.framework (libkrun blocked by isolation gate) | Decided |
| Guest base | Alpine Linux | Decided |
| Host API | gRPC over Unix sockets (tonic, prost) | Implemented |
| Guest control protocol | Protobuf messages over vsock | Implemented |
| Async runtime | Tokio | Implemented |
| Docker overview | Bounded HTTP over the running guest bridge | [Implementation](../crates/marsad/src/guest_control/docker_http.rs) |
| Translations | Fluent, for Arabic plural rules | See [verified findings](16-risks-and-open-questions.md#verified-findings) |
