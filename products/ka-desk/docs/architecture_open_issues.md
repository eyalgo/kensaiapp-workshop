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
- **Answer:** Yes, and the records owe it now. (1) ka-desk's layer 6 checks the shared doctrine's required architecture test for `ka-desk-core`: no import cycle among its modules, by `cargo modules dependencies --lib --acyclic -p ka-desk-core` run from `crates/ka-desk-core/tests/architecture.rs`, and the list of its public items. The NFDR does not choose this: the cycle rule "binds without being chosen" (`arch_defaults.md` § *The modules inside one unit form no import cycle*) and the test is required (`testing_doctrine.md` § *The required architecture test*), so § 9's layer-6 row, which § 9 calls the doctrine's copy, is short of it. State it as the doctrine does, for each unit of two or more modules, which today are `ka-desk-core`, the `ka-desk-app` library and the web package (madge, `languages/typescript/testing.md` § *The cycle rule (layer 6)*), so the row does not disagree with the doctrine on the other two: one new entry whose `verified by:` names each unit's test, a place in § 9's layer-6 row, and a § 10 row gated at `development-implementation` and CI before installer (QC-45), tracing to those two doctrine sections. (2) The NFDR names no cargo-modules version: § 8 already leaves tool versions to committed files, and the version is pinned where the tool is installed, as (3) says. (3) cargo-modules must be present, at that pinned version, wherever the card's `Test command:` runs, and the test fails, never skips, when it is missing. The Rust packet installs nothing in a container or the macOS guest (`languages/rust/environment.md`, `**Container install:** none`), and on the owner's Mac the gate installs nothing (`languages/README.md`, the bullet on what every environment a suite runs in gets). So the project card's `Setup command:` (the host, once per worktree) and `Dependencies command:` (each gate environment) each install it, `cargo install cargo-modules --version <pinned> --locked`, the card's run choosing the version, and the CI workflow QC-45 names installs it the same way. The NFDR states that requirement and names those two card fields as where it is met, without copying their commands. (4) The change that adds the test breaks the cycle in `domain/project_screen` in the same change: all four of its modules sit inside the domain, so breaking it is the developer's (`arch_defaults.md`, the same section). No ADR moves. Reasoning: `docs/trail/architecture/self_answer-8.md` (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.
