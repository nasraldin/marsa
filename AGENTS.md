# AGENTS.md

Instructions for AI coding agents (and people) working in this repository. Read this file fully before changing anything.

## What this project is

Marsa is a fast, open-source, Docker-compatible container desktop for macOS on Apple silicon. The design is in [`docs/`](docs/README.md). The work is broken into tasks in [`docs/plan/`](docs/plan/README.md).

## Product identity

The owner approved **Manta** as the primary Marsa (مرسى) mark in [D-041](docs/15-decisions.md#d-041-adopt-the-manta-identity). This applies to the app, its local environment, documentation and distribution. Read the [brand guide](docs/reference/brand.md) before changing any of them.

- Use [the vector source](assets/brand/manta.svg) and [supplied logos](assets/brand/logo). The old Figma designs are rejected. Do not read, import or use them for implementation, comparison or visual acceptance. Use the approved brand, native workflows and current code. Historical screenshots document prior behaviour only.
- Use the supplied [outlined wordmarks](assets/brand/status/wordmarks) whenever the name forms part of the logo. Never recreate **Marsa** or **مرسى** with a UI font. Choose the language and background, keep both drawings upright, and preserve the spacing. Keep ordinary copy, accessible names and editable environment names as text.
- For local engine status follow the [desktop and web integration guide](assets/brand/status/README.md). Only the ray changes. Use animated WebP when running and motion is allowed, static colour for reduced motion and static grey when stopped. Keep the name fixed and the localized state visible. Never apply greyscale to the whole logo.
- Use `img(marsa_ui::MARSA_MARK)` for static square GPUI slots. Keep other providers’ marks intact. Never flip, tint or stretch a logo.
- Use the [semantic tokens](crates/marsa-ui/src/tokens/color.rs). Coral, Apricot and Ink are fixed artwork colours. Resolve controls through the saved accent, defaulting to Marsa Coral. Keep status, destructive actions, ANSI colours and charts independent.
- Edit the source vectors, [motion](assets/brand/status/motion.mjs) or [palette](assets/brand/colors.json) first. Keep the Rust tokens in sync. Follow the [export instructions](docs/reference/brand.md#source-and-regeneration) after source changes. Run `node --test xtask/docs-check/brand.test.mjs` and `cargo test --locked -p marsa-ui -p marsa-core`. Review both languages and appearances and include regenerated files and inventories together.

## Desktop design governance

- The repository records approved design. Manta is approved. The [M6-17 proposal](docs/design/README.md) is under owner review. Keep it opt-in until explicit approval. Do not access Figma through MCP, APIs, plugins, exports, historical layouts or cached designs.
- Compare shell proposals with the same content, locale, appearance, platform scale, density and resource mode. Vary table, cards and spacing independently. Keep previous native review evidence and record regressions as well as gains. Preserve the [V2 comparison](docs/design/v2/README.md). The owner chose to retain multiple styles. [V3](docs/design/v3/README.md) and any rollout still need explicit visual approval.
- Register compositions in [the layout registry](crates/marsa-gui/src/screens/workspace/layouts.rs). Only the active workspace renders. Keep stable IDs, validate preference migration and removal, and add native English and Arabic light and dark regression captures for every new composition.
- Keep one application state, one preference schema and one theme engine. Resource features consume presentation policy. Keep concrete style checks out of business logic. Never duplicate Docker subscriptions, inventories or commands to support a layout. Require a distinct workflow and measured evidence for each new data view.
- Maintain one shared shell and design system. Feature pages contribute identity, commands and a body to the approved page contract. Reuse components, global navigation and toolbars. Document each shared component's owner, states, keyboard behaviour, accessible names and direction.
- Centralize visual decisions in semantic tokens, theme resolution and shared preferences. Use the approved native background system for application surfaces. Reserve images for meaningful artwork. Do not add wallpaper or feature-local theme engines.
- Keep frequent operations discoverable and expose secondary ones in context. Follow native platform behaviour and preserve all confirmations, endpoint boundaries and virtualization.
- Inspect real renders in both languages and appearances at compact and comfortable densities. Cover focus, errors, cancellation, overflow, disabled and destructive states. Include visual regression evidence and matched performance checks for significant changes.
- Changes to approved foundations require owner review. After adoption, migrate screens against the approved reference in separate reviewed tasks.

## Before you start any task

1. Read [`docs/README.md`](docs/README.md) and [`docs/02-architecture-overview.md`](docs/02-architecture-overview.md).
2. Read the component doc(s) linked from your task.
3. Read [`docs/15-decisions.md`](docs/15-decisions.md). Decisions marked Accepted are not yours to change.
4. Check [`docs/16-risks-and-open-questions.md`](docs/16-risks-and-open-questions.md). If your task is blocked by an open question (Q-xx), stop and report; do not decide it yourself.

## How to pick and run a task

1. Open [`docs/plan/README.md`](docs/plan/README.md) and find the earliest milestone with unfinished tasks.
2. Pick a task whose **Depends on** tasks are all `done`. Never start a task with unmet dependencies.
3. Set its **Status** to `in progress` in the task file, in the same change as your first commit.
4. Work on a branch named `task/<task-id>-<short-slug>`, for example `task/M3-06-vm-supervisor`.
5. Do exactly what the task says. If you find the task is wrong or incomplete, fix the task file first and say why in the commit message.
6. Meet every line under **Accept when**. Then set **Status** to `done` and open a pull request that names the task ID.

One task per pull request. Do not bundle tasks.

## Status values

`todo`, `in progress`, `blocked (reason)`, `done`. Only these.

## The three labels

The docs mark statements as **Decided**, **Proposed** or **Verify**.

- **Decided:** follow it. To change it, write a new decision record and get the owner's agreement first.
- **Proposed:** follow it by default. You may refine it when implementation shows a better way; record the change in `docs/15-decisions.md` and update the affected doc in the same pull request.
- **Verify:** this is an unconfirmed external fact. Before relying on it, check the current upstream documentation or source for the exact version you are using. Then update the doc with what you found and remove or resolve the label. Never write code against an API from memory.

Fast-moving dependencies that always need checking: GPUI, gpui-component, libkrun, Apple framework APIs, the Docker engine and its static-binary layout, the MCP specification.

## Hard rules

- **Container management comes first.** Follow [D-042](docs/15-decisions.md#d-042-finish-container-management-before-independent-vm-hosting). Keep independent VM hosting deferred. Scope reset, idle stop and cleanup to the managed engine. Never add a machine discovery loop to the container path.
- **Do not modify the Docker engine.** Marsa ships upstream binaries unchanged.
- **Keep the MIT licence** resolved by Q-01 and D-022. Preserve upstream notices.
- **Never commit secrets,** signing identities, tokens or private keys. Never print them in logs.
- **No `left` or `right` in GUI layout code.** Use the `start` and `end` API from `marsa-ui`.
- **Every user-facing string exists in both `en-US` and `ar`.** The build must fail otherwise.
- **Protect desktop performance.** Keep inventory indexes scoped to the endpoint. Use viewport rendering for large fixed-height lists and bounded delivery for logs. Follow the [desktop stress checks](docs/13-testing-and-benchmarks.md#desktop-inventory-and-streaming-stress) and distinguish algorithm tests from native GPU results. For [native measurements](tests/bench/README.md) use a disposable home, an explicit private socket and pinned guest and client artifacts. Report callback time, draw time and GPU readback separately. Keep private traces and host identifiers out of commits.
- **Every GUI change is checked in four variants:** English light, English dark, Arabic light, Arabic dark.
- **No root.** Nothing in Marsa runs as root on the host. The one optional administrator action is the `/var/run/docker.sock` symlink.
- **No telemetry** unless a task explicitly adds an opt-in.
- **Do not weaken a security control to make a test pass.** Fix the code or the test.
- **Destructive operations need explicit confirmation** in the CLI and GUI, and human approval when requested by an MCP client.
- **Do not add a dependency** without checking its licence with `cargo-deny` and stating why it is needed in the pull request.

## Code conventions

- Rust stable, edition and toolchain pinned in `rust-toolchain.toml`.
- `cargo fmt` and `cargo clippy --all-targets -- -D warnings` must pass.
- Library crates return typed errors (`thiserror`); binaries may use `anyhow` at the top level.
- No `unwrap()` or `expect()` outside tests and provably infallible cases with a comment.
- No `unsafe` without a `// SAFETY:` comment explaining the invariant, and none outside the VM backend, FFI and platform modules.
- Async code uses Tokio. Do not block the runtime; use `spawn_blocking` for blocking work.
- Everything received from the guest, from Docker clients and from the network is untrusted input: validate sizes and shapes.
- Public items have doc comments. Module-level docs explain the why.
- Platform-specific code lives behind traits in a `platform` module. Read [the host matrix](docs/14-future-platforms.md) before touching runtime ownership. Keep passive queries from activating a stopped engine. Never stop or reconfigure a discovered engine as part of Marsa runtime cleanup. Report the host, backend and tests actually exercised using [the runtime checks](docs/reference/runtime-qualification.md).
- Dependency direction must match the crate graph in `docs/02-architecture-overview.md`. The GUI, CLI and MCP server depend only on `marsa-client` (and `marsa-ui` for the GUI).

## Tests

Follow the "Definition of done" in [`docs/13-testing-and-benchmarks.md`](docs/13-testing-and-benchmarks.md#definition-of-done-for-any-task).

- Most logic must be testable with the `FakeHypervisor`, without a real VM.
- Tests that need a real VM are marked so they run only on the virtualization runner.
- A bug fix comes with a test that fails before the fix.

## Commits and pull requests

- Commit subject: `<task-id>: <imperative summary>`, for example `M3-06: implement VM supervisor state machine`.
- The pull request description lists: what changed, how it was tested, which **Verify** items were resolved and what was found, and any follow-up tasks created.
- Keep pull requests small enough to review. If a task is too big for one reviewable change, split the task in the plan first.

## When you are blocked or unsure

- Mark the task `blocked (reason)` and write a short note under the task explaining what is needed.
- If two docs disagree, the decision records win, then the component doc, then the task file. Fix the disagreement in your pull request.
- If something in the design seems wrong, say so in the pull request with evidence. Do not silently build something different.

## Adding tasks

New work found during a task goes into the right milestone file with the next free ID, the same fields as existing tasks and a `todo` status. Mention it in your pull request.
