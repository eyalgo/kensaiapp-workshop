# Code integrity report — 2026-12-24_prove-the-mark-ledger-and-rise-rules

Integrity: pass

Lane check: small

## What was reviewed

The branch's one product file against `main` (merge base `8fd4ed22`):

- `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/tests.rs` — one case added,
  `mark_keys_keep_counting_across_a_switch_to_another_project` (lines 377–396). The file is 376 lines at the
  base and 396 now.

I read the code the nine rules live in, as it stands on the branch and on `main`. That is
`crates/ka-desk-core/src/domain/change_marks.rs` (`ChangeMarks::mark`, `for_project` and `record`, lines
168–245) and `web/src/view/project-view.ts` (`createLineList`'s update, lines 120–155, and
`createProjectView`, lines 185–240). I also read the test helpers at the head of `change_marks/tests.rs`. The
branch's other changed files are pipeline records in this folder (`review_result.md`, `gate_inputs.md`,
`changelog-report.md`), and they hold no code.

## The intent it was checked against

This is a small change (`**Lane:** small`). It has no `tl_instruction.md` and no `change_spec.md`, so the
intent is the **Request** in this folder's `change_request.md`. The request names nine rules, each with its
place. Five are in the core's ledger: (1) another project starts over, (2) mark keys keep counting across that
switch, (3) a lost drawing marks nothing and moves no record, (4) a group is found by part and source
together, and (5) a group's first drawing marks nothing. Four are in the page: (6) a line rises only after the
list's first drawing, (7) a line drawn again after a loss does not rise, (8) a lost update does not replace the
last keys, and (9) a mark rises only when its key was nowhere on the view just before. For each rule the
change must show a case that fails when that rule alone is removed and passes when it is put back. It names an
existing case where one does this, and adds a case where none does. No production file changes, and no
existing test is edited.

To judge lane clauses 3 and 6, I read the product's `docs/nfdr.md` § 9 (Test strategy) and the
`docs/SDD.md` § 3 parts table. I did not read `docs/fdr.md`, which a change of tests alone does not need.

## Deferrals

**None.** The newest `developer: … — implementation complete` marker (`e91cd657`) carries no `Deferred:`
line.

## Lane check — the six clauses of the small lane, against the request and the branch's diff

1. **Holds.** The work is tests only, and the request names the rule each case checks.
2. **Holds.** The request names every rule a case checks, with its place, and says what a case must do: fail
   with the rule removed and pass with it restored. The developer settled only how the one new case is built,
   from the existing helpers. Every place the diff changes is a test file or a pipeline record, so the
   allowance for a how holds. The review notes say the request "leaves open whether the cases are named or
   added where one exists already". The request in fact settles this ("Where a case already on `main` does
   that, the change names it … and adds nothing for that rule"). What the developer did matches the request,
   so this is a misreading in the notes and does not count against the clause.
3. **Holds.** Every claim the request makes about the code holds on `main`. The ledger's line numbers are
   exact: `mark` 168, the lost return 171, `for_project` 207, `issued: self.issued` 217, `record`'s doc line
   222, and its match at 228. In `project-view.ts` the request's line numbers run three short. The
   `hasDrawn && … !lastKeys.has(line.key)` condition stands at line 135, not 132–133, and
   `if (!isLost) lastKeys = present;` at 143, not 140. The `shownMarks` lines (208 and 230) are exact. Each of
   these places is named by its expression as well as its line, and the code there is as the request
   describes it. Each rule does what the request says it does: removing it turns a case red (§ *Each rule,
   removed alone* below). See **Calls made** 1. `change-marks.test.ts` is 731 lines on `main`, as the
   request says.
4. **Holds.** The change adds one case to an existing child test file. It adds no module, package or layer.
5. **Holds.** No saved data, no concurrency or timing, and nothing of security. The new case drives the ledger
   with explicit `Moment`s through the helpers' `.at(…)`.
6. **Holds.** NFDR § 9, layer 1, puts every rule of marks under `cargo test -p ka-desk-core` in the crate's
   unit modules, with `mockall`'s checked mocks for the ports. The ledger is a value that is handed no port,
   so the case needs no mock. The request carries the test-file budget of 800 counted lines from both
   packets. Nothing else in the definition documents governs these places.

## Each rule, removed alone

I did not take the developer's measurements on trust. I re-ran every removal in the change's own worktree,
one at a time, with a script kept outside the repository. Each removal was undone with
`git checkout -- <file>` before the next one, and `git status` was clean at the end. The Rust runs were
`cargo test -p ka-desk-core --lib --tests` from `products/ka-desk`. The web runs were
`pnpm exec vitest run` from `products/ka-desk/web`.

