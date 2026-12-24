# Code integrity report — mark the header when the walks reading goes or comes back, and keep the journey reading's lines through the same project opened again

Integrity: pass

**Change:** ka-desk · tobiishi · 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen
**Mode:** workflow, full lane
**Reviewed at:** the change branch at 625ba2d9, the newest closing marker 449c0f42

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
