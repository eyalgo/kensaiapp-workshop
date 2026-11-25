# ADR-0007: Write the web surface in TypeScript, with no component framework

**Status:** Accepted
**Date:** 2026-11-24

## Context

The brief says "a web surface" and names no language or framework (the brief § *The app is a Rust core
with a web surface in a Tauri shell*). The surface draws one screen, with five parts, from a view the
core hands it (ADR-0004), and its motion runs through CSS and the Web Animations API (ADR-0006). This
house has a TypeScript packet, with Vite, Vitest and Playwright
(`<CORE>/doctrine/engineering/languages/typescript/`), and the packet names no component framework.

## Decision

The web surface is TypeScript, built and checked with the TypeScript packet's toolchain. It uses no
component framework: a view module turns the core's view into page elements and updates them in place
when a new view arrives, and the motion module animates each change.

## Alternatives ruled out

- **React, in `.tsx`** — inside the packet's file types, but its renderer decides when elements are
  replaced, which fights hand-made motion on elements that must move rather than be redrawn (`fdr.md`
  R-57), and it adds a runtime and a motion library to the dependencies.
- **Svelte** — built-in transitions fit "a change is shown as a movement", but `.svelte` files sit
  outside the TypeScript packet's file types and its format and lint gates.
- **A Rust web framework compiled to WebAssembly, such as Leptos** — one language for both halves, but
  no packet covers it, and the page's motion would still be CSS reached through bindings.

## Consequences

- No framework is in the dependency set, and the surface's gates are the packet's as they stand.
- The view module owns updating elements in place, which a framework would have given; that code is
  ka-desk's to write and test at layer 4.
- Adding a framework later is a new decision, and it rewrites the view module.

## Traces to

- `architecture_decisions.md` D-5 (this decision, not stated by any document read).
- `fdr.md` R-57.
- `<CORE>/doctrine/engineering/languages/typescript/layout.md`, `testing.md`.
- The owner left this choice to the architect (`trail/architecture/cycle-1.md` § 2.7, the owner's answer).

## Binds

QC-4
