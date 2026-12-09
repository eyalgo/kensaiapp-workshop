# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has an SDD, every decision
> none of those inputs states is a choice to confirm here.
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

### 3.1 No obligation checks that the modules inside `ka-desk-core` form no import cycle, or holds its public items
- **Raised by:** PM — 2026-12-10
- **Which record:** `nfdr.md` § 9, the layer 6 (Architecture) row, and § 10's verification map
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked today. The rule nothing verifies is the shared doctrine's: the modules inside one unit form no import cycle (`<CORE>/doctrine/engineering/arch_defaults.md` § *The modules inside one unit form no import cycle*), and a unit of two or more modules carries a required architecture test that checks it, with the list of its public items (`<CORE>/doctrine/engineering/testing_doctrine.md` § *The required architecture test*; `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*, whose command is `cargo modules dependencies --lib --acyclic -p <crate>`, run through `tests/architecture.rs` within the card's `Test command:`). The product pins no `cargo-modules` and no gate environment installs it, so no change can add the test without the card's command failing there.
- **Where it shows:** `nfdr.md` line 579, the layer 6 row, checks the import graph of § 1.2 and the isolation of § 1.3 between units, and names no check of the modules inside a unit. `crates/ka-desk-app/tests/architecture.rs` checks QC-5's forbidden edges over the core's manifest only. The rule is broken today: `crates/ka-desk-core/src/domain/project_screen.rs` lines 9–11 import from its three child modules, and each child imports back from it (`project_screen/running.rs` line 5, `project_screen/stands.rs` line 6, `project_screen/changed.rs` line 6), so three cycles stand in one module.
- **If a document has to be written:** None. The records are asked to state whether ka-desk's layer 6 checks the modules inside `ka-desk-core` for cycles and holds its public items, and if so, the `cargo-modules` version the product pins and where the gate installs it. This item proposes neither.
- **Answer:**

**How it closes.** `product-architecture` folds it on its next run like any other item here.
