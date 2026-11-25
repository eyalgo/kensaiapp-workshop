# ADR-0004: Keep every rule in the Rust core, and let the web surface only draw and send presses

**Status:** Accepted
**Date:** 2026-11-24

## Context

ka-desk has two halves in two languages (ADR-0001). The screen follows many rules: what waits on the
owner and in what order (`fdr.md` R-27 to R-32), the header's words (R-26), which moves are offered and
when (R-39 to R-45), the state of an answer (R-34 to R-38), what shows when the server cannot be
reached (R-50, R-51). The surface reads text that comes from the journey's files, written by runs, and
a page that can call the core can ask for moves. Which half holds the rules, and what the page may
reach, is not stated in any document read.

## Decision

Every rule about what ka-desk shows lives in the Rust core. The core turns each journey reading into a
view of the screen: the five parts in order, the waiting items in order, the header's words, the moves
offered, each started move's mark, each answer's state. The web surface draws that view as given, in
the order given, and sends the owner's presses back as named commands. The surface reaches nothing but
the core: no file, no process, no network but the two typefaces (`fdr.md` R-66).

## Alternatives ruled out

- **The surface holds the rules and the core only relays the server** — the rules would live in the
  half that has no type-checked tie to the server's answers, and the page would need to call the server
  directly, giving the part that draws outside text the power to start runs.
- **The rules split between the two halves** — two places to change when one rule changes, and the FDR
  rules would have no single home for their tests.
- **The surface talks to the server itself, through a Tauri shell plugin** — the one way in would sit in
  two languages, and the page would hold a process capability.

## Consequences

- The FDR's rules are tested in the core, in Rust, at layer 1, without a page.
- The surface stays a drawing: its own tests check that it draws a given view truthfully.
- A page influenced by outside text can at most send the commands the core accepts, which are named
  (`nfdr.md` QC-26), and the moves behind them are those the server lists.
- Every new thing on the screen needs a field in the view the core sends, so the surface cannot add a
  part by itself.
- Undoing this means moving rules into TypeScript, part by part.

## Traces to

- `architecture_decisions.md` D-2 (this decision, not stated by any document read).
- `fdr.md` PD-1 (no second copy of the journey's rules), R-41, R-66.
- `<CORE>/doctrine/engineering/quality_defaults.md` § *Outside content*, § *Capability*.
- The owner confirmed this record (`trail/architecture/cycle-1.md` § 2.4, the owner's answer).

## Binds

QC-2, QC-7, QC-8, QC-16, QC-18, QC-19, QC-26
