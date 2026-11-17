# ADR-0007: Copy tracker17's code into tracker18, and import nothing from tracker17's copy

**Status:** Accepted
**Date:** 2026-11-17

## Context

tracker17's working code and tests are the preferred starting point for tracker18 (SRS C-5). The
rule core, the actions, the saved data and the page handling carry over as they are (ADR-0002). A
reader tracing a feature must end at tracker18's own code and tests, never tracker17's (SRS NFR-9,
RN-18). tracker17 stays in this instance as a finished record (PRD § Assumptions).

## Decision

tracker17's code and tests are copied into `products/tracker18/`, and from then on they are
tracker18's. No module of tracker18, its tests included, imports from tracker17's copy or puts a path
in tracker17's copy on Python's import path. A change to tracker17's code never changes tracker18's
behaviour. Starting tracker17 as a separate program beside tracker18, as SRS AC-22 checks, runs
tracker17's code in its own process and is not an import (FDR PD-20).

## Alternatives ruled out

- **A shared package both products import.** The rules would have one home, and a fix would reach
  both. It lost because it couples the finished product to the live one: a change made for
  tracker18 would change tracker17's behaviour, and a trace through tracker18's documents could end
  in tracker17's tree (SDD § 9 TO-5; SRS NFR-9).
- **Import tracker17's `domain` and `application` directly from its copy.** It is the least code to
  copy. It lost for the same coupling, and because tracker18's `domain` gains a module of its own
  (`domain/display.py`) and its actions gain two, which would then sit in two trees.

## Consequences

Easier: every line tracker18 runs is in its own copy, so the trace ends at tracker18's code, and
tracker17 is left as it is.

Harder: the two products hold two copies of the rules, and a defect fixed in one is not fixed in the
other. A reader who sees the same rule in both trees is tempted to merge them. That is the move this
record rules out, and it needs a new record that stands in place of this one.

Undoing it costs a shared package both products import, with the coupling above (SDD § 9 TO-5).

**Dependence:** none outside the instance.

## Traces to

- `products/tracker18/docs/SDD.md` § 9 TO-5; SDD Review Notes RN-1.
- `products/tracker18/docs/fdr.md` PD-20, and its confirmation with an addition in
  `products/tracker18/docs/trail/fdr/cycle-1.md` § 2.2; FDR Review Notes RN-13.
- `products/tracker18/docs/SRS.md` § 7 C-5; § 4.6 NFR-9; § 8 AC-22.
- The second alternative is read off SDD § 3, which adds `domain/display.py` and two actions; the SDD
  argues it nowhere, so that half is **reconstructed**.

## Binds

QC-11, QC-72.
