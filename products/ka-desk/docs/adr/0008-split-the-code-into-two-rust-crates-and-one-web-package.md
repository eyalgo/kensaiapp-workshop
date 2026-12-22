# ADR-0008: Split the code into two Rust crates and one web package

**Status:** Accepted
**Date:** 2026-11-24

## Context

ka-desk has no SDD whose parts would yield a module set. Its core holds the rules and reaches the
machine through a short list of things: the journey servers' processes (ADR-0002, ADR-0003); one
settings file (`fdr.md` R-13, R-76 to R-78); an instance's core, found from the instance (R-79); the
tools KensaiApp needs, looked for on the computer (R-84, R-99, R-100); the owner's login shell, read for
its `PATH` (`architecture_decisions.md` D-9); and the window's services. The house offers four layers
for code that reaches the machine (`<CORE>/doctrine/engineering/arch_defaults.md` § *The four
layers*), and in Rust the `domain` and `ports` layers share one crate, because crates may not depend on
each other in a cycle (same section; `languages/rust/conventions.md`). A crate boundary turns a
forbidden import into a build failure (`languages/rust/layout.md` § *A multi-crate product*).

## Decision

The code is a Cargo workspace at `products/ka-desk/`, with two crates under `crates/`, and one web
package:

- **`crates/ka-desk-core`** — the `domain` and `ports` layers. The domain holds every rule the screen
  follows and builds the view; the ports are one trait each for the journey servers, the settings
  store, the instance's core, the tool finder, the login environment, the clock, the clipboard, the
  folder chooser and the log.
- **`crates/ka-desk-app`** — the `adapters` layer (`journey_server`, `settings_file`, `instance_core`,
  `tool_finder`, `login_environment`, `system_clock`, `clipboard`, `folder_dialog`, `logger`, and the
  test build's `test_bridge`), the `entrypoints` layer (the Tauri command handlers), and `src/main.rs`,
  the composition root, which builds the Tauri window.
- **`web/`** — the TypeScript surface: `src/main.ts`, its composition root; `src/bridge/`, the port the
  surface reaches the core through, with its Tauri adapter and the test build's loopback adapter;
  `src/view/`, which draws the core's view; `src/motion/`, which runs every animation; and
  `src/logger.ts`.

`nfdr.md` § 1.2 states the graph, the allowed and the forbidden imports together.

## Alternatives ruled out

- **One crate** — the rule that the domain reaches no machine would hold only by review inside a crate,
  not by the build.
- **One crate per layer** — `domain` and `ports` import each other and cannot be two crates, and a crate
  each for adapters and entrypoints gives "more units than seams" (`languages/rust/layout.md`).
- **The Tauri convention of a `src-tauri/` folder beside the page** — places the Rust code outside the
  `crates/` layout the Rust packet sets for a workspace.

## Consequences

- The core crate builds and tests with no Tauri, no process and no file, so its tests are fast and
  real-resource-free.
- Every adapter is named in one crate, so the reach of the program is readable from one place.
- A new kind of machine access is a new port and a new adapter, never a call inside the domain.
- Moving to another split later is a refactor across the workspace, bounded by the graph in § 1.2.

## Traces to

- `architecture_decisions.md` D-6 (this decision, not stated by any document read).
- `<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers*, § *Composition Root*;
  `languages/rust/layout.md`; `languages/rust/conventions.md`; `languages/typescript/layout.md`.
- The owner left this choice to the architect (`trail/architecture/cycle-1.md` § 2.8, the owner's
  answer).
- Revised before acceptance, to fold the FDR's version 8: the ports and adapters for an instance's
  core, the tool finder and the login environment are new, for `fdr.md` R-79 to R-100 and
  `architecture_decisions.md` D-9, and the `logger` adapter now writes to the system log (D-10). The
  split is the one the owner confirmed.

## Binds

QC-5, QC-6, QC-7, QC-8, QC-9, QC-10, QC-11, QC-12, QC-15