On the branch as committed, 536 Rust cases passed (527 library unit cases and 9 in the integration targets),
and 384 web cases passed. When a run fails, `cargo` stops at the first failing test target. So in a failing
run only the 527 library cases ran, and the failures named below are among those.

| Rule | Removal | Cases that failed (count; named cases) |
|---|---|---|
| 1 | `for_project` keeps the held ledger for any project (`if same` → `if true`) | 5; `header_and_ends::another_project_or_instance_starts_with_no_mark_and_so_does_switching_back`, `header_and_ends::a_switch_while_lost_still_drops_the_old_projects_marks`, `desk::tests::change_marks::the_same_project_name_on_another_instance_starts_without_marks` |
| 1, instance half | the instance folder dropped from the match | 3; `desk::tests::change_marks::the_same_project_name_on_another_instance_starts_without_marks`, `header_and_ends::another_project_or_instance_starts_with_no_mark_and_so_does_switching_back` |
| 1, project half | the project name dropped from the match | 4; `header_and_ends::a_switch_while_lost_still_drops_the_old_projects_marks`, `desk::tests::change_marks::header::a_header_mark_ends_on_a_switch` |
| 2 | `issued: self.issued` dropped from `for_project` | 1; `change_marks::tests::mark_keys_keep_counting_across_a_switch_to_another_project` (the added case, and only it) |
| 3 | the lost early return disabled (`if false && drawing.lost`) | 7; `tests::a_lost_drawing_gives_none`, `header_and_ends::while_lost_nothing_is_marked_and_the_ledger_does_not_move`, `header_and_ends::a_lost_drawing_draws_no_header_mark_and_leaves_the_ledger_as_it_was` |
| 4 | a group found by part alone | 27; `running_now::the_first_answer_marks_nothing`, `header_and_ends::a_journey_update_keeps_the_running_removal_stamp_with_its_original_age`, `header_and_ends::a_running_update_keeps_the_stations_standing_stamp_with_its_original_age` |
| 5 | a first drawing compared with an empty record instead of recorded unmarked | 24; `tests::the_first_drawing_for_a_project_gives_none`, `running_now::the_first_answer_marks_nothing`, `stands_and_walked::a_station_that_opens_is_marked_and_the_open_one_is_not_wherever_it_is_inserted` |
| 6 | `hasDrawn &&` removed | 2; `project-view.test.ts` `an_age_only_change_moves_nothing`, `a_return_line_drawn_again_in_a_view_with_a_new_open_serial_has_no_animation` |
| 7 | `&& !lastKeys.has(line.key)` removed | 2; `project-view.test.ts` `a_return_line_drawn_again_after_a_lost_view_shows_its_words_and_has_no_animation`, `a_return_line_drawn_again_after_a_lost_view_with_a_new_open_serial_has_no_animation` |
| 8 | `if (!isLost)` removed, so a lost update replaces the keys | 2; the same two cases as rule 7 |
| 9, the check | `if (!shownMarks.has(key))` removed | 2; `change-marks.test.ts` `a_standing_mark_that_moves_to_another_line_does_not_rise_again`, `moving_a_standing_stamp_between_positional_lines_keeps_it_still_after_reopening` |
| 9, the update | the `shownMarks = new Set(…)` line removed | 2; the same two cases as the check |

Each rule has a case that fails without it, and every case passes with it restored. This agrees with the
developer's closing record on every rule. My lists name more cases where my run also took in the
`desk::tests` unit cases. I split rule 1 into its two halves, the folder and the name, because the request
states the rule as "the instance folder or the project name differs". Each half is caught on its own.

## Tests added or fixed

**None.** Every rule already has a case that tells it apart (above), so nothing is missing.

