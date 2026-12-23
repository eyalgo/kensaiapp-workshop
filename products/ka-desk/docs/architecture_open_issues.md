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
- **Answer:** <the owner fills this in>

### 3.2 ADR-0008 says `domain` and `ports` import each other, which the cycle rule forbids
- **Raised by:** PM — 2026-12-23
- **Which record:** `adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, and `nfdr.md` QC-5
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** QC-47 for `ka-desk-core`. Two layers of one crate that import each other are an import cycle, so the crate cannot meet ADR-0008 as worded and QC-47 together.
- **Where it shows:** ADR-0008 § *Alternatives ruled out* (line 42) gives as its reason "`domain` and `ports` import each other and cannot be two crates". QC-5 (`nfdr.md` § 1.2) says what the crate may import from outside and states no direction between its two layers. `<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers* says "**`ports` imports nothing of `domain`.** `domain` imports `ports`, and the edge runs that one way", with a type a port's signature carries declared in `ports`. The code runs both ways: `crates/ka-desk-core/src/ports/journey.rs` line 6, `ports/native.rs` line 7 and `ports/settings.rs` line 6 import from `domain`, and `domain/project.rs` line 11 imports from `ports`. The one-crate split itself is not questioned here; only the reason given for it and the missing direction are.
- **If a document has to be written:** None. Whether ADR-0008 is amended or superseded is the Principal Architect's call.
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds both on its next run like any other item here.
