# Architecture decisions — ka-desk

This document holds each architecture decision that a record under `adr/` or an entry of `nfdr.md`
traces to and that no document the Principal Architect read states. ka-desk has no SRS and no SDD
(`system/projects/ka-desk/project.md`, `Definition: prd-and-finish-line`), so with no design to record
the Principal Architect proposes these decisions and the owner confirms each one. A record or an entry
cites an entry here as `*(traces to: architecture_decisions.md D-<n>)*`. This is not the FDR's
decisions document, `fdr_decisions.md`, which is the Principal PM's.

Each entry gives the decision and its basis: the derivation, or the item in
`architecture_open_issues.md` through which the owner confirms it. An entry is never renumbered,
removed or reused.

## D-1 — One journey-server process, from the shared core the start command names

**Decision:** ka-desk starts one journey-server process for the whole run. The process is the one in
the shared core folder the start command names. ka-desk starts it with no `--role`, so the server
lists every reading tool, every move tool and every launcher tool, and every call carries the
`instance_root` of the instance it is about. ka-desk stores no core path between runs. Recorded as
ADR-0003.

**Basis:** not derivable. The server answers for any instance root a call names
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description, the paragraph on
`instance_root`), and the owner's coding sessions already reach every instance through one such
process. FDR R-13 lets ka-desk keep only two things between runs, so the core's path cannot be a third
stored setting. Starting one process per instance, each from that instance's own core, is the other
defensible answer. Confirmed through `architecture_open_issues.md` § 2.3.

## D-2 — The Rust core holds every rule; the web surface draws what it is given

**Decision:** every rule about what ka-desk shows lives in the Rust core: what waits and in what
order, the header's words, which moves are offered, a started move's mark, the state of an answer. The
web surface draws the view the core hands it, in the order given, and sends the owner's presses back
as named commands. The surface reaches nothing but the core. Recorded as ADR-0004.

**Basis:** not derivable. The brief puts the journey server behind the Rust core (the brief § *The app
is a Rust core with a web surface in a Tauri shell*), but it does not say where the rules of the screen
live. Putting them in the surface is a defensible other answer. Confirmed through
`architecture_open_issues.md` § 2.4.

## D-3 — The core follows the journey by asking the journey server again, on a short fixed interval

**Decision:** the core follows the journey by calling the journey server's reading tools for the open
project again and again, on a fixed interval short enough to meet the PRD's 2-second bar. It watches
no journey file and no journey folder itself. Recorded as ADR-0005.

**Basis:** not derivable. The server offers tools, not a way to be told of a change
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description: "Each call reads the files as
they stand when it is made"). Watching the journey's files and then asking the server is a defensible
other answer. The interval itself is a change's design, held to the bar in `nfdr.md` QC-32. Confirmed
through `architecture_open_issues.md` § 2.5.

## D-4 — The scene and its motion are drawn in the page, with CSS and the Web Animations API

**Decision:** the web surface draws the scene, its depth and its motion as page elements, with CSS 3D
transforms, CSS animations and the Web Animations API. It uses no WebGL canvas and no 3D engine.
Recorded as ADR-0006.

**Basis:** not derivable. The approved look's reference screens are plain HTML and CSS
(`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md` § *What is in this folder*),
but they are pictures, "not code to ship" (same file). A WebGL scene is a defensible other answer for
an app the owner wants to look "the craziest". Confirmed through `architecture_open_issues.md` § 2.6.

## D-5 — The web surface is TypeScript with no component framework

**Decision:** the web surface is written in TypeScript, built with the TypeScript packet's toolchain,
and uses no component framework. Recorded as ADR-0007.

**Basis:** not derivable. The brief says "a web surface" and names no language or framework (the brief
§ *The app is a Rust core with a web surface in a Tauri shell*). React and Svelte are defensible other
answers. Confirmed through `architecture_open_issues.md` § 2.7.

## D-6 — Two Rust crates and one web package

**Decision:** the code is a Cargo workspace of two crates, `ka-desk-core` and `ka-desk-app`, under
`products/ka-desk/crates/`, and one web package under `products/ka-desk/web/`. Recorded as ADR-0008.

**Basis:** not derivable. ka-desk has no SDD whose parts would yield modules. The split follows the
four layers `<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers* offers, in the Rust
packet's form (`<CORE>/doctrine/engineering/languages/rust/conventions.md`, the bullet on the four
layers; `languages/rust/layout.md` § *A multi-crate product*). One crate, or one crate per layer, are
defensible other answers. Confirmed through `architecture_open_issues.md` § 2.8.

## D-7 — End-to-end tests and Behave scenarios reach the real core through a bridge built only for tests

**Decision:** a test build of ka-desk serves the built web surface to a browser on the loopback
address, with a bridge that carries the surface's commands to the real core. The end-to-end tests and
the Behave scenarios drive that page in a browser. The bridge is compiled only into the test build,
and a release build holds no listening socket. Recorded as ADR-0009.

**Basis:** not derivable. On macOS, Tauri's own WebDriver route does not reach the app's window,
because Apple ships no WebDriver for the system web view (`https://v2.tauri.app/develop/tests/webdriver/`,
read 2026-11-24). The Behave starter's browser way in drives a page in headless Chromium
(`<CORE>/templates/behave-starter/README.md` § *The three ways in*). Driving the real window through
a WebDriver server embedded in the app is a defensible other answer. Confirmed through
`architecture_open_issues.md` § 2.9.

## D-8 — A critical dependency advisory is fixed before the next release

**Decision:** a dependency advisory of critical severity that reaches ka-desk is fixed, or recorded as
not reached in the advisory exception record, before the next release is built. There is no window in
days, because ka-desk has no release schedule: it is run from this workshop's code by its owner
(`fdr.md` PD-8). The owner watches the advisory feed through the release audit itself. Realized as
`nfdr.md` QC-23.

**Basis:** not derivable. `<CORE>/doctrine/engineering/quality_defaults.md` § *Dependencies* asks for
a stated remediation window and states none. A window in days is the defensible other answer.
Confirmed through `architecture_open_issues.md` § 2.10.
