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
>
> No producing run wrote this file. The PM's `shukuba-refine` opened it on 2026-12-23 with the two
> items of § 3, because the tool rule QC-47 rests on has changed and one accepted record reads
> against the same rule.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-47 names a Rust cycle tool the language guide no longer uses
- **Raised by:** PM — 2026-12-23
- **Which record:** `nfdr.md` QC-47, its § 9 layer-6 row, its § 10 row, and RN-31
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** The Rust half of QC-47. The check it names cannot pass on code that obeys the rule, because `cargo modules dependencies --acyclic` also counts a type and its own methods as a loop.
- **Where it shows:** QC-47 (`nfdr.md` lines 138–155) requires `cargo-modules` and quotes `cargo modules dependencies --lib --acyclic -p <crate>` for both crates; the § 9 layer-6 row (line 634), the § 10 row (line 735) and RN-31 (lines 1030–1047) name the same tool. The guide QC-47 traces to, `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*, now says "crawk is the required tool for the cycle rule, not one standing option among others." Its command is `crawk -p <crate root> check -c <config file>`, reading a `crawk.toml` committed in each crate's folder with `deny-cycles = true` and `deny-parent-child-cycles = true`, no `[[check.allow-cycle]]` entry, and neither `-t` nor `--include-tests`. The project card's two install lines install no cycle tool today. RN-31 also counts "three cycles in all"; more stand. In `crates/ka-desk-core/src/`, `domain/view.rs` line 8 and `domain/command.rs` line 7 import each other, and in `crates/ka-desk-app/src/`, so do `adapters/help.rs` line 12 and `adapters/help/recorded.rs` line 9.
- **If a document has to be written:** None. The entries are revised by `product-architecture`.
- **Answer:** Revise QC-47's Rust half, its § 9 layer-6 row, its § 10 row and RN-31 to the language guide's required tool, crawk, in place of `cargo-modules`. Each crate's `tests/architecture.rs` runs `crawk -p <crate root> check -c <crate root>/crawk.toml` as a child process and fails on any non-zero exit (`1` is a cycle, `2` a missing or invalid configuration) and on a failure to start crawk, so a missing tool fails the test and never skips it. Each crate root commits a hand-written `crawk.toml` holding one `[check]` table with `deny-cycles = true` and `deny-parent-child-cycles = true` and no `[[check.allow-cycle]]` entry, and the command is given neither `-t` nor `--include-tests`. One run per crate folder reads its library and binary targets together, so `ka-desk-app` takes one run, and QC-47's sentence that the binary needs no test of its own stops mattering. crawk is installed at the version the product pins wherever the card's `Test command:` runs: the card's `Setup command:` and `Dependencies command:` are owed that install, which neither holds today, and QC-45's CI workflow installs it the same way. The web half, madge over `web/src/`, does not change. Where crawk reads only source text and can miss the guide's definition (macro output, a `#[path]` module, an item-level `#[cfg(test)]`), the definition still governs, as the guide says. RN-31's "three cycles in all" is corrected by naming what stands rather than by a new fixed count: besides the `project_screen` loops RN-31 named, `domain/view.rs` and `domain/command.rs` import each other, and so do `adapters/help.rs` and `adapters/help/recorded.rs`. Each lies inside one part, so breaking it is the developer's, in the change that adds the test (`arch_defaults.md` § *The modules inside one unit form no import cycle*). Reasoning: `docs/trail/architecture/self_answer-12.md` (stand-in answer, not the owner's)

### 3.2 ADR-0008 says `domain` and `ports` import each other, which the cycle rule forbids
- **Raised by:** PM — 2026-12-23
- **Which record:** `adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, and `nfdr.md` QC-5
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** QC-47 for `ka-desk-core`. Two layers of one crate that import each other are an import cycle, so the crate cannot meet ADR-0008 as worded and QC-47 together.
- **Where it shows:** ADR-0008 § *Alternatives ruled out* (line 42) gives as its reason "`domain` and `ports` import each other and cannot be two crates". QC-5 (`nfdr.md` § 1.2) says what the crate may import from outside and states no direction between its two layers. `<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers* says "**`ports` imports nothing of `domain`.** `domain` imports `ports`, and the edge runs that one way", with a type a port's signature carries declared in `ports`. The code runs both ways: `crates/ka-desk-core/src/ports/journey.rs` line 6, `ports/native.rs` line 7 and `ports/settings.rs` line 6 import from `domain`, and `domain/project.rs` line 11 imports from `ports`. The one-crate split itself is not questioned here; only the reason given for it and the missing direction are.
- **If a document has to be written:** None. Whether ADR-0008 is amended or superseded is the Principal Architect's call.
- **Answer:** Do not supersede ADR-0008: its decision, two crates and one web package with `domain` and `ports` in `ka-desk-core`, still holds, and the direction belongs in the constraint set. QC-5 gains it: inside `ka-desk-core`, `ports` imports nothing of `domain` and `domain` may import `ports`; a value a port's own signature carries is declared in `ports`, beside the port, and an abstraction whose signature has to carry a `domain` type is declared in `domain` (`arch_defaults.md` § *The four layers*, which binds here because ADR-0008 and the SDD's chosen shape draw those layers). It is verified by a layer-6 check in `crates/ka-desk-core/tests/architecture.rs` that fails when a file under `src/ports/` names a `domain` item, through `crate::domain`, `super::domain` or a crate-root re-export of one. QC-47's cycle check alone would not catch a one-way edge from `ports` to `domain`. Today the code breaks it in four places, `ports/journey.rs` line 6, `ports/native.rs` line 7, `ports/settings.rs` line 6 and `domain/project.rs` line 11, so the change that adds the check moves the types each port carries into `ports`; how is that change's design. A new Review Note records that ADR-0008's ruled-out reason, that `domain` and `ports` "import each other and cannot be two crates", and the same reason in its Context, no longer hold under the current `arch_defaults.md`. The one-crate placement rests instead on the Rust guide's own placement (`languages/rust/conventions.md`, the four-layers bullet: `domain` and `ports` in one crate) and on ADR-0008's other reason, "more units than seams". ADR-0008 stays as written, as the record of why it was decided then, and its `Binds` already names QC-5. A superseding record would be owed only if the split itself moved, for example `ports` taking a crate of its own. Reasoning: `docs/trail/architecture/self_answer-12.md` (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds both on its next run like any other item here.
