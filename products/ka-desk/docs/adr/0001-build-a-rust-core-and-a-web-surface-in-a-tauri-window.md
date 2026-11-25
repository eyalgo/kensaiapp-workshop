# ADR-0001: Build ka-desk as a Rust core and a web surface in a Tauri window

**Status:** Accepted
**Date:** 2026-11-24

## Context

ka-desk must open in a window of its own, not in a browser tab (`fdr.md` R-1). It is installed on
macOS from an installer and opened from its icon (R-71, R-72; PD-9). It must look and move as the
approved look shows, and that look exists as HTML and CSS: three reference screens and a token file
(`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md` § *What is in this folder*).
The owner asked "Can we make it a Rust app?", was offered three shapes, and chose the first: a Rust
core, a web surface, and a Tauri shell around both (the brief § *The app is a Rust core with a web
surface in a Tauri shell*). The brief places this choice in the decision log (the brief § *Only the
PRD and the finish line are written first*, its table).

## Decision

ka-desk is a Rust program. Its core is Rust. Its screen is a web surface, written as a page, drawn in
the system's web view inside a Tauri window. Tauri is the toolkit that puts a web surface in a native
window with a Rust back end. The core and the surface talk only through Tauri's command calls.

## Alternatives ruled out

The brief records that three shapes were offered but names only the one the owner took. The options
below are the Principal Architect's own reading of what was in play, and the owner confirmed that
record as it stands (`trail/architecture/cycle-1.md` § 2.1).

- **A local web server opened in a browser tab** — ruled out by the product: ka-desk opens in a window
  of its own (`fdr.md` R-1; PRD § Scope (In)).
- **Electron, a web surface over a Node.js back end** — keeps the web surface but drops the Rust core
  the owner asked for, and ships a whole browser engine with the app.
- **A native Rust interface, such as egui or iced, with no web surface** — keeps one language, but the
  approved look would have to be redrawn in a toolkit it was not drawn for, and its depth and motion
  are written in CSS terms (`material/README.md` § *Depth*, § *Motion*).

## Consequences

- The approved look's HTML and CSS carry straight over, and its tokens are usable as they are.
- ka-desk is built in two languages, with two toolchains and two test runners.
- ka-desk runs on macOS only (`fdr.md` PD-9), so the surface always runs in the system web view,
  WebKit, never in Chromium. Tests that drive the surface in a browser are not driving the window the
  owner sees; ADR-0009 records how tests reach it.
- Tauri's bundler makes the installer, so the form of a release is Tauri's (`nfdr.md` QC-40).
- Undoing this means rewriting the shell and the surface. A move to another shell is bounded by
  `nfdr.md` QC-16, which keeps the core and the surface's drawing untouched by it.

## Traces to

- The owner's choice of shape, quoted in the brief § *The app is a Rust core with a web surface in a
  Tauri shell* (the brief's status is Proposed; the quoted words are the owner's). The owner confirmed
  this record (`trail/architecture/cycle-1.md` § 2.1, the owner's answer).
- `fdr.md` R-1, R-71, R-72, PD-9; PRD § Scope (In), "in a window of its own rather than a browser tab".
- `fdr.md` RN-5, which leaves the Rust core, the web surface and the Tauri shell to this log.
- Revised before acceptance: the Context no longer says ka-desk starts from one command in a terminal,
  because the FDR's version 8 has it installed and opened from its icon (`fdr.md` R-1, R-71 to R-73;
  RN-13). The decision is the one the owner confirmed.

## Binds

QC-16, QC-40
