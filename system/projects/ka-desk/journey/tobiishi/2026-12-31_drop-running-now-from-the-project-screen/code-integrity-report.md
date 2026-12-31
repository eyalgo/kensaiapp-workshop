# Code integrity report — 2026-12-31_drop-running-now-from-the-project-screen

Integrity: pass

Lane check: medium

Reuse: project_screen (crates/ka-desk-core/src/domain/project_screen.rs) — built to answer: the open project's header, title, lost line and parts, built from its held readings — used to answer: the same, for its one caller in screen/project.rs, which now gets four parts — same meaning
Reuse: stands_part (crates/ka-desk-core/src/domain/project_screen/stands.rs) — built to answer: the lines of Where the project stands and the answers that drew them — used to answer: the same for project_screen, with the change-step answer's group among the groups it returns — same meaning
Reuse: reading_change_line (crates/ka-desk-core/src/domain/project_screen/changed.rs) — built to answer: the withdrawal or return line of the change-step reading, or of the walks reading — used to answer: the change-step reading's own withdrawal or return line, at the change's place (change_place.rs) — same meaning
Reuse: ChangeMarks::mark (crates/ka-desk-core/src/domain/change_marks.rs) — built to answer: the marks of one drawing of the open project, and the ledger after it — used to answer: the same for screen/project.rs, the word beside the change's name now among the marks — same meaning
Reuse: insert_gone (crates/ka-desk-core/src/domain/change_marks/place.rs) — built to answer: where a part's "no longer given" line stands, after the last line its journey answer drew — used to answer: where it stands after the last line its own reading's answer drew, for each reading's line in the part (ChangeMarks::write_onto); for the journey reading the place is the one it had — same meaning
Reuse: Source (crates/ka-desk-core/src/domain/change_marks/snapshot.rs) — built to answer: whose answer drew a group of lines — used to answer: the same, for the change-step answer in Where the project stands and the journey answers in Where the project stands and Walked so far — same meaning
Reuse: PartKey (crates/ka-desk-core/src/domain/view/project.rs) — built to answer: which part of the project view a part is — used to answer: the same, with the four parts, by every part the screen builds, by with_moves when it finds the change's line, and by the page (web/src/bridge/port.ts, web/src/style.css) — same meaning
Reuse: LineStateKind (crates/ka-desk-core/src/domain/view/project.rs) — built to answer: what kind of state word a line carries — used to answer: the same, with a running step's word added, by the mark ledger's comparison (snapshot.rs state_kind, compare.rs), by the step word and by the page's data-state-kind — same meaning
Reuse: Line (crates/ka-desk-core/src/domain/view/project.rs) — built to answer: one line of a part with the lines under it — used to answer: the same, with whether it is given to a screen reader alone, by every place that builds a line (reading_view.rs plain, changed.rs, place.rs insert_gone, the change_marks.rs doc example) and by the page's createLine — same meaning
Reuse: plain (crates/ka-desk-core/src/domain/reading_view.rs) — built to answer: a line with only its key and words — used to answer: the same, for each line of the change in flight and its steps — same meaning
Reuse: with_moves (crates/ka-desk-core/src/domain/scene/moves.rs) — built to answer: which stones move in the view in which their step's mark, or the change's mark, is first given — used to answer: the same for screen/project.rs, reading the change's line from Where the project stands and its steps' own marks first — same meaning
Reuse: createLine (web/src/view/project-view.ts) — built to answer: the DOM of one line of a part, updated as the view changes — used to answer: the same for createLineList, a line given to a screen reader alone drawn with no room, focus or Tab stop — same meaning
Reuse: answered_group (crates/ka-desk-core/src/domain/reading_view.rs) — built to answer: the group of the lines one source's answer drew in one part, in drawn order — used to answer: the change-step answer's group at the change's place, and the journey answer's group with the seed line kept in it while the change stands between — same meaning
Reuse: change_status (crates/ka-desk-core/src/domain/reading_view.rs) — built to answer: where the change-step reading stands — used to answer: which row of the change's place is drawn — same meaning
Reuse: old_mark (crates/ka-desk-core/src/domain/reading_view.rs) — built to answer: the old mark of a held reading — used to answer: the old mark on the change's line — same meaning
Reuse: state_file_line (crates/ka-desk-core/src/domain/reading_view.rs, moved from project_screen/running.rs) — built to answer: a line saying a state cannot be shown, with the state file's path to copy — used to answer: the same, for an unreadable change state or one that is not a change walk — same meaning
Reuse: KeptSteps::shown (crates/ka-desk-core/src/domain/project/kept_steps.rs) — built to answer: the kept steps the held change-step answer draws, in the stones' order, each with its entries and whether it is done — used to answer: the steps a screen reader is given at the change's place, in the stones' order — same meaning
Reuse: KeptSteps::held_back (crates/ka-desk-core/src/domain/project/kept_steps.rs) — built to answer: the done steps the held answer holds back from this drawing — used to answer: the keys of those step lines, so the ledger keeps their marks — same meaning
Reuse: AUDIT_STEP (crates/ka-desk-core/src/domain/scene.rs) — built to answer: the name of the audit step, whose stone names the audit its run names — used to answer: whether a lone running step's line names its run — same meaning
Reuse: words::fill (crates/ka-desk-core/src/domain/words.rs) — built to answer: a template with each placeholder filled by the server's value — used to answer: the change's name line, each step line and each run line — same meaning
Reuse: words::STEP (crates/ka-desk-core/src/domain/words.rs) — built to answer: the words of a step's line — used to answer: the step line's words, and the step's name read back out of them for the word beside the change's name — same meaning
Reuse: words::CHANGE_IN_FLIGHT, CHANGE_IN_FLIGHT_NO_KEY, CHANGE_CANNOT_BE_SHOWN, CHANGE_UNREACHABLE, READING_JOURNEY, CHANGE_STATE_FILE, NO_STEP, STEP_RUN, STEP_DONE (crates/ka-desk-core/src/domain/words.rs) — built to answer: the words Running now drew for the change-step reading — used to answer: the same words at the change's place, as request item 2 names them — same meaning
Reuse: words::CHANGE_STEP_WITHDRAWN and CHANGE_STEP_BACK (crates/ka-desk-core/src/domain/words.rs) — built to answer: the change-step reading's withdrawal and return words — used to answer: the same, at the change's place — same meaning
Reuse: Stamper::stamp (crates/ka-desk-core/src/domain/change_marks/snapshot.rs) — built to answer: a new mark's identity and the moment it was first shown — used to answer: the identity and first moment of the word beside the change's name — same meaning
Reuse: mark_key (crates/ka-desk-core/src/domain/change_marks/place.rs) — built to answer: the key of a mark from its stamp — used to answer: the key of the word's mark — same meaning
Reuse: age_words (crates/ka-desk-core/src/domain/age.rs) — built to answer: the age words of a mark — used to answer: the age the word beside the change's name reads — same meaning
Reuse: Compared.left (crates/ka-desk-core/src/domain/change_marks/compare.rs) — built to answer: whether a line the group drew last, at any depth, has left — used to answer: whether that reading's "no longer given" line is drawn — same meaning
Reuse: .announcer rule (web/src/style.css) — built to answer: text hidden from sight and not from a screen reader — used to answer: the step lines given to a screen reader alone; the rule is a style, not a live region (UX-A9) — same meaning
Reuse: html:has(.project-view) overflow-anchor rule (web/src/style.css) — built to answer: a notice above the reading does not shift the owner's scroll (UX-I11) — used to answer: the same, on the body too, where the change's mark in Where the project stands moved the narrow window — same meaning

