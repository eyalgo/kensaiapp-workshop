# Code integrity report — mark the header when the walks reading goes or comes back, and keep the journey reading's lines through the same project opened again

Integrity: pass

**Change:** ka-desk · tobiishi · 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen
**Mode:** workflow, full lane
**Reviewed at:** first review, the change branch at 625ba2d9, closing marker 449c0f42; second review, the
repair e9d42829..37434488, closing marker 37434488

**Two reviews stand in this file, and the verdict above is the second one's, over both.** The first review is
kept as it was written, from *Deferrals* to *Language resolution*. Its sentence "No bug in the code" was
written before the close found the bug that 5152c8c4 and e15685d5 repair. The second review is the last
section, *Second review: the repair of the header's old mark*.

## Deferrals

None. The newest `developer: 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen — implementation complete`
marker (449c0f42) carries no `Deferred:` line, so there is nothing to check.

## What was reviewed

Every production file and test file the change's code commits touched under `products/ka-desk`:

- core, `crates/ka-desk-core/src/domain/`: `domain.rs`, `change_marks.rs`, the new
  `change_marks/header.rs`, `project.rs`, `project/reading_changes.rs`, `project_screen.rs`,
  `screen/project.rs`, `words.rs`, `desk/opening.rs`, and the public-item list
  `tests/architecture/core-public-items.txt`;
- core tests: `change_marks/header/tests.rs`, `change_marks/tests.rs`,
  `change_marks/tests/header_and_ends.rs`, `project/reading_changes/tests.rs`, `project/tests.rs`,
  `project_screen/tests/state_and_parts.rs`, `project_screen/tests/change_lines.rs`,
  `desk/tests/change_marks.rs`, `desk/tests/change_marks/header.rs`,
  `desk/following/tests/withdrawal.rs`, `desk/opening/tests.rs`, `desk/opening/tests/kept_changes.rs`;
- web: `src/view/header.ts`, `src/view/project-view.ts`, `tests/ui/change-marks.test.ts`,
  `tests/ui/project-view.test.ts`.

The Behave scenarios under `.behave/` are QA's red and are run by the close, not here.

## The intent it was checked against

- `tl_instruction.md` — Tasks 1 to 9 and each task's `#### Behaviours to verify`, the primary intent.
- `change_spec.md` — CP-592 to CP-611 and the Locked Answers, Gaps 1 to 13.
- `change_design.md` — § 3's four sub-jobs, § 4's hints, and § 5's test rows and *Rule-implied edges*.
- `change_text.md` — the two header mark templates, which `words.rs` holds verbatim.
- `docs/fdr.md` exists. It was read only where the spec cites it, and it settled no question here.

## Tests added or fixed

1. **Added**, `crates/ka-desk-core/src/domain/change_marks/header/tests.rs`:
   `a_second_withdrawal_seen_with_no_view_of_its_return_between_gives_a_new_withdrawal_mark`. CP-593
   says "Each withdrawal and each return gives a mark that is new in that view". Design § 5's
   *Rule-implied edges* says "A second withdrawal after a return gives a new mark, even where the
   ledger saw no view between them", and names the "each change new" cases as its cover. Those cases
   alternate withdrawal, return and withdrawal, so each fresh change differs from the last in its kind
   as well as its number. A freshness check that compared the kind alone passed every committed test.
   The new test draws withdrawal 1, then withdrawal 3 with no view of return 2, and asserts a
   withdrawal mark with a new stamp. Proved by mutation: with the freshness check changed to compare
   the change's kind only, this test fails and the other 19 header tests pass. The production file was
   restored byte for byte before anything was committed.
2. **Strengthened**, same file:
   `a_return_while_the_words_are_not_from_an_answer_leaves_the_withdrawal_mark_standing` now also
   asserts that no stamp was given out (`issued` stays 1). Task 2's behaviour line says such a return
   "keeps the withdrawal's stamp and takes nothing". The test checked the stamp and not "takes
   nothing". A stamp given out and not drawn would put a key in `first_given` that no mark carries.