I read the one case the developer added against rule 2's words, "a mark key handed out for project A is
never handed out again for project B". The case draws two views for the first project, then two for a
project named `other` from the ledger the first left. It asserts that every key the second project's
changed view handed out is absent from the keys the first project's view handed out. It also asserts that
both views handed out at least one key, so it cannot pass with nothing compared. It was written from the
rule, not from the code: it would pass under any numbering that never repeats a key across a switch. It
uses the file's existing helpers and explicit moments, touches nothing real, and binds no mutable value
(`rust/conventions.md` § *The constructs this house prefers*, "A binding is immutable unless it is written
to"). Run alone under `--locked` it passes.

## The finding

**No issues.** No bug, no misplacement and no file over budget. Every one of the nine rules has a case that
fails when it alone is removed. The one rule that had none on `main` (rule 2) now has one. `cargo fmt --all
--check` is clean, and `cargo clippy --workspace --all-targets --locked -- -D warnings` is clean.

## Calls made

1. **Does the request's off-by-three line numbers in `project-view.ts` make clause 3 fail?**
   - **The two readings.** (a) A wrong line number is a false premise, so clause 3 fails. (b) The premise is
     the rule and its place, which the request names by expression as well as by line. The number is a
     pointer that drifted, and the claim holds.
   - **What I took, and why.** I took (b). The request quotes the code at each place, `hasDrawn`,
     `!lastKeys.has(line.key)` and `if (!isLost) lastKeys = present;`. Each stands once in the file, three
     lines below the cited number, and behaves as the request says (rules 6–8 above). Clause 3 guards against
     a request built on code that is not as described, and that is not the case here. Reading (a) would
     relabel a correct change full for a pointer that names the same code.
   - **Whose call it is.** The PM's, who judges clause 3 at open (`development_flow.md` § *The small lane*).
   - **If the ruling goes the other way.** The lane check becomes `Lane check: full — clause 3: …`, and the
     change walks the full lane from its first stage. The test itself would not change.
2. **Can one case prove two rules?** Rules 7 and 8 are told apart by the same two page cases, and rule 9's two
   places by the same two cases too.
   - **The two readings.** (a) Each rule needs a case of its own. (b) Each rule needs a case that fails when
     that rule alone is removed.
   - **What I took, and why.** I took (b), because it is the request's own wording: "a case that fails when
     that rule alone is removed and passes when it is put back". Each removal was made alone, and each turned
     the cases red. The request asks for no case to be unique to one rule.
   - **Whose call it is.** The PM's, who wrote the request.
   - **If the ruling goes the other way.** A case each would be owed for rules 7, 8 and 9 that only that rule
     turns red. That is new work for a later change, not a fault in this one.

## Placement

**No new logic.** The branch adds no production code: its one product file is a test file. The parts table
is `docs/SDD.md` § 3. The ledger's change marks sit in `crates/ka-desk-core` under the `project-view` row
("renderable view records"), and the change moves none of it.

## Split

**None.** The one touched file of a registered language is `change_marks/tests.rs`, a Rust test file. Its
budget is 800 counted lines (`rust/conventions.md` § *File and function budget*), and it is 396 lines, up
from 376 at the base. Both commit checks over the branch exit 0: `check_size_guard.py --branch <key>` and
`check_moved_tests.py --branch <key>`.

## The language resolution

- **Languages:** Rust and TypeScript, declared on the project card's `Languages:` line. That is step 1 of the
  resolution chain (`languages/README.md`).
- **Rust packet** opened at `languages/rust/README.md`. All seven concerns were routed and read whole:
  `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md` and
  `environment.md`. The rules that bore on this change:
  - `testing.md` § *The rules that make that table work*: layer 1 lives in the child file
    `<module>/tests.rs` and may reach private items. The added case is in `change_marks/tests.rs`.
  - `conventions.md` § *File and function budget*: a test file at most 800 counted lines. It is 396.
  - `conventions.md`, immutable bindings: the case writes to no binding.
  - `quality_gates.md` § *The gates*: format and lint, both run and clean.
  - `toolchain.md` § *Adding, pinning and locking a dependency*: `--locked`. The case was run alone under
    `--locked`, and the removal runs gate nothing.
  - `layout.md`, `errors_logging.md` and `environment.md` bore on nothing: no file was added, no failure path
    was written, and nothing ran in a gate environment.
- **TypeScript packet** opened at `languages/typescript/README.md`. All seven concerns were routed and read
  whole: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md`
  and `environment.md`. No TypeScript file is changed. `testing.md` gave the run used for each page removal,
  `pnpm exec vitest run`, the layers-1–4 command. `conventions.md` § *File and function budget* bore on
  nothing, because no web case was added and `change-marks.test.ts` stays at 731 lines.
- **Beside them:** `arch_defaults.md` and `testing_doctrine.md`, read whole.
  - The case builds no collaborator. The ledger is a value with none.
  - It touches no real resource (`testing_doctrine.md` § *A unit test hands its unit fakes and touches
    nothing real*).
  - It reads nothing of the machine (§ *A test reads nothing of the machine it runs on*).
