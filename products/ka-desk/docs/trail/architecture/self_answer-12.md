# Self-answer report — ka-desk architecture

## Header

- **Companion:** `products/ka-desk/docs/architecture_open_issues.md`
- **Document:** `products/ka-desk/docs/adr/` and `products/ka-desk/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-23
- **Sources re-read:** crawk's `docs/check.md` at v0.7.1 (https://github.com/BartoszCiesla/crawk/blob/v0.7.1/docs/check.md), the source the Rust guide cites for the cycle command. It says what the guide says: `-c` names the configuration file; `deny-cycles` reports loops between modules and `deny-parent-child-cycles` also reports loops between a module and its own submodules, both off by default; a `[[check.allow-cycle]]` entry lets a listed loop pass; `-t` / `--include-tests` adds `#[cfg(test)]` modules to the graph; exit `0` is clean, `1` is a violation, `2` is an operational error, and a missing configuration file named by `-c` exits `2`.

Both items sit under § 3, raised from downstream by the PM. Neither carried a draft, so both are answered from scratch. Neither is the owner's call: each is a technical choice the Principal Architect's records own, under a rule of the shared doctrine. Neither widens the records without an occurrence: 3.1 corrects a tool the guide has replaced, and 3.2 cites the code lines that break the direction it asks QC-5 to state.

## Items worked

### 3.1 — QC-47 names a Rust cycle tool the language guide no longer uses

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** QC-47's Rust half moves to crawk, because the guide QC-47 traces to now requires it. `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)* says "crawk is the required tool for the cycle rule, not one standing option among others", and gives the command `crawk -p <crate root> check -c <config file>`, a committed `crawk.toml` with `deny-cycles = true` and `deny-parent-child-cycles = true`, no `[[check.allow-cycle]]` entry, and no `-t` or `--include-tests`. QC-47 (`nfdr.md` lines 138–156), the § 9 layer-6 row (line 634), the § 10 row (line 735) and RN-31 (lines 1030–1047) still name `cargo-modules`. That is a fact in the records made false by an upstream move, the strongest ground for a correction. Nothing in the product has to be migrated: no crate holds a `crawk.toml`, `crates/ka-desk-core/tests/` does not exist yet, and nothing under `crates/` or `.github/` names `cargo-modules`, so the Rust half of QC-47 is unrealized and only the record changes.

  The answer adds what the item left implicit. The test fails on any non-zero exit, not only on `1`, because `2` is a missing or invalid configuration, and the crawk source says a missing file "is not a silent pass". It also fails when crawk cannot be started, which keeps QC-47's existing "a missing tool fails the test; it never skips it". The guide says one command per crate folder reads every library and binary target of the package together, so `ka-desk-app` takes one run. That leaves QC-47's sentence about the binary harmless rather than wrong.

  The install stays where QC-47 already puts it: the card's `Setup command:` on the host, its `Dependencies command:` in each gate environment, and QC-45's CI workflow. The card holds no cycle tool today (`system/projects/ka-desk/project.md`, lines 12–13). So the card is owed crawk's install at a pinned version, which is why this report owes a `product-card` run after the records are folded.

  RN-31's "three cycles in all" was short. Re-read today: `domain/view.rs` line 8 imports `super::command::Revision` and `domain/command.rs` line 7 imports `super::view::View`; `adapters/help.rs` line 12 re-exports `recorded::RecordedHelp` and `adapters/help/recorded.rs` line 9 imports `super::BrowserService`. The `project_screen` child modules RN-31 named still import from their parent. The answer asks the fold to name what stands rather than write a new count, because a count goes stale with the next file. Each of these loops lies inside one part, so breaking it is the developer's, in the change that adds the test (`arch_defaults.md` § *The modules inside one unit form no import cycle*). The `help` loop is behind `#[cfg(feature = "test-bridge")]`. crawk does not evaluate `cfg`, but the definition counts a feature-gated module as a module too, so here the tool and the rule agree.

  Failure paths. A missing tool fails, a missing configuration file fails, and a cycle fails. A newer crawk is held off by the pinned version. If the guide moves again, QC-47 still traces to it. Where crawk reads only source text (macro output, a `#[path]` module, an item-level `#[cfg(test)]`), the guide says its definition governs, and the answer keeps that sentence. The web half, madge, is not touched.

  I was close to one other verdict: leaving the count in RN-31 as history and adding a new note beside it. Whether RN-31 is edited with a "changed in version 14" mark or followed by a new note is the fold's form to choose. The answer only requires that the records stop stating three.