3. **Fixed, and the developer's case kept under a name that says what it proves**,
   `web/tests/ui/change-marks.test.ts`:
   `a_header_mark_drawn_again_in_a_view_with_a_new_open_serial_has_no_animation`. Task 8 and design
   § 5 B1 give it as "The same project named again, `mark-3` again in a view with a new
   `open_serial`", Example CP-595 row 1. The developer's test drew a view with no mark between the two,
   so the plain reopening was proved nowhere. It now draws `mark-3`, then `mark-3` with
   `open_serial: 2`, and asserts the words and no animation. The developer's sequence stays as
   `a_header_mark_drawn_again_after_a_view_with_no_mark_and_a_new_open_serial_has_no_animation`, every
   assertion unchanged.
4. **Fixed, the same way**, `web/tests/ui/project-view.test.ts`:
   `a_return_line_drawn_again_in_a_view_with_a_new_open_serial_has_no_animation`. Design § 5 B2 gives
   it as "A return line standing, then a view with a new `open_serial` drawing it again → no
   animation", Example CP-599 row 3. The developer's test drew a lost view between the two. It now
   draws the return line, then the same key with `open_serial: 2`, and asserts the words, full opacity
   and no animation. The developer's sequence stays as
   `a_return_line_drawn_again_after_a_lost_view_with_a_new_open_serial_has_no_animation`, every
   assertion unchanged.

Every other test the change wrote matches its behaviour line in `tl_instruction.md` and was left as
it stands. The two Gap 10 tests were renamed and changed exactly as Task 5 and design § 5 say, and they
keep every other assertion they held.

## Runs

- `cargo test --locked -p ka-desk-core --lib -- domain::change_marks domain::project domain::desk domain::project_screen domain::screen`,
  from the product's change worktree: 382 passed, 0 failed.
- The mutation run above: `cargo test --locked -p ka-desk-core --lib -- domain::change_marks::header`,
  19 passed and 1 failed, the new test. Restored, then the module run above was green.
- `pnpm exec vitest run tests/ui/change-marks.test.ts tests/ui/project-view.test.ts`, from `web/`:
  2 files, 59 passed.
- `pnpm exec tsc --noEmit` clean; `pnpm exec oxlint --type-aware --deny-warnings` on the two test files
  exit 0; `pnpm exec oxfmt --check` on them clean; `cargo fmt --all --check` clean.
- The card's whole `Test command:`, clippy over the workspace, Playwright and Behave were not run. They
  are the close's.

## The finding

No bug in the code. Every behaviour the intent names is built as it says, and every red test the
review wrote or corrected is green on the code as it stands. Nothing was moved and no file was split.
The finding is in the tests: the four entries above, where a test proved less than its behaviour line
says. One of them could have passed over a wrong freshness check.

What was checked and holds, with the reading behind it:

- **The header record** (`change_marks/header.rs`) follows design § 4's six-step order. A fresh change
  is a `LatestChange` unequal to the one last taken, number included. A withdrawal stamps at once on
  any words. A return stamps only on `FromAnswer` and otherwise stays untaken while the withdrawal mark
  stands. With no fresh change, CP-505's comparison runs against the last answer words, or, before any,
  the last `NotGiven` words. `Unread` leaves those alone. `Updated` is drawn only beside answer words,
  and a walks mark beside any words.
- **Numbering and the ledger stay in step.** `ReadingChanges` is rebuilt in one place only,
  `desk/opening.rs` `reading_changes_at_opening`, which keeps the same project's track and its count.
  The ledger keeps its header record for that same project too (`for_project`), and resets both on a
  switch. So a kept `taken` cannot meet a restarted count. `issued` survives a switch, so a mark key is
  never given twice in a launch.