**What the lane check rests on.** Read by full, then medium, then small, against the request and the actual diff of the branch.

- **Full ruled out.** No decision about what is delivered is open: items 1 to 8 and the governing records named in the request (SRS FR-24 to FR-26, FR-75, FR-76, AC-34; CONTENT.md, *A kept step*; DESIGN.md, *The change in flight*) settle every word, place and case. The request hands one choice to the developer, how the view record marks a line as not drawn, and the developer recorded it (a bool `unseen` on the line). The developer's other recorded choices sit inside edited pieces: the word kept as the change line's mark, the "no longer given" line kept per reading, the stone's movement by its own step line first, the grid's rows and the body's scroll anchoring. The one choice a person sees, the walks reading's withdrawal and return lines leaving the body, is settled by item 7 and FR-76 ("The header's words (FR-32) are all the screen says of it"), and the header's marks still follow that reading. Nothing touches saved data or its format, security, sign-in or credentials, concurrency or timing: the ages, the reading interval and the settings file are as they were. Each added piece has a piece to copy (below).
- **Medium.** What the page shows changes: four parts, the change in flight in Where the project stands, step lines for a screen reader only, and one word beside the change's name.
- **Clause 2.** Every developer choice is recorded in the closing marker's Developer Review Notes and sits inside the request's bounds. The review's own fix to the step word (below) stays inside the step word's piece and changes nothing outside it.
- **Clause 3.** No false premise found late. The review checked the request's account of the code at the base (five parts built by project_screen; running_part drawing the change, its steps and every walk; Where the project stands drawing nothing of the change; the stones' movement found through Running now's marks in scene/moves.rs; one removal line kept per part in place.rs) and found each true. The Developer Review Notes record no correction.
- **Clause 5.** No repair was made along the way. Stage 6's writes, QA's work and the restores were judged apart and fail no clause.
- **Clause 6.** The governing records were read for the places the diff touches: CONTENT.md *A kept step* (done only on its evidence; "One of several parallel runs of the step leaves while another is still given: the step stays running"), DESIGN.md *The change in flight* and RN-21, SRS FR-76 and DR-4. The request carries each; the one place the code fell short of them is the finding below, fixed here.
- **Edit, part (a).** Edited pieces, before and after, with their tests: project_screen (five parts → four; project_screen/tests/change_place.rs, state_and_parts.rs); stands_part (station, seed, finish → station, change, seed, finish, with the change standing when the journey reading is not given; tests/stands.rs, change_place.rs); reading_change_line (both newer readings → the change-step reading alone; change_place.rs); the mark ledger's removal line (one per part → one per part and reading; change_marks/tests/header_and_ends.rs); insert_gone (end of Running now or after the journey's lines → after its own reading's lines; change_marks/tests/change_in_flight.rs); with_moves (Running now's change line, change mark first → the change line in Where the project stands, the step's own mark first; scene/moves/tests.rs, desk/tests/change_marks/moves.rs); Line and LineStateKind (an `unseen` flag and a running word added; view/tests.rs, web/tests/ui/change-place.test.ts); the page's createLine and grid (web/tests/ui/project-view.test.ts, frame.test.ts, reflow-and-contrast.test.ts).
- **Edit, part (b).** The change's lines move from Running now to Where the project stands; the walk lines go; the stones' movement reads the change's lines in their new place. The move of place decides nothing alone, and no effect is left unanswered.
- **Edit, part (c).** Every caller was read at the branch head: project_screen and with_moves each have one caller, screen/project.rs; stands_part, project_screen; reading_change_line, change_place.rs; insert_gone and write_step_word, ChangeMarks::write_onto; createLine, createLineList; every place that builds a Line is listed in its Reuse line above; the state kind is read by snapshot.rs and compare.rs as before. Each use is named by the request's list of what pins the old state, and the request lists the test expectations that change.
- **Edit, part (d).** Each use still gets the meaning it needs; every Reuse line above reads the same meaning.
- **New piece, part (a).** The word beside the change's name (change_marks/step_word.rs) copies the header's own mark: words with an age from the same ledger, stamped by Stamper, keyed by mark_key, tested as header_and_ends.rs tests the header's (tests/step_word.rs). The change's place (project_screen/change_place.rs) copies Running now's change lines, which it replaces, and their tests (tests/change_place.rs). The lines given to a screen reader alone copy the `.announcer` rule.
- **New piece, part (b).** Each new file sits in the part and folder of the piece it copies (`project-view`, in crates/ka-desk-core; `view-renderer`, in web). No area is new.
- **New piece, part (c).** Nothing needs registering but the public-items list, which changed with the public items (tests/architecture/core-public-items.txt). The review's fix adds no public item.
- **New piece, part (d).** Each function or rule the new pieces reuse is read in a Reuse line above, and each answers the question it was built for.