### 3.2 — ADR-0008 says `domain` and `ports` import each other, which the cycle rule forbids

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** No superseding record. QC-5 takes the direction, and a Review Note records that ADR-0008's reason no longer holds. A superseding record is how a reversed decision lands, and nothing here is reversed. ADR-0008 decided two Rust crates and one web package, with `domain` and `ports` in `ka-desk-core`, and that still holds. The Rust guide still places the two layers in one crate (`languages/rust/conventions.md`, lines 89–90: "take the crate as their unit, with `domain` and `ports` in one"). What no longer holds is the reason ADR-0008 gave, in its Context and under *Alternatives ruled out*, line 42: that the two layers "import each other and cannot be two crates". `arch_defaults.md` § *The four layers*, line 113, now says "`ports` imports nothing of `domain`", that a value a port's own signature carries is declared in `ports`, and that each layer may be its own unit, "Rust's crates … included".

  The direction is a rule a later change could break, so it is a constraint and belongs in QC-5. QC-5 names the two layers and states no direction between them. The four-layers default binds ka-desk because its records chose it: ADR-0008 draws the layers, and the SDD's chosen shape, "Rust application core with narrow ports, native adapters" (`SDD.md` line 94), is recorded as consistent with ADR-0008. It needs its own check. QC-47's cycle check catches `domain` and `ports` importing each other, but not `ports` importing `domain` alone after the back edge is removed. The check is a layer-6 test in `crates/ka-desk-core/tests/architecture.rs`, the file QC-47 already puts there, failing when a file under `src/ports/` names a `domain` item. `lib.rs` re-exports both layers at the root (`pub use domain::*;`, `pub use ports::*;`), so the check covers a path through the root as well as `crate::domain` and `super::domain`.

  The code breaks the direction today, as the item cites and I re-read: `ports/journey.rs` line 6 imports `Answer`, `ChangeStep`, `Journey`, `Offered`, `ReadingAt` and `WalkStates` from `domain`; `ports/native.rs` line 7 imports `Failure` and `Warning`; `ports/settings.rs` line 6 imports `Setting`; and `domain/project.rs` line 11 imports `ports::Moment`. So the change that adds the check also moves the types each port carries into `ports`, or moves an abstraction into `domain` where its signature has to carry a `domain` type. Which, for each type, is that change's design, not the record's.

  ADR-0008 stays as written. It is the record of why the split was made then, and editing an accepted record is the one move this log forbids. Its `Binds` already names QC-5, so a reader of the record reaches the constraint that now states the direction. The new Review Note gives the reason that does hold: the guide's placement, and ADR-0008's other reason, that a crate each would give "more units than seams" (`languages/rust/layout.md`).

  I was close to recommending a superseding record that carries the same decision with the corrected reason, so that the log itself no longer states a reason the doctrine contradicts. It would cost re-tracing QC-5 through QC-15 from ADR-0008 to the new record, as RN-22 did for ADR-0003, to change no decision. What would tip it is the split itself moving, for example `ports` getting a crate of its own so the build enforces the direction. That reverses part of ADR-0008 and would be owed a record.

  Failure paths. The empty case: a port carrying only standard-library types needs nothing moved. The stale case: a type added to `domain` later and then used in a port signature fails the layer-6 check, which is the point. The concurrent case: if QC-47's cycle test and the direction check are added by two different changes, whichever lands first has to make the same move, because the edges between `domain` and `ports` fail the cycle test as well. Either order leaves the code obeying both rules, and neither change can pass by allowing the loop.

## Left for the owner

None this run.

## Skipped

None this run. Both items had their **Answer** slot at its placeholder, and the companion carries no other open item.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
- **system/projects/ka-desk/project.md** — `<CORE>/launchers/product-card/launcher.sh ka-desk`