- **The journey change kept** (`OpenProject::keep_journey_change`, called in `open()` before
  `apply_journey`): a kept return keeps its moment, and a kept withdrawal is marked returning, so the
  opening's answer turns it into `Back(now)` through the one existing rule. While the opening's read
  is in flight the outgoing project is still the session's, so its withdrawal line is what the
  in-flight view draws, as CP-597 asks. `kept_changes.rs` asserts both views.
- **The page.** `header.ts` no longer hands `undefined` to the `ChangeMark`, so the key it remembers
  outlives a view with no mark. Controls rebuilt after another screen are a first drawing and do not
  rise. `project-view.ts` remembers the keys of the last view that was not lost, and compares an
  arriving `marks_change` line against them. In a run of views that are not lost, that set is the keys
  drawn just before, so today's rule is unchanged there. The rise is still started only through
  `motion.rise`.
- **The words.** `HEADER_MARK_WITHDRAWN` and `HEADER_MARK_BACK` match `change_text.md` byte for byte.
  The CP-598 word tests pass on them.

## Calls made

1. **Whether a "new open serial" test should hold a view between its two drawings.**
   - *The question:* the plan's behaviour lines for B1 and B2 name the reopening only. The developer's
     two tests put a view with no mark, or a lost view, between the drawings. Does a test that proves a
     longer path count as proving the plan's case?
   - *The readings weighed:* (a) leave the tests as written, since they assert the right outcome; (b)
     change them to the plain reopening and drop the developer's sequences; (c) give the plan's name to
     the plain reopening and keep the developer's sequences under names that say what they prove.
   - *The one taken:* (c). The plan's sentence describes the core's real reopening, where the view
     after the opening carries the same key with the next view and nothing between, as
     `a_header_mark_stays_through_the_same_project_opened_again` and
     `a_kept_return_stands_through_the_same_project_opened_again` show from the core's side. No test
     proved that path on the page. The developer's sequences are real paths too, the lost one most of
     all, and keeping them costs nothing.
   - *Whose document:* the Tech Lead's `tl_instruction.md`, Tasks 8 and 9.
   - *If ruled the other way:* the two added tests can be dropped with no effect on the code. The
     renamed ones keep their assertions.
2. **Whether a test that design § 5 says is "covered" is actually covered.**
   - *The question:* the design names the "each change new" cases as cover for a second withdrawal
     with no view of the return between. Is the design's word enough?
   - *The readings weighed:* (a) take the design's word; (b) check whether a wrong freshness check
     would pass the committed cases.
   - *The one taken:* (b), and the mutation run settled it: a kind-only check passed every committed
     test. The test was added (entry 1 of *Tests added or fixed*). The code already compares the whole
     change, so no code moved.
   - *Whose document:* the Architect's `change_design.md` § 5 *Rule-implied edges*.
   - *If ruled the other way:* the test stays as a guard; it asserts only what CP-593 says.

## Placement

The parts table is `products/ka-desk/docs/SDD.md` § 3. Each piece of logic the change's code commits
added, walked against it:

| Logic | File | Owning part | Result |
|---|---|---|---|
| `LatestChange`, the per-track count and `ReadingChanges::latest` | `project/reading_changes.rs` | `project-view` (freshness) | already there |
| `HeaderWords`, `MarkKind`, `HeaderRecord::mark_for` | `change_marks/header.rs` | `project-view` (header priority) | already there |
| `template_of` and the ledger's hand-off to the header record | `change_marks.rs` | `project-view` (renderable view records) | already there |
| the two header mark templates | `words.rs` | `project-view` | already there |
| `ProjectScreen.state_unread` | `project_screen.rs` | `project-view` | already there |
| `header_words` and `walks_change` read from the project | `screen/project.rs` | `project-view` | already there |
| `OpenProject::keep_journey_change` | `project.rs` | `project-view` (freshness) | already there |
| the carry in `open()` and its `same_project` lookup | `desk/opening.rs` | `desk-dispatch` (hands the project its own carry, as for `reading_changes`) | already there |
| the remembered header key surviving a view with no mark | `web/src/view/header.ts` | `view-renderer` (keyed DOM updates) | already there |
| the line list's remembered keys of the last view not lost | `web/src/view/project-view.ts` | `view-renderer` (keyed DOM updates) | already there |

