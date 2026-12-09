# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has no SDD, the Principal
> Architect decided how the product is built inside and recorded those choices without asking you. A
> choice reaches you here only when it sets the product's shape or carries a cost, a risk or a limit
> you would feel. A decision none of those inputs states is written into the decisions document,
> `architecture_decisions.md`. Where the product has an SDD, every such decision is a choice to
> confirm here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.5 The NFDR names no window for an advisory exception, so the security step's 7-day default decides it, and it had lapsed by the time the first exception was written
- **Raised by:** PM — 2026-12-09
- **Which record:** NFDR § 2, QC-23 and its *Advisory exception record* line ("This document names no window of its own")
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** each exception is renewed every 7 days by default. The first, RUSTSEC-2026-0543 (chrono, unmaintained, not reached by any ka-desk crate), was published 2026-09-14, so the default window had closed before it was recorded; it was renewed the same day and now lapses 2026-12-16.
- **Where it shows:** `checks/deps/advisory_exceptions.toml`, the RUSTSEC-2026-0543 entry; the instance's upkeep register row for it, every 7 days. The NFDR states on purpose that it names no window; this item asks whether it should, for an advisory with no fix that ka-desk does not reach.
- **If a document has to be written:** none. QC-23 changes, or confirms the default with its reason.
- **Answer:**

**How it closes.** `product-architecture` folds it on its next run like any other item here.
