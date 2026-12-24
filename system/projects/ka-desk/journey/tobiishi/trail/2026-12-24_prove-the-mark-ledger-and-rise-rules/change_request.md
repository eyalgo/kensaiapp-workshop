# Change request — 2026-12-24_prove-the-mark-ledger-and-rise-rules

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain
(`core/launchers/change/launcher.sh <project>` → `core/tools/chain_development.py`) carries
through the pipeline. Lives at `system/projects/<name>/journey/tobiishi/<key>/change_request.md` (`<key>` =
`<YYYY-MM-DD>_<slug>`). The PM writes this when opening the Tobiishi, through `tobiishi-open`; `development-specs`
reads it as the pipeline's first input — it does **not** coin the key or scan a queue. **No `Project:`
field** — the project is implied by which project's `journey/tobiishi/` this sits in.*

---

**Request:** Give each rule of ka-desk's change marks a test that fails when that rule alone is taken out. Today the marks work, but for two entry points nobody has shown that the tests would notice if one rule were removed. The implementation audit of `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live` found this (`system/projects/ka-desk/journey/tobiishi/trail/2026-12-10_mark-every-change-of-state-live/flow_findings/development-implementation.md`, its second finding). The open station has carried it since (`ka-desk · shukuba · 2026-12-08_look-and-read`, its 2026-12-14 note and every note after: "the rule-discrimination evidence for the core's ledger and line-rise rules"). The header's own rules are not in scope: the same audit found their evidence in place.

The rules, each separately removable, are these.

*In the core's ledger, `ChangeMarks::mark` and the helpers it calls (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs`, lines 168–230):*

1. **The ledger starts over for another project.** `for_project` (lines 207–220) hands back an empty record when the instance folder or the project name differs from the one last shown. Without it, project B's lines would be compared with project A's record.
2. **Mark keys keep counting across that switch.** `for_project` keeps `issued` (line 217), so a mark key handed out for project A is never handed out again for project B. Without it, a new mark on B could carry a key the page last drew for A, and the page would not rise it.
3. **A lost drawing marks nothing and changes no record.** `mark` returns the parts unmarked and the ledger as it was when `drawing.lost` is set (lines 171–178).
4. **Each answer is compared only with its own earlier answer.** A group is found by part and source together (`record`, lines 223–228). Without the source in that match, an answer from one reading would be compared with lines another reading drew, and would mark or remove lines it never gave.
5. **The first drawing of a group marks nothing** (`record`, as its doc line at line 222 says).

*In the page, `products/ka-desk/web/src/view/project-view.ts`:*

6. **A change line rises only after the list's first drawing** (`hasDrawn`, lines 132–133).
7. **A change line drawn again after a loss does not rise.** It rises only when its key was not among the keys the list drew in its last update that was not lost (`!lastKeys.has(line.key)`, line 132).
8. **A lost update does not replace those keys** (`if (!isLost) lastKeys = present;`, line 140).
9. **A mark rises only when its key was nowhere on the view just before**, so a mark that only moved to another line stays still (`onNewMark`'s `shownMarks` check, lines 208–210, and `shownMarks` set from the whole view, line 230).

For each of the nine rules, the change shows a case that fails when that rule alone is removed and passes when it is put back. Where a case already on `main` does that, the change names it and records the removal it was measured against, and adds nothing for that rule. Where a case is missing, the change adds one. Where no case can tell a rule apart, the change records why. The developer records every removal it tried, the case that failed and the rule restored, in its closing record's review notes, as `ka-desk · tobiishi · 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules` did.

Rust cases go in the existing child test files under `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/tests/` (or `change_marks/tests.rs`), with explicit `Moment`s, as those files already do. TypeScript cases go in `products/ka-desk/web/tests/ui/change-marks.test.ts`, which imports the view's existing public surface. A test file stays within 800 counted lines (`<CORE>/doctrine/engineering/languages/rust/conventions.md` line 120, `<CORE>/doctrine/engineering/languages/typescript/conventions.md` line 117). `change-marks.test.ts` is at 731 lines, so cases that would carry it past 800 go in a new test file beside it, under `web/tests/ui/`.

What must not be weakened: no production file changes, and no existing test is edited to pass. A case that goes red against the code on `main` means a rule does not hold as written here: that is a finding to record, never a fix to make in this change. Nothing on the screen asks for a move or sends an answer, and the app writes no journey file. No project list is worked out from folders, and no state is judged from a folder's files. What the server does not give is never shown as empty or as a guess. Every committed Behave scenario still passes through the test build at the close.

The test that shows it done: every case added passes on `main`'s code, `cargo test -p ka-desk-core` and `pnpm --dir web exec vitest run` pass from `products/ka-desk`, and the closing record lists, for each of the nine rules, the case that fails without it, or why none can.

Not in this change, and still the station's own: the owner's remarks on the panels, the owner's real-Mac sign-off, and any check of item 8 (reflow and offline typefaces) or of QC-36's warning lines.

**Category:** refactor   <!-- set by the PM; refactor only when Behaviour is preserving, feature only when it is changing -->
**Behaviour:** preserving   <!-- set by the PM; changing if the FDR-level contract (the behaviours the suite pins, or for a product with no code what its documents state), any public name, or what one accepts or returns changes or is added to; touching nothing existing does not make a change preserving — and, for nfdr, if what an enforcement command reports changes: a check that gains a rule, a new check, or a new CI job is changing even where no product behaviour moves -->
**Lane:** small   <!-- set by the PM at open: small only when all six clauses of `<CORE>/doctrine/flow/development_flow.md` § The small lane hold together, medium only by the rule of `<CORE>/doctrine/flow/development_flow.md` § The medium lane, full otherwise; the chain reads the first word, and every value but small or medium walks the full lane -->
**Classified because:** the station's line "the rule-discrimination evidence for the core's ledger and line-rise rules", which is test-only work: the cases pin behaviour the product already has and touch no production file, so they add a check and no behaviour (`<CORE>/doctrine/flow/change_classification.md` lines 37–38, characterization tests in a preserving change). Small because all six clauses hold: (1) tests only, with each case's rule named; (2) every rule a case checks is named with its place, and only the cases' mechanism is left to the developer; (3) each rule's place was read on `main` at the lines given; (4) no production code and no new module, a new test file at most; (5) no saved data, no timing and nothing of security; (6) the file-length rule for the test files is carried, and no product document asks more of test files under these places.
**Size:** not shown — no plan exists yet, and before one the measure has no task to read. Estimate: 2 to 4 test files, at most one of them new, mostly added lines, no production file. Set beside the like sealed change `ka-desk · tobiishi · 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules` (3 files, 1 new, +102 −68, tests for two motion rules), it is larger in cases (nine rules over two languages) but not clearly bigger in kind or files, so it stays whole. Its largest piece is the set of nine discrimination checks, which lands whole because the station's line asks for the evidence of both entry points together.

**Sealed:** 2026-12-24 — accepted; merged to `main` via `--no-ff`.
