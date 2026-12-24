# 09 CLI and Docker compatibility

Two command-line surfaces exist. The bundled `docker` command selects the local platform when needed and delegates to the unmodified upstream CLI. Compose and Buildx run on the host. The `marsa` CLI manages Marsa itself.

## Compatibility goal

Marsa targets Docker Engine compatibility for native linux/arm64 and translated linux/amd64 workloads on Apple silicon. Planning named this as a make-or-break item: if IDEs, Testcontainers and Dev Containers do not work on day one, people uninstall.

## How clients find the engine

```mermaid
flowchart TB
    subgraph clients["Clients"]
        dcli["docker CLI"]
        sdk["SDKs and tools<br/>Testcontainers, IDEs, Dev Containers"]
        legacy["Tools hard-coded to<br/>/var/run/docker.sock"]
    end

    ctx["Docker context 'marsa'<br/>(registered on request)"]
    env["DOCKER_HOST<br/>(optional, via marsa env)"]
    link["/var/run/docker.sock symlink<br/>(opt-in, needs admin once)"]
    sock[("~/.marsa/run/docker.sock")]
    d["marsad"]

    dcli --> ctx --> sock
    sdk --> ctx
    sdk --> env --> sock
    legacy --> link --> sock
    sock --> d
```

| Mechanism | Default | Notes |
|---|---|---|
| Docker context `marsa` | Registered on request | Use `docker --context marsa` for one command or explicitly run `docker context use marsa` to change your current context |
| `DOCKER_HOST` | Set by the caller | Use `unix://$HOME/.marsa/run/docker.sock` with clients that take an endpoint. The host API supplies the exact value for `marsa env` |
| `/var/run/docker.sock` | Off | Use Settings → Environments → Edit Marsa → General to install or remove the optional link. [D-036](15-decisions.md#d-036-offer-the-optional-docker-socket-link-in-settings) |

Marsa asks for macOS administrator approval for each change, using the system [Standard Additions command](https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_cmds.html). Installation requires the owner-only Marsa socket. Removal checks that the existing link targets that same user socket, including while the engine is stopped. A different engine's entry stays in place.

### Client discovery

Docker CLI 29.10.0 accepts `--context marsa` and `DOCKER_CONTEXT=marsa`. In Docker CLI, `DOCKER_CONTEXT` takes precedence over the `DOCKER_HOST` environment variable and the saved current context. Use one selector in a given tool environment. [Docker CLI reference](https://docs.docker.com/reference/cli/docker/).

| Client checked | How to target Marsa |
|---|---|
| Docker CLI and Compose plugin | Run `docker --context marsa …` or `docker --context marsa compose …`. [Docker CLI reference](https://docs.docker.com/reference/cli/docker/), [Compose reference](https://docs.docker.com/reference/cli/docker/compose/) |
| Buildx | The default builder follows the Docker context. Explicitly selected builders can use another backend. [Docker builders](https://docs.docker.com/build/builders/) |
| VS Code Dev Containers | Set `containers.environment.DOCKER_CONTEXT` to `marsa` with the Container Tools extension. Dev Containers uses the current context without Container Tools. [VS Code Dev Containers](https://code.visualstudio.com/remote/advancedcontainers/develop-remote-host#_connect-using-docker-contexts) |
| JetBrains Docker integration | Set the Engine API URL to the Marsa `unix://` endpoint in the Docker connection settings. [JetBrains Docker connection settings](https://www.jetbrains.com/help/idea/settings-docker.html) |
| Testcontainers for Java 2.0.5 | Set `DOCKER_HOST` to the Marsa endpoint. The environment strategy reads the host directly. [Java provider source](https://github.com/testcontainers/testcontainers-java/blob/2.0.5/core/src/main/java/org/testcontainers/dockerclient/EnvironmentAndSystemPropertyClientProviderStrategy.java) |
| Testcontainers for Node.js 12.2.2 | Set `DOCKER_HOST` to the Marsa endpoint. The runtime configuration reads the host directly. [Node.js configuration source](https://github.com/testcontainers/testcontainers-node/blob/v12.2.2/packages/testcontainers/src/container-runtime/strategies/utils/config.ts) |
| Testcontainers for Go 0.45.0 | Set `DOCKER_HOST` to the Marsa endpoint. Its context-based lookup uses a Go context value. [Go host discovery source](https://github.com/testcontainers/testcontainers-go/blob/v0.45.0/internal/core/docker_host.go) |
| Testcontainers for Python 4.15.0 | Select the Marsa context or set `DOCKER_HOST` explicitly. The library checks `DOCKER_HOST` before looking up the Docker CLI context. [Python host discovery source](https://github.com/testcontainers/testcontainers-python/blob/testcontainers-v4.15.0/src/testcontainers/core/docker_client.py#L483-L508) |

For a tool that only reads the Docker host, set it in that tool's environment.

```sh
export DOCKER_HOST="unix://$HOME/.marsa/run/docker.sock"
```

The daemon's authenticated `DockerDiscovery.GetEndpoint` call returns the exact socket path, `DOCKER_HOST` value, and context name. `EnsureContext` runs the verified bundled CLI against a private staging directory, then installs only its generated `marsa` metadata. The complete context directory is published in one exclusive rename. It uses the absolute `DOCKER_CONFIG` configured for the daemon or the daemon's `$HOME/.docker`. It preserves existing selection and stops if the name is occupied by another configuration. [Pinned metadata layout](https://github.com/docker/cli/blob/v29.10.0/cli/context/store/metadatastore.go).

## Bundled upstream binaries

| Binary | Source | Location |
|---|---|---|
| `docker` | Marsa command with automatic local platform selection | `Marsa.app/Contents/Resources/bin` |
| `docker-upstream` | Stock Docker CLI, darwin/arm64 | `Marsa.app/Contents/Resources/bin` |
| `docker-compose` | Compose CLI plugin | `Marsa.app/Contents/Resources/bin/cli-plugins` |
| `docker-buildx` | Buildx plugin | Same `cli-plugins` directory |
| `docker-credential-osxkeychain` | docker-credential-helpers | Same `bin` directory |

M4-03 verified the stable macOS ARM64 assets current on 2026-11-22. The Docker CLI
archive contains `bin/docker`. Compose, Buildx and the Keychain helper are
standalone Mach-O executables. The [version pins](../packaging/upstream-versions.toml)
record the SHA-256 published for each download.

| Binary | Verified release | Published checksum |
|---|---|---|
| Docker CLI | 29.10.2 | [Docker static download](https://download.docker.com/mac/static/stable/aarch64/docker-cli_29.10.2.tgz.sha256) |
| Compose | 5.8.1 | [Compose release checksum](https://github.com/docker/compose/releases/download/v5.8.1/docker-compose-darwin-aarch64.sha256) |
| Buildx | 0.39.1 | [Buildx macOS checksum list](https://github.com/docker/buildx/releases/download/v0.39.1/checksums-signed.txt) |
| Keychain helper | 0.9.14 | [Keychain helper checksum list](https://github.com/docker/docker-credential-helpers/releases/download/v0.9.14/checksums.txt) |

From the repository root, run `cargo xtask fetch-upstream` with `curl` and
`tar` available. Use the printed staging directory under `target/upstream/`.
Bundle assembly verifies the CLI checksum and installs it as `docker-upstream` alongside Marsa’s `docker` command. Use
`upstream-sbom-input.json` as input for the release SBOM. The component hashes
describe the staged binaries before app signing. The distribution hashes
describe the original upstream downloads, including the Docker CLI archive.
The build publishes the staging directory only after all downloads match
their pins. A different pin file produces a different staging path.

For native version checks on an Apple silicon Mac, set `staged` to the printed
directory and point the Docker CLI at the staged plugins for the test:

```sh
config="$(mktemp -d)"
printf '{"cliPluginsExtraDirs":["%s/bin/cli-plugins"]}\n' "$staged" > "$config/config.json"
"$staged/bin/docker" --version
"$staged/bin/docker" --config "$config" compose version
"$staged/bin/docker" --config "$config" buildx version
"$staged/bin/docker-credential-osxkeychain" version
rm "$config/config.json"
rmdir "$config"
```

To verify context registration with the staged CLI, run the signed fixture. It uses a temporary home and Docker configuration.

```sh
MARSA_TEST_DOCKER_CLI="$staged/bin/docker" cargo test --locked -p marsad \
  --test lifecycle pinned_cli_sees_the_context_and_retains_user_selection -- --ignored
```

The staged executables retain their upstream bytes until app signing.
Docker CLI 29.10.0 discovers plugins through its Docker config directory or
`cliPluginsExtraDirs`, as shown in its [plugin manager source](https://github.com/docker/cli/blob/v29.10.0/cli-plugins/manager/manager.go#L35-L56).

- Marsa offers to link them into a directory on `PATH` (**Proposed:** `~/.marsa/bin`, added to the shell profile on request, or `/usr/local/bin` with an administrator prompt).
- If the user already has a `docker` CLI, Marsa does not replace it; it only adds the context.

### Local build platform inference

For a local directory build on the Marsa engine, the bundled command checks the selected Dockerfile stage and its dependencies through `FROM`, `COPY --from`, and `RUN --mount=from`. It resolves ordinary global `ARG` defaults and overrides and skips the contents of standard heredocs. Explicit per-stage platforms keep their Dockerfile meaning. For custom Dockerfile frontends, alternate escape directives, complex shell substitutions, named build contexts, or a non-local builder, pass `--platform linux/amd64` when the build requires an amd64 target. Docker receives the original build instructions and input streams in every case.

## Coexistence with Docker Desktop and others

- Marsa never edits another tool's files or socket.
- The `marsa` context sits alongside `desktop-linux`, `orbstack`, `colima` and others; the user switches with `docker context use`.
- **Import (should-have):** copy images and volumes from another running engine through the Docker API (`save` and `load`, volume copy through a helper container).

The [disposable VZ exercise](../tests/bench/README.md) pins the upstream CLI and plugins, sets both host and configuration explicitly, and verifies the server version and architecture. It checks Buildx load, Compose service DNS and host loopback publication separately. See the [results](spikes/M4-29-apple-silicon.md) for the exercised subset of the compatibility checklist.

## Compatibility checklist

These are qualification targets. Check current evidence before claiming coverage in the conformance suite ([13](13-testing-and-benchmarks.md)).

| Area | Must work |
|---|---|
| Architecture | Native arm64 and translated amd64 builds and containers. Multi-platform images prefer arm64. |
| Core | `run`, `exec`, `attach`, `logs -f`, `cp`, `stats`, `events`, `inspect` |
| Build | `docker build`, `docker buildx build`, cache mounts, secrets, SSH forwarding |
| Compose | `up`, `down`, `logs`, `watch`, profiles, healthchecks, depends_on |
| Networking | Published TCP and UDP ports on `localhost`, `host.docker.internal`, user-defined networks |
| Storage | Bind mounts of shared folders, named volumes, tmpfs |
| Tools | Testcontainers (Java, Node, Go, Python), VS Code Dev Containers, JetBrains Docker integration |
| Auth | `docker login` with credentials stored in the macOS keychain |
| Streams | Interactive TTY, terminal resize, signals |

### Known and intended differences

| Difference | Reason |
|---|---|
| Bind mounts outside the shared-folder allowlist are refused with instructions | Security decision |
| Ports published on `0.0.0.0` bind to loopback unless LAN access is enabled | [D-038](15-decisions.md#d-038-bind-published-ports-to-loopback-by-default) |

Each difference is documented for users and returned as an explicit error, never a silent failure.

## SSH agent forwarding

For Docker builds, pass `docker build --ssh default` with `SSH_AUTH_SOCK` pointing to the intended host agent. A Dockerfile step requests access using `RUN --mount=type=ssh,required=true`. Buildx forwards agent requests through that build's session and BuildKit supplies the step's socket. The private key stays with the host agent. [Build secrets documentation](https://docs.docker.com/build/building/secrets/#ssh-mounts) · [Pinned BuildKit provider](https://github.com/moby/buildkit/blob/v0.35.0/session/sshforward/sshprovider/agentprovider.go).

Runtime forwarding is planned for developers who need Git or SSH inside a running container. Today those containers have no host-agent access. The planned Docker CLI and Compose workflow uses an explicit socket mount and `SSH_AUTH_SOCK`, with a separate Marsa grant the user can revoke. Build permission applies only to its build session. [D-040](15-decisions.md#d-040-ship-build-time-ssh-and-plan-user-controlled-runtime-forwarding) · [SSH agent access](11-security.md#ssh-agent-access)

Qualify build SSH forwarding on Apple silicon with the [signed VM test fixture](03-host-daemon.md#docker-socket-proxy). The test downloads checksum-pinned Alpine packages on the Mac, installs them without guest egress, and serves a disposable Git repository on the VM's loopback. Only the test public key is sent to that server. A separate macOS agent holds the fixture private key.

```sh
MACOSX_DEPLOYMENT_TARGET=27.0 cargo test --locked -p marsad \
  --test packaged_runtime packaged_buildkit_ssh_session -- --ignored --nocapture
```

## The `marsa` CLI

A thin client of the typed API. It never talks to the VM directly. CLI help,
messages and prompts are in English under every locale.

```text
marsa status                    Engine and VM state, versions, resource use
marsa start | stop | restart    Control the engine VM
marsa env                       Print DOCKER_HOST export for the current shell
marsa config get|set|list       Read and change settings
marsa share list|add|remove     Manage the shared-folder allowlist
marsa share approvals           Review current Docker bind requests
marsa share resolve ID DECISION Answer a request with once, always, or deny
marsa disk usage                Show data-disk usage
marsa disk cleanup [--dry-run]  Preview and run cleanup, then reclaim space
marsa disk reclaim              Return freed space to macOS
marsa network status            Show active networking and observed addresses
marsa network mode [MODE]       Show or save the mode for the next start
marsa network apply [--yes]     Preview staged networking or approve activation
marsa logs [--follow]           Daemon and guest logs
marsa diagnose                  Collect a diagnostics bundle
marsa update check|apply        Updates
marsa mcp --client-id ID --project /absolute/project   Run the MCP server on stdio
marsa agents list|approve|deny|revoke   Agent permissions
marsa reset [--factory]         Reset settings or wipe the data disk (typed confirmation)
marsa version                   Versions of every component
marsa completion <shell>        Shell completions
```

CLI rules:

- Management commands support `--json` for scripts with a stable schema. `marsa mcp` reserves standard output for MCP messages and rejects `--json`.
- [Exit codes and JSON response shapes](reference/cli-exit-codes.md) are stable.
- CLI output uses English in human-readable and JSON modes.
- Destructive commands require an explicit flag or a typed confirmation, and never run destructively when stdin is not a terminal unless `--yes` is given.
- `marsa` starts `marsad` if it is not running.

Run `eval "$(marsa env)"` in a POSIX-compatible shell to export the per-user
Docker socket for the current shell. `marsa env --json` returns the same
address in the `docker_host` field. An existing `DOCKER_CONTEXT` setting
continues to take precedence in the Docker client.

`marsa start` shows progress on standard error and returns when the engine
is ready. `marsa status --json` shows engine state, the installed component
versions and the latest resource observation from the guest. `marsa logs`
shows a bounded tail of classified daemon, guest console and engine records.
Use `--follow` to continue receiving new records.

Run `marsa network mode` to read the configured policy and active
attachment. Pass `auto`, `nat`, or `userspace` to save a policy for the next
ordinary start. A running guest keeps its existing attachment until that
start. The command reports a pending restart when the running guest was
launched under a different policy. With `auto`, the active attachment
can be user-space while the current policy is still automatic.

`marsa diagnose` creates a private local archive and prints its path. It
works with the engine stopped. Review the archive before sharing it.

At a terminal, `marsa reset` asks for `RESET SETTINGS` and
`marsa reset --factory` asks for `FACTORY RESET`. Use `--yes` for an
explicit non-interactive confirmation. [Factory reset](plan/M9-hardening.md#m9-18-recover-private-storage-with-confirmed-factory-reset) stops the guest, restores the default settings, clears grants and creates a fresh private data disk.

### Agent access from the terminal

Configure a trusted local MCP client to launch `marsa mcp --client-id ID --project /absolute/project`. The CLI runs the matching `marsa-mcp` installed beside it. The client ID and project path are launch settings. The daemon issues the restricted capability to the bridge at startup and keeps it out of the command arguments.

Run `marsa agents list` to see client registrations, active grants and pending requests. `marsa agents approve REQUEST` displays the queued operation, project, arguments with sensitive values redacted and affected resources. Enter `yes` to approve that request once. The same review applies with `--yes`. A request may expire while the prompt is open.

Use `marsa agents deny REQUEST` to deny a pending request. `marsa agents revoke GRANT` displays the grant and prompts before revocation. `marsa agents revoke GRANT --yes` is the explicit non-interactive form.