Nothing was moved, so there is no placement commit. No logic was found with no owning part.

## Split

none. Every touched file ends within its language's budget (400 counted lines for a production file,
800 for a test file, in both Rust and TypeScript). The largest are `web/tests/ui/change-marks.test.ts`
at 731 lines after this review, `desk/tests/change_marks.rs` at 665, `desk/opening/tests.rs` at 640,
and among production files `words.rs` at 307, `change_marks.rs` at 296 and `project.rs` at 287.

## Language resolution

- **Rust** and **TypeScript**: step 1 of the resolution chain, the project card's
  `Languages: Rust, TypeScript`.
- Rust packet opened, `rust/README.md`, with all seven concern files read: `toolchain.md`,
  `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md`,
  `environment.md`.
- TypeScript packet opened, `typescript/README.md`, with all seven concern files read, the same
  names.
- Read beside them: `languages/README.md`, `languages/developer_standards.md`, `arch_defaults.md`,
  `testing_doctrine.md`.

What the bar found:

- Collaborators: no unit the change wrote or edited builds its own collaborator. The header record is
  handed its `Stamper`, the ledger and the opening work on values, and the web views take `surface`
  and `motion` as parameters. No unit test touches a real resource. The core tests use pure values or
  the `mockall` mocks of `DeskPorts`. The web UI tests are layer 4 in Vitest Browser Mode over the mock
  bridge.
- `rust/conventions.md`, "A value with a closed set of possibilities is an `enum`": `HeaderWords` and
  `MarkKind` are enums, and the template is picked by an exhaustive `match`.
- `typescript/conventions.md`, a boolean "reads as a claim about the subject": the new parameter is
  `isLost`.
- `rust/layout.md` and `rust/testing.md`: the new child modules `change_marks/header.rs`,
  `header/tests.rs`, `desk/opening/tests/kept_changes.rs` and `desk/tests/change_marks/header.rs` use
  the non-`mod.rs` spelling, with layer 1 in child files.
- File budgets: see *Split*.
- No packet departure was found, so `deferred_decisions.md` gains no entry from this step.

---

# Second review: the repair of the header's old mark

**Reviewed at:** 37434488, the diff e9d42829..37434488: 5152c8c4 (the red tests), e15685d5 (the fix) and
37434488 (the closing marker). Reviewed by a session that wrote none of it, on Claude Opus 5.6.

**Outcome:** the repair is right and complete for what the close found. No code and no test was changed.
Two behaviours older than this change are reported below and left, one of them for a ruling. Neither holds
the walk.

## Deferrals (second review)

None. The newest closing marker, 37434488, carries no `Deferred:` line.

## What was reviewed (second review)

Under `products/ka-desk/crates/ka-desk-core/src/domain/`: `project_screen.rs`,
`project_screen/tests/state_and_parts.rs` and `desk/tests/change_marks/header.rs`. Read with them, because
the rule rests on them: `project.rs`, `reading_view.rs`, `project_screen/running.rs`, `desk/opening.rs`,
`desk/following.rs`, `screen/project.rs`, `change_marks/header.rs`, and on the page `web/src/view/header.ts`.

## The intent it was checked against (second review)

- This change's CP-594 and its Example, CP-595, CP-601, and Locked Answers Gap 6. `change_text.md` adds no
  string that bears on the old mark.
- FDR R-50 and R-102; UXD UX-S2, UX-I17 and UX-I18.
- The sealed rules it builds on: CP-73 and CP-88 to CP-92 of
  `2026-12-09_open-a-named-project-and-read-it-live`, and CP-114 and Locked Answers Gap 3 of
  `2026-12-09_keep-the-project-view-truthful`.

## The rule in every state (second review)