## Deferrals

None. The newest closing marker (`developer: 2026-12-31_drop-running-now-from-the-project-screen — implementation complete`) carries no `Deferred:` line. A medium change has no plan, so the four deferral checks are not run on it.

## What was reviewed

The code the change committed on its branch under products/ka-desk, from the merge base with main (35c39265) to the developer's closing marker (e9e5110c): the core crate's project screen (project_screen.rs, stands.rs, changed.rs, the new change_place.rs, the removed running.rs), the view record (view.rs, view/project.rs, reading_view.rs, words.rs), the mark ledger (change_marks.rs, place.rs, snapshot.rs, the new step_word.rs), the scene's moves (scene/moves.rs), the page (web/src/bridge/port.ts, web/src/view/project-view.ts, web/src/style.css), and every test the change added or edited beside them. QA's scenarios under .behave are QA's, and were not reviewed as code here.

## The intent it was checked against

change_request.md (medium lane, its Request, items 1 to 8, its Proof and what must not be weakened), with the records it names as settled: CONTENT.md § Item updates, *A kept step*; DESIGN.md *The change in flight*; SRS FR-75, FR-76, DR-4. No change_spec.md or tl_instruction.md exists on a medium change. docs/fdr.md was read only where the request cites it.

## The tests added or fixed

Added, in crates/ka-desk-core/src/domain/change_marks/tests/step_word.rs:

- `one_of_several_parallel_runs_leaving_keeps_the_word_calling_its_step_running`, from item 5 ("A drawn word that calls a step running goes when that step is no longer given") and CONTENT.md's "One of several parallel runs of the step leaves while another is still given: the step stays running". Two audit runs give "audit running"; one leaves; the word stays, aged, and the run that left still gives its "no longer given" line.
- `a_step_the_word_does_not_call_running_leaving_keeps_the_word`, from the same sentence of item 5: the word goes only when the step it calls running is no longer given, so a step it does not name leaving leaves "build running" standing.

