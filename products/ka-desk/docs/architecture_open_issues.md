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

### 3.1 The adapter list, the `std::fs` exceptions and the entry points leave out macOS's reduced-motion setting
- **Raised by:** PM — 2026-12-10
- **Which record:** `nfdr.md` QC-12 and its § 10 row, QC-20 and QC-25; and `threats.md`, its `## Trust boundaries` line for the test build
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked today. The records state a set the product no longer matches, so the layer-6 check and the security review read an out-of-date set.
- **Where it shows:** `ka-desk-app` now reads macOS's reduced-motion setting through a `reduced_motion` adapter (`products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 13–23), and the test build's scripted setting reads a file behind `#[cfg(feature = "test-bridge")]` (`products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 3 and 10; `reduced_motion/scripted.rs` line 2 calls itself "One of the three places besides the three owners that name `std::fs`"). `src/main.rs` reads a fourth test variable, `KA_DESK_TEST_REDUCED_MOTION` (`products/ka-desk/crates/ka-desk-app/src/main.rs` line 187). QC-12 (`nfdr.md` lines 169–187) lists the adapters without `reduced_motion` and names two test-build `std::fs` exceptions; its § 10 row (line 676) says two. QC-20 (lines 271–274) names two test-build files that name `std::fs`. QC-25 (lines 313–321) lists the entry points without the reduced-motion setting and names "the three `KA_DESK_TEST_*` variables". `threats.md` line 16 names "the three `KA_DESK_TEST_*` variables", and no line names macOS's setting as something that crosses into ka-desk.
- **If a document has to be written:** None. The records are revised by `product-architecture`; `threats.md` was written by the same run (`nfdr.md` RN-32).
- **Answer:** Fold it into `nfdr.md` as a correction: four statements there are now false. QC-12 adds `reduced_motion`, the owner of reading macOS's reduced-motion setting, to its list of adapters, and its *verified by* adds that call (`accessibilityDisplayShouldReduceMotion`) to what the layer-6 test asserts; the test `the_reduced_motion_call_is_named_only_in_reduced_motion` already does. QC-12's test-build `std::fs` exceptions become three, adding the scripted reduced-motion setting inside `reduced_motion`, behind `#[cfg(feature = "test-bridge")]`; its § 10 row says three, and the test `fs_is_confined_and_the_three_test_build_exceptions_sit_behind_the_feature` already names all three. QC-20 names the same three files. QC-25's entry points add macOS's reduced-motion setting, read by the `reduced_motion` adapter, and the test build's variables become four, the fourth (`KA_DESK_TEST_REDUCED_MOTION`) naming the scripted setting's file; its sentence that ka-desk has no other entry point is then true again. The new owner traces to SDD § 3, whose `native-services` row already names reduced motion. No ADR moves: QC-12 is where the current set of adapters is read (RN-27). `threats.md` is not this fold's to change: `product-architecture` writes that file once and after that leaves it byte for byte, so the item's note that the same run revises it does not hold. Its test-build line's "three `KA_DESK_TEST_*` variables" is now false and needs a change that edits the threats file. The release reader needs no line there, because it reads one yes-or-no value from macOS itself and carries no content ka-desk has to distrust. Reasoning in `trail/architecture/self_answer-10.md`. (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.

### 3.2 § 9 does not name the release reader of macOS's reduced-motion setting among what no automated layer reaches
- **Raised by:** PM — 2026-12-10
- **Which record:** `nfdr.md` § 9, the paragraph on what no automated layer reaches
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked. The owner's release check that motion works is the only check that reaches the reader, and § 9 does not say so.
- **Where it shows:** The release reader asks `NSWorkspace` directly (`products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 13–23); every automated test uses the scripted reader, which exists only in the test build. `nfdr.md` lines 623–632 name the bridge's Tauri adapter, the command handlers, the window and the installer as reached by no automated layer, and not this reader.
- **If a document has to be written:** None.
- **Answer:** § 9's paragraph on what no automated layer reaches names the release build's reduced-motion reader, `WorkspaceReducedMotion` in the `reduced_motion` adapter, beside the bridge's Tauri adapter, the command handlers, the window and the installer. Every automated test runs the test build, which wires the scripted reader in its place (`src/main.rs`), and no test may read the machine's own setting (§ 9, the paragraph on a test reading nothing of the machine). It is acceptable outside every layer because it is one call with no branch and no failure, and the layer-6 test keeps that call inside the adapter. The paragraph then says what reaches it: the owner's release check, with ka-desk running and pause off, turns macOS's reduced-motion setting on and sees all motion stop with each state's word kept, then turns it off and sees motion resume (FDR R-60, R-126; SRS AC-12, which is verified by a test and by the owner). The word "motion" in that check today could be read as the pause control alone, so it names the setting. No entry's obligation and no ADR changes. Reasoning in `trail/architecture/self_answer-10.md`. (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.