`old` is now `lost || (offers.walk_states && project.walk_states.old)`. It feeds two things only: the
header's "Old" (`ProjectScreen.old`, drawn by `header.ts`) and the choice of the window title's template.
The parts, the scene, the lost line and the header's mark do not read it.

| State | Header and title | Right by |
|---|---|---|
| Connected, reading held | its words, not old | CP-88 |
| Connected, the latest walks answer refused or unusable | the held words, old | CP-89, as before the repair |
| Connected, reading unread or withdrawn, whatever is held | "State cannot be shown yet", not old | CP-73, CP-88 |
| Lost, reading held | the held words, old | R-102, CP-89, as before the repair |
| Lost, nothing held: opened, or opened again, before its walks were read or while withdrawn | "State cannot be shown yet", old | UX-I17, CP-595; **the repair** |
| The server answers again | not old once the walks are read, or at once where they are unread or withdrawn | CP-92 |
| Another project opened, then its server lost | not old, then old | CP-89; a new `OpenProject` starts with no loss |

**The doc comment's claim holds.** `OpenProject::new` has one caller outside tests, `open` in
`desk/opening.rs`, reached only from `Answer::Read`. An answer from an older server process is dropped before
it, so `apply_journey` always lands that answer. A held value is replaced and never cleared, and while the
server is lost `status` draws the held journey whether or not it was still offered. So an open project whose
server is marked lost always has an old journey reading on screen.

## Tests added or fixed (second review)

None. The four tests the repair added state the intent and were left as they stand.

- **They fail without the fix, for the stated reason.** With only the fix put back to the old rule in a
  throwaway clone, 491 pass and 3 fail: the two desk cases and
  `a_lost_server_marks_the_header_and_the_title_old_with_no_walks_reading_held`. In each, the words are right
  and only the old mark is missing.
- **The fourth is a real guard.** With the offer check dropped (`lost || project.walk_states.old`), only
  `a_server_not_lost_marks_nothing_old_while_the_walks_reading_is_unread_or_withdrawn` fails.
- **Two more wrong rules are caught.** `lost` alone fails 2 tests, and `lost || !offers.walk_states` fails 8.
- **They do not pin the implementation.** The same rule written another way passes all 494. The tests assert
  the header, the title and the mark, never which field was read.

## The finding (second review)

**No defect of this change is open.** The bug the close found is fixed at its cause.

**Older than this change, reported and left:**

1. **Low to medium, needs a ruling: a lost server turns "State cannot be shown yet" into "Walk running" with
   "Old".** A walk was running, `read_walk_states` was withdrawn, the project was not opened again, and then
   the server was lost. A probe test, not kept, gave the same result on this branch and on `main` at
   5d4d6a19. When the server answers again the header goes back to "State cannot be shown yet". See *Calls
   made (second review)*, 1.
2. **Low: a server lost during the reading an opening makes is not shown as lost until the next tick.** Until
   then the project already open shows no "Old", and "Walk running" reads "State cannot be shown yet". `lose`
   in `desk/opening.rs` records the loss on the connection and not on the open project. The next tick, half a
   second later when nothing delays it, either marks the project lost or has the server back. Confirmed by a
   probe test on this branch. Those lines are the same on `main`. The whole view is affected, not the header
   alone, and it belongs to opening a project (CP-91), so it was not folded into this repair.

**For the close to know: two scenarios have each failed once and then passed.**

- `ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature`:137, one of the two that
  halted the walk, failed once in this review and then passed six times out of six. It failed at an earlier
  step than the halt did, "the header's mark's age went from …": the mark was missing for 44 frames.
  ka-desk's own system log holds one `journey_server_lost`, `category=no_answer`, at the time the mark was
  being watched. So the scripted server missed the 5-second deadline once, and no header mark is drawn while
  the server is lost (CP-595). The product did as its rules say. The repair touches neither the mark nor the
  deadline. The same failure at the close, with the same log line, would be this and not the bug repaired
  here. Why the scripted server was slow was not established. The machine was under load, and compiling
  beside the scenario on purpose did not bring the failure back.