No existing test was found to assert the code's behaviour against the intent, so none was fixed.

## The finding

One bug, found and fixed.

- **The word beside the change's name went away when any line left.** step_word.rs kept the word only while no line of the change-step group had left (`!(left && word.running)`), so one of several parallel audit runs ending, or any other step leaving, took away a word whose running step was still given. Item 5 and CONTENT.md say it goes only when that step is no longer given, and a step with a parallel run still given stays running. The red commit (d9be86f7) holds the two tests failing against the code as built. The fix keeps the names of the steps the word calls running and keeps the word while each of them still has a step line under the change; the `left` argument is gone from `step_word::after`.

Everything else the request asks for already had a correct test and passed: each row of item 2, each line of item 3, the screen reader's step lines (five audits at once included), the stones' movement with motion on and stopped, a running walk that is not the change's own, markup kept as plain text, and the four parts at the sizes the request names.

Tests run before and after the fix, by the card's runner from the product's change worktree:

- `cargo test --locked -p ka-desk-core --lib step_word`: 10 passed, 2 failed before the fix; 12 passed after.
- `cargo test --locked -p ka-desk-core --lib`: 618 passed after the fix.
- `cargo test --locked -p ka-desk-core --doc change_marks`: 7 passed.
- `cargo test --locked -p ka-desk-app --test journey_recovery`: 3 passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo fmt --all --check`: clean.

The fix touches no TypeScript, so no web test was run again. The close runs the whole suite.

## Calls made

1. **What "that step is no longer given" means for a step with parallel runs.** Item 5 says the word goes "when that step is no longer given"; it does not say how a step with several runs counts. Readings weighed: the step is gone once any of its runs leaves, or the step is given while any of its runs is. Taken: the second, because CONTENT.md § *A kept step* says so in as many words ("the step stays running"), and that reading keeps the content rule meaning what it says. The document is CONTENT.md, the Content Manager's, with the request the PM's. If either rules the other way, the word would go as soon as one parallel run ends, and the first new test would flip.
2. **How far the fix goes.** Readings weighed: keep the `left` signal and add a check of which step left, or drop `left` and check only whether each step the word calls running still has a line. Taken: the second, the smaller change that answers item 5's sentence directly. A step called running can leave only as a line that left, so nothing the old check caught is lost. The document is the request, the PM's.

## Placement

Parts table read: docs/SDD.md § 3. Each piece of new logic was walked to its owning part:

- The change's place and its lines (project_screen/change_place.rs) and the step word (change_marks/step_word.rs, place.rs write_step_word): `project-view`, which owns "the project view's renderable view records" and "the line beside the change's name for the change's own walk". Already there.
- The stones' movement (scene/moves.rs): `project-view`, which owns the stones' step records. Already there.
- The unseen line's drawing, the grid and the ink rule (web/src/view/project-view.ts, web/src/style.css): `view-renderer`, which owns keyed DOM updates and screen-reader announcements. Already there.
- The view record's shape (web/src/bridge/port.ts): `surface-bridge`, which owns typed view delivery. Already there.

Nothing was moved, so no placement commit was made.

## Split

None. Every production file the change touched ends within its 400-line budget (the largest, crates/ka-desk-core/src/domain/change_marks.rs, at 334 lines), and every test file within its 800-line budget (the largest, web/tests/ui/motion.test.ts, at 791). The review's own edits leave step_word.rs and tests/step_word.rs within budget. The size guard and the moved-tests check, run over the branch, listed no line.

## Language resolution

- Rust and TypeScript, declared in project.md `Languages:`, step 1 of the resolution chain.
- Rust packet opened: README.md router, toolchain.md, layout.md, quality_gates.md, conventions.md, errors_logging.md, testing.md, environment.md. TypeScript packet opened: the same seven concern files. Read beside them: arch_defaults.md, testing_doctrine.md and developer_standards.md.
- Held against the change: one job per file within budget (both conventions.md files, § *File and function budget*); a closed set as an enum in Rust and a union in TypeScript (`LineStateKind`, `PartKey`); layer-1 tests in the child `tests.rs` files beside their modules (rust/testing.md); the clippy `-D warnings` and rustfmt gates (rust/quality_gates.md). The change's domain code reaches no machine resource and builds no collaborator, and its unit tests touch nothing real, so no repair under arch_defaults.md § *Dependency Graph Rules* or testing_doctrine.md § *A unit test hands its unit fakes and touches nothing real* was owed.