- `ka_desk_draws_the_approved_gate_post_and_stones.feature`:59 failed once in the developer's run, the plate
  about 3 px wider while watched. **The repair cannot reach it.** It changes a value only while the server is
  lost, and that value goes to the header and the title. The scene is built from the project and the offers,
  not from it. The plate is as wide as its text, so a font that loads late would fit a change of width, but
  that cause was not tested.

## Calls made (second review)

1. **Is "Walk running" with "Old" after a withdrawal a defect of this change?**
   - *The readings weighed:* (a) Yes. CP-595 says the header "keeps its words marked old", CP-594's Example
     says it "reads its words with "Old"", and UX-I17 says that if the server then stops the header "keeps
     that word". The word on screen was "State cannot be shown yet". (b) No. CP-601 says the header's words
     "read as today in every case", and today they do this. CP-91 keeps every part's last reading while the
     server is lost. CP-114, with its Gap 3, rules the same for the journey reading after a withdrawal, and
     gives *Running now* already doing it as a reason. *Running now* draws "The walk is running." again,
     marked old, in that same view.
   - *The one taken:* the records do not settle it, so it is not called a defect of this change, and nothing
     was changed. Changing the header alone would make it disagree with *Running now* in the same view, and
     changing both would alter a sealed rule. What is shown is true: it is the last reading, marked old.
   - *Whose document:* the CDO's UXD UX-I17, and the Product Owner's CP-595 beside CP-601.
   - *If ruled the other way:* a small change of its own, covering the header, the title and *Running now*,
     with a scenario for a running walk withdrawn and then lost.
   - *Does it hold the walk?* No. It is the same on `main`, this change neither made it nor widened it, and
     no scenario covers it.
2. **Does the first review's work need repeating?** No. The repair changes one rule and its comment in one
   production file, and nothing the first review checked reads the value it changes.

## Placement (second review)

The one piece of logic, the header's old rule in `project_screen.rs`, belongs to `project-view` in
`products/ka-desk/docs/SDD.md` § 3 and is already there. Nothing was moved.

## Split (second review)

none. `project_screen.rs` is 181 lines, `state_and_parts.rs` 466 and `desk/tests/change_marks/header.rs` 316,
all within budget. The size guard and the moved-tests check over the branch list nothing.

## Runs (second review)

All at 37434488 in a throwaway clone, the wrong-rule runs and the probes included. In the change's worktree
nothing was edited but this report.

- `cargo test --locked -p ka-desk-core`: 494 unit, 9 architecture and 24 doc tests passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo fmt --all --check`: clean.
- Behave, `ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature`: 10 of 11 passed, then
  its scenario at line 137 passed 6 of 6, as told above.
- Behave, `ka_desk_keeps_the_journey_readings_lines_through_the_same_project_opened_again.feature`, whose
  scenario also halted the walk: passed.
- Behave, `ka_desk_keeps_an_open_project_live.feature`: 4 passed. In
  `ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature`, the scenarios at
  lines 113 and 144, the second of which loses the server: passed.
- Not run: the app crate's tests, the web suites and the whole Behave set. The repair edits none of that
  code, and the close runs them all.

`security-report.md` was also made before the repair and does not cover it. The repair takes no new input,
adds no dependency and changes no string. This review is not a security review of it.

## Language resolution (second review)

- **Rust**: step 1 of the chain, the project card's `Languages: Rust, TypeScript`. No TypeScript file is in
  the repair. Read for this review, each in part: `rust/conventions.md`, `rust/testing.md`,
  `arch_defaults.md` and `testing_doctrine.md`. The first review read the packets' concern files.
- The repaired function builds no collaborator and works on values. Its tests use plain values, or the
  `mockall` mocks handed in through `DeskPorts`, and touch no real resource. No packet departure was found.
