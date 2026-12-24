# Tech Lead instruction — mark-step-and-reading-changes-live: mark the running step's change in the scene, and the two other readings coming and going

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, project card `Languages:` — packet `README.md` opened (`rust/README.md`, routing to its seven concern files; the file and function budget read in `rust/conventions.md`); TypeScript — step 1, project card `Languages:` — packet `README.md` opened (`typescript/README.md`, routing to its seven concern files)
**Product root:** `products/ka-desk` — every path below is relative to it.
**Scope:** The core says which stone moves and which two *Running now* readings came or went, the motion controller plays one stone movement, the scene hands it over, and the desk test of pending, refused and superseded openings also asserts the mark's key.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/
    src/domain.rs                                      ← modified (re-exports ReadingChange, ReadingChanges)
    src/domain/
      project.rs                                       ← modified (OpenProject.reading_changes, mod reading_changes)
      project/
        reading_changes.rs                             ← new
        reading_changes/tests.rs                       ← new
        tests.rs                                       ← modified
      project_screen/
        changed.rs                                     ← modified
        running.rs                                     ← modified
        tests/change_lines.rs                          ← modified
      words.rs                                         ← modified
      change_marks.rs                                  ← modified (Marked.first_given)
      change_marks/place.rs                            ← modified
      change_marks/tests.rs                            ← modified
      scene.rs                                         ← modified (SceneObject.moves: None, mod moves)
      scene/
        moves.rs                                       ← new
        moves/tests.rs                                 ← new
      view/project.rs                                  ← modified (SceneObject.moves)
      view/tests.rs                                    ← modified
      screen/project.rs                                ← modified (wires moves)
      desk.rs                                          ← modified (first-shown stamp)
      desk/following.rs                                ← modified (listing hand-off)
      desk/opening.rs                                  ← modified (baseline and carry)
      desk/following/tests/withdrawal.rs               ← modified
      desk/opening/tests.rs                            ← modified
      desk/tests/change_marks.rs                       ← modified
    tests/architecture/core-public-items.txt           ← modified
  web/
    src/bridge/port.ts                                 ← modified (SceneObject.moves?)
    src/motion/
      move.ts                                          ← new
      index.ts                                         ← modified (Motion.move)
      timings.ts                                       ← modified
    src/view/scene.ts                                  ← modified
    tests/ui/
      move.test.ts                                     ← new
      scene.test.ts                                    ← modified
      project-view.test.ts                             ← modified
      reflow-and-contrast.test.ts                      ← modified
```

`crates/ka-desk-app`, `crates/ka-desk-core/src/ports`, `web/src/logger.ts`, `web/tests/e2e` and `.behave/` stay as they are. No directory or `mod.rs`-style file is created: each new Rust file is declared by its parent file (`project.rs` declares `reading_changes`, `scene.rs` declares `moves`), as the neighbouring modules are.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split:** the design's sub-job A1 holds five responsibilities in five files of two parts (the value, the line, the stamp, the listing hand-off, the baseline and carry), and A2 holds three (the ledger field, the view field, the scene logic). They are Tasks 1–5 and Tasks 6–8. Each is one responsibility and can fail and pass on its own.
- **Reordered:** inside A1 the first-shown stamp (Task 3) comes before the listing hand-off (Task 4) and the opening's carry (Task 5). The design lists the hand-off first. The age rules the hand-off and carry tests assert (an age that moves on while lost, an age kept through the same project opened again) need the stamp, because a line that has not been stamped is drawn at age zero. `Dependencies:` names that use, and nothing else.
- **Public-item list rides with the item:** the design lists the five changes to `core-public-items.txt` under one heading. Each is made by the task that adds the public item (Task 1 `ReadingChange`/`ReadingChanges` and `OpenProject.reading_changes`, Task 6 `Marked.first_given`, Task 7 `SceneObject.moves`), and each of those gates also runs the core's architecture test. A task that adds a public item without its line leaves that test red.
- **Struct-literal sites ride with the field:** the doc tests and test builders that write `Marked { … }` or `SceneObject { … }` out in full (`change_marks.rs` doc tests, `scene.rs`, `view/project.rs` doc test, `view/tests.rs`) gain the new field in the task that adds it (`first_given: Vec::new()`, `moves: None`). This is the design's § 5 compile-level edit. No assertion changes.
- **Words come from `change_text.md`:** the design says `Publishes text: yes`. Task 2 writes no string of its own, so its four templates are `change_text.md`'s lines, copied verbatim, and the tests assert only the rules of CP-578 and never the words. A string that cannot be placed as written is recorded in Developer Review Notes, never reworded.
- **Behaviour added:** Task 11 adds `a_key_seen_on_one_stone_does_not_suppress_another_stone` — implied by "the last key per element" in the design's hint and absent from § 5; without it a controller that tracked one key for all stones would pass every listed case. Task 1 adds `a_listing_that_repeats_the_return_changes_nothing`, the mirror of the design's "a listing that only repeats the last one changes nothing" for a line that is `Back`.
- **Already-green shapes:** Task 9 (the key assertion CP-583) and Task 13 (the page's rise, focus and contrast tests for the new lines) are written in the already-green shape. The design's § 5 calls CP-583's proof gap and says the new lines "rise through the page's existing change-line path with no web change" (`web/src/view/project-view.ts` draws any line marked `marks_change` that appears in a newer view and hands it to `motion.rise`). Neither task has a red phase to give the developer.
- **Task 10 is a no-spec-tests task:** sub-job B is a type only. Nothing asserts a type, so its gate is the type check and the task is written in the no-spec-tests shape. The page's use of the type is Task 12's tests.
- **Function budget:** `running_part` in `running.rs` is about 40 lines at the base and the packet's ceiling is 50 per function. Task 2 states it as a property (each function it adds or grows stays within 50), so the placement of the two lines goes through a helper where the function would pass it.
- **`renderer.test.ts` is not touched:** its page-wired `Motion` is `{ ...real, enter }`, so it carries `move` from the real controller without an edit. The design's § 2 does not list it, and no task opens it.
- **Hints carried:** every non-`None` row of the design's § 4 is carried into the task for its sub-job as a `# Hint:` block, in the design's own approach-level words. The two `None` rows (B, D) carry none.

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {
    "finding": "readable",
    "runners": [
      {"platform": "linux", "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml", "anchor": "runs-on: ubuntu-24.04"}}
    ]
  },
  "decisions": {
    "override": {
      "environment": "macos-guest",
      "source": {"file": "products/ka-desk/docs/nfdr.md", "anchor": "runs in the macOS guest — `environment: macos-guest`."}
    },
    "amd64": null
  },
  "candidates": [
    {
      "language": "rust",
      "image": "docker.io/library/rust",
      "image_source": {"root": "core", "file": "doctrine/engineering/languages/rust/environment.md", "anchor": "  `docker.io/library/rust`, at the toolchain `rust-toolchain.toml` names, by the command"}
    },
    {
      "language": "typescript",
      "image": "docker.io/library/node",
      "tag": "26.10.0",
      "image_source": {"root": "core", "file": "doctrine/engineering/languages/typescript/environment.md", "anchor": "Start a container from the official Node image, `docker.io/library/node`, tagged with CI's Node"},
      "tag_source": {"file": "products/ka-desk/.github/workflows/code-quality.yml", "anchor": "curl -fsSL https://nodejs.org/dist/v26.10.0/node-v26.10.0-linux-x64.tar.xz -o .quality-tools/downloads/node.tar.xz"}
    }
  ],
  "guest": null
}
```

### Task 1: The two readings' withdrawal and return value (`crates/ka-desk-core/src/domain/project/reading_changes.rs`, `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs`, `crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain/project/tests.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job A1 — `crates/ka-desk-core` domain: the two readings' lines
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-574
- spec CP-575
- spec CP-577

**What to build:** `ReadingChanges`, the value that tells, for `read_change_step` and `read_walk_states` each, whether the last listing named it and that reading's latest withdrawal or return with the moment a publish first showed it, held on `OpenProject` as `pub reading_changes`. Key elements:
- `pub struct ReadingChanges` (private fields; `Default`, `Clone`, `Debug`, `PartialEq`, `Eq`) and `pub enum ReadingChange { Withdrawn, Back }`, both re-exported from `domain.rs`.
- Crate-visible operations: the baseline at opening, from the offers in force and an optional kept value from the same project; taking one listing's `Offers`; stamping the first-shown moment; reading one reading's line as its kind and its first-shown moment.
- `ReadingChanges::default()` names no reading as listed before, so nothing is drawn for a project opened by any path but `opening.rs`. `OpenProject::new` starts with it.
- `core-public-items.txt` gains the new items, the `OpenProject` field and the `domain.rs` re-export in the same task.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs` and `crates/ka-desk-core/src/domain/project/tests.rs`)

- `a_reading_listed_then_unlisted_is_withdrawn_and_then_listed_is_back` — layer 1 Unit — fakes: none, a pure value — for each of the two readings, listed then unlisted gives `Withdrawn`, then listed gives `Back`, then unlisted gives `Withdrawn` again, each replacing the other.
- `a_reading_not_listed_at_baseline_and_then_listed_has_no_line` — layer 1 Unit — fakes: none — no line for a reading that was never withdrawn while a line stood.
- `a_kept_withdrawal_comes_back_when_the_baseline_does_not_list_the_reading_and_a_listing_does` — layer 1 Unit — fakes: none — the kept value's `Withdrawn`, a baseline that does not list the reading, then a listing that does gives `Back`.
- `a_listing_that_only_repeats_the_last_one_changes_nothing` — layer 1 Unit — fakes: none — the line, its kind and its first-shown moment are untouched.
- `a_listing_that_repeats_the_return_changes_nothing` — layer 1 Unit — fakes: none — a `Back` line stays `Back` with its first-shown moment while the reading stays listed.
- `the_two_readings_move_apart_and_the_journey_listing_moves_neither` — layer 1 Unit — fakes: none — a listing that changes one reading's naming leaves the other's line alone, and `Offers.journey` going either way touches neither.
- `a_replacement_clears_the_first_shown_moment_and_a_stamp_sets_only_an_unshown_one` — layer 1 Unit — fakes: none — stamping a stamped line keeps the first moment; a replacement makes it unshown again.
- `the_baseline_keeps_the_kept_values_lines_with_their_first_shown_moments` — layer 1 Unit — fakes: none.
- `a_new_open_project_draws_no_line_for_any_listing_that_names_a_reading` — layer 1 Unit — fakes: none — in `project/tests.rs`: `OpenProject::new` starts with `ReadingChanges::default()` (ka-desk starts with none, CP-577).

#### Implement

Infer from failing tests.

# Hint: per reading, two fields: `listed_before: bool`, and the latest line as a kind plus an optional first-shown `Moment`. Taking a listing goes `listed_before && !named` → `Withdrawn`, unshown; `!listed_before && named` while the line is `Withdrawn` → `Back`, unshown; then `listed_before = named`. Any replacement clears the first-shown moment. The baseline keeps the kept value's lines, first-shown moments included, and takes `listed_before` from the offers in force.

#### Verification gate

Run this task's own tests by their ids, and the core's architecture test: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::project) && (cd products/ka-desk && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, and the architecture test passes with the new items in `core-public-items.txt`.

### Task 2: The line each reading draws in *Running now* (`crates/ka-desk-core/src/domain/project_screen/changed.rs`, `crates/ka-desk-core/src/domain/project_screen/running.rs`, `crates/ka-desk-core/src/domain/words.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs`)

**Dependencies:** Task 1
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the two readings' lines
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-575
- spec CP-576
- spec CP-577
- spec CP-578
- spec CP-581
- spec CP-584

**What to build:** *Running now* draws at most one extra `Line` per reading from `OpenProject.reading_changes`, placed right after that reading's own lines and before "Nothing is running.", which is drawn exactly as today. Key elements:
- Keys `changed-change-step-withdrawn`, `changed-change-step-back`, `changed-walk-states-withdrawn`, `changed-walk-states-back`; `marks_change: true`; no `path`, no `old`, no `mark`, no nested lines.
- Text is the template's words, then ` · `, then the age; the age counts from the first-shown moment to `seen_at`, saturating, and is zero while unshown. The line is drawn while the server is lost, unlike CP-439's lines.
- Four templates in `words.rs`, each ending ` · {age}` (`words::AGE`). **Every string is a line of `change_text.md`, copied verbatim; the developer writes no word of their own.**
- Neither new line goes into any `Answered` group, so the ledger neither marks, compares nor ends it.
- Each function this task adds or grows stays within the packet's 50 lines; place the two lines through a helper rather than lengthening `running_part` past it.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs`)

- `both_readings_withdrawn_draw_each_cannot_be_shown_line_then_its_withdrawal_line` — layer 1 Unit — fakes: none — the order of CP-575's Example: change-step "can't be shown yet", its withdrawal, the walks' "can't be shown yet", its withdrawal.
- `a_change_step_return_with_nothing_pending_and_no_walk_draws_the_return_then_nothing_is_running_last` — layer 1 Unit — fakes: none.
- `each_reading_line_has_its_key_marks_a_change_and_has_no_path_old_or_mark` — layer 1 Unit — fakes: none — all four keys.
- `an_age_counts_from_the_first_shown_moment` — layer 1 Unit — fakes: none — first shown at 10 s, seen at 190 s ends "· 3 min ago".
- `a_standing_line_is_drawn_while_the_server_is_lost_and_its_age_moves_on` — layer 1 Unit — fakes: none (CP-577).
- `the_return_line_is_drawn_while_reading_the_journey_stands` — layer 1 Unit — fakes: none (Locked Answers Gap 5).
- `no_other_part_draws_a_line_of_either_reading` — layer 1 Unit — fakes: none (CP-581, the other parts).
- `the_four_templates_end_with_a_separator_and_the_age_and_no_final_period` — layer 1 Unit — fakes: none.
- `the_two_withdrawal_lines_differ_and_so_do_the_two_returns` — layer 1 Unit — fakes: none.
- `no_line_holds_a_word_of_change_or_completion` — layer 1 Unit — fakes: none — none of the whole words "new", "updated", "changed", "started", "ended", "finished", "done", in any case.
- `a_return_line_never_says_shown` — layer 1 Unit — fakes: none — none of "show", "shows", "shown".

The word tests take the same shape as the existing `the_return_line_names_stations_and_a_seed_and_claims_none_open_or_picked`. They assert CP-578's rules and never the words themselves.

#### Implement

Infer from failing tests.

# Hint: age is `seen_at` minus the first-shown moment, saturating, zero while unshown, through the existing `age_words`; generalize `elapsed_since` to take a `Moment` rather than a `JourneyChange`, rather than adding a second copy. In `running.rs`, work out `nothing` exactly as today, from the reading line, the change lines and the walk lines alone, then push the lines in CP-575's order.

#### Verification gate

Run this task's own tests by their ids, and the unchanged *Running now* tests beside them: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- project_screen)`.

Pass criteria: this task's tests pass, and the 19 tests of `project_screen/tests/running_now.rs` pass with every assertion unchanged.

### Task 3: Stamp the first-shown moment when the project view publishes (`crates/ka-desk-core/src/domain/desk.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`)

**Dependencies:** Task 1, Task 2
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the two readings' lines
- design § 4. Code Strategy
- design § 5. Test Additions
- design § Architect Review Notes
- spec CP-576
- spec CP-577

**What to build:** `desk.rs` `update()` stamps each unshown line of the open project's `reading_changes` with its `seen_at` after each publish whose body is the project view, through the project's own stamp (Task 1). The view just built drew that line at age zero, so the stamp and the view agree, and a later `publish_if_changed` comparison builds the same words.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`)

- `a_withdrawal_taken_while_a_screen_hides_the_project_view_reads_just_now_in_the_first_view_after` — layer 1 Unit — fakes: `MockJourneyServer`, `MockClock` through `DeskPorts`; the line is put on the open project through `desk.update` — its age counts from that publish, not from the moment it was set (CP-576).
- `a_stamped_line_keeps_its_first_shown_moment_across_later_publishes` — layer 1 Unit — fakes: `MockJourneyServer`, `MockClock` through `DeskPorts` — the age grows with the clock after the first publish and the stamp is not set again.

#### Implement

Infer from failing tests.

# Hint: after `screen_and_marks`, when the view's body is `ProjectView`, stamp each unshown line with the open project's `seen_at`. Nothing is stamped for any other body.

#### Verification gate

Run this task's own tests by their ids: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- desk::tests::change_marks)`.

Pass criteria: this task's tests pass, and the file's existing tests pass with every assertion unchanged.

### Task 4: Hand each listing to the open project's reading changes (`crates/ka-desk-core/src/domain/desk/following.rs`, `crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`)

**Dependencies:** Task 1, Task 2, Task 3
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the two readings' lines
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-574
- spec CP-577
- spec CP-581
- spec CP-584

**What to build:** `ask_offers` in `following.rs` hands each listing taken while the project is open to `reading_changes`, beside the existing `project.see_offers(offers.journey, now)` and in the same hold. An unreachable core takes no listing.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs` and `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`)

- `a_walk_states_listing_dropped_after_opening_draws_its_withdrawal_line_just_now` — layer 1 Unit — fakes: `MockJourneyServer`, `MockClock` through `DeskPorts` — opened with all three listed, then a listing without `read_walk_states` gives the line ending "· just now" after "Which walks are running can't be shown yet." (CP-574 row 1).
- `a_walk_states_withdrawal_gives_the_header_no_mark_and_keeps_every_standing_mark` — layer 1 Unit — fakes: same — the header reads "State cannot be shown yet" with no mark, the window title is "tracker18 — State cannot be shown yet", every standing mark keeps its key and age (CP-581, CP-584 *What stays*).
- `a_reading_withdrawn_while_lost_draws_no_line_until_the_first_listing_after` — layer 1 Unit — fakes: same — lost, then answers again without `read_change_step`: no line while lost, the withdrawal line on the first listing after (CP-574 row 3).
- `a_standing_line_stays_drawn_while_lost_and_its_age_moves_on` — layer 1 Unit — fakes: same — a line at 2 min, lost for 3 min, a listing still without the reading: still drawn while lost, reads "· 5 min ago", still there after (CP-577 row 3).
- `the_journey_reading_withdrawn_and_back_draws_no_running_now_line` — layer 1 Unit — fakes: same — only CP-439's lines, no line of the two readings (CP-581).
- `a_withdrawal_or_return_gives_no_mark_and_ends_none_and_the_header_mark_keeps_its_key` — layer 1 Unit — fakes: same — in `desk/tests/change_marks.rs`.

#### Implement

Infer from failing tests.

# Hint: the call goes beside `project.see_offers(offers.journey, now)` in `ask_offers`, in the same hold of the lock. Because an unreachable core takes no listing, the first listing after a loss compares with the last one before it, by construction (CP-574).

#### Verification gate

Run this task's own tests by their ids: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- desk::following desk::tests::change_marks)`.

Pass criteria: this task's tests pass, and the files' existing tests pass with every assertion unchanged.

### Task 5: Set the baseline and carry the lines when a project opens (`crates/ka-desk-core/src/domain/desk/opening.rs`, `crates/ka-desk-core/src/domain/desk/opening/tests.rs`)

**Dependencies:** Task 1, Task 2, Task 3
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the two readings' lines
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-574
- spec CP-577
- spec CP-584

**What to build:** `open` in `opening.rs` sets the baseline to the listing in force at opening and carries the lines when the same project opens again. Another project starts from the default, which ends every line.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/opening/tests.rs`)

- `a_reading_not_listed_at_opening_and_listed_later_draws_no_line` — layer 1 Unit — fakes: `MockJourneyServer`, `MockClock` through `DeskPorts` (CP-574 row 2).
- `a_withdrawal_kept_through_the_same_project_opened_again_gives_way_to_the_return_line` — layer 1 Unit — fakes: same — withdrawn, the same project named again, then listed: the return line replaces the kept withdrawal line (CP-574 row 4).
- `a_standing_line_is_drawn_again_with_its_age_counted_from_when_it_was_first_shown` — layer 1 Unit — fakes: same — the same project named again (CP-577 row 1).
- `a_standing_line_is_shown_in_neither_view_after_another_project_opens_and_the_first_opens_again` — layer 1 Unit — fakes: same (CP-577 row 2).

#### Implement

Infer from failing tests.

# Hint: offers in force are `session.connections.state(&at.core)` when `Connected { offers }`, else `Offers::default()`. The kept value is the current `session.project`, only when its instance and name equal `at`'s. Read both before `session.project` is replaced.

#### Verification gate

Run this task's own tests by their ids: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- desk::opening)`.

Pass criteria: this task's tests pass, and the file's existing tests pass with every assertion unchanged.

### Task 6: The ledger names the marks a drawing gave for the first time (`crates/ka-desk-core/src/domain/change_marks.rs`, `crates/ka-desk-core/src/domain/change_marks/place.rs`, `crates/ka-desk-core/src/domain/change_marks/tests.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job A2 — `crates/ka-desk-core` domain: the stone's movement
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-570
- spec CP-582

**What to build:** `Marked` gains `pub first_given: Vec<String>`, the keys of the marks this drawing gave for the first time, filled in `ChangeMarks::mark`. Key elements:
- Empty on the lost early return, on the first drawing for a project, and on a redraw of standing marks.
- The `mark-{n}` key format has one owner: `place::mark` and the new field build the key through one shared function.
- Every `Marked { … }` written out in full (the `change_marks.rs` doc tests and the ledger's returns) gains `first_given`; the `core-public-items.txt` `Marked` line gains the field in this task.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/change_marks/tests.rs`)

- `first_given_holds_the_keys_of_the_marks_a_drawing_gives_and_only_those` — layer 1 Unit — fakes: none.
- `a_redraw_of_standing_marks_gives_none` — layer 1 Unit — fakes: none.
- `the_first_drawing_for_a_project_gives_none` — layer 1 Unit — fakes: none.
- `a_lost_drawing_gives_none` — layer 1 Unit — fakes: none.

#### Implement

Infer from failing tests.

# Hint: note `issued` once `for_project` has run; the keys of the stamps numbered above it are the first-given ones. Build each key through one function shared with `place::mark`, so the `mark-{n}` format has one owner.

#### Verification gate

Run this task's own tests by their ids, and the core's architecture test: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- change_marks) && (cd products/ka-desk && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, the existing ledger tests pass with every assertion unchanged, and the architecture test passes with the new `Marked` field in `core-public-items.txt`.

### Task 7: The scene object carries its movement key in the view (`crates/ka-desk-core/src/domain/view/project.rs`, `crates/ka-desk-core/src/domain/view/tests.rs`, `crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job A2 — `crates/ka-desk-core` domain: the stone's movement
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-570
- spec CP-582
- spec CP-587

**What to build:** `SceneObject` gains `pub moves: Option<String>`, serialized as `moves` and absent when `None`, as every optional field of the view is. `scene.rs` writes `moves: None` where it builds objects, `view/project.rs`'s doc test and `view/tests.rs` gain the field, and the `core-public-items.txt` `SceneObject` line gains it. It holds a mark key of the form `mark-{n}` and no word.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/view/tests.rs`)

- `a_scene_object_with_moves_serializes_it` — layer 1 Unit — fakes: none.
- `a_scene_object_without_moves_has_no_moves_key` — layer 1 Unit — fakes: none — every existing committed JSON assertion stays unchanged.

#### Implement

Infer from failing tests.

# Hint: `#[serde(default, skip_serializing_if = "Option::is_none")]`, as the view's other optional fields, so every committed JSON assertion stays unchanged.

#### Verification gate

Run this task's own tests by their ids, and the core's architecture test: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::view domain::scene) && (cd products/ka-desk && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, the existing view and scene tests pass with every assertion unchanged, and the architecture test passes with the new `SceneObject` field in `core-public-items.txt`.

### Task 8: Which stone moves (`crates/ka-desk-core/src/domain/scene/moves.rs`, `crates/ka-desk-core/src/domain/scene/moves/tests.rs`, `crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/src/domain/screen/project.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`)

**Dependencies:** Task 6, Task 7
**Cites:**
- design § 1. Change Summary
- design § Sub-job A2 — `crates/ka-desk-core` domain: the stone's movement
- design § 4. Code Strategy
- design § 5. Test Additions
- design § Architect Review Notes
- spec CP-570
- spec CP-573
- spec CP-582
- spec CP-584

**What to build:** `scene/moves.rs` gives a stone its `moves` from the marks its step's lines first got in this drawing, and `screen/project.rs` calls it before the marked parts move into the body. `scene.rs` declares the module. Key elements:
- A stone's lines are the *Running now* top-level line keyed `change`, its nested line keyed `step-{i}` for the stone keyed `stone-{i}`, and every line nested under that step line. Only the lines the `read_change_step` answer draws count.
- The value is the key of the first mark among them that is in `first_given`. A stone whose lines carry only standing marks has none, and gates and posts never carry one. While the server is lost `first_given` is empty, so no stone has one.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/scene/moves/tests.rs` and `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`)

- `a_changed_step_at_position_zero_moves_stone_zero_keyed_by_the_step_lines_new_mark` — layer 1 Unit — fakes: none (CP-570 row 1).
- `a_step_added_moves_only_the_new_stone` — layer 1 Unit — fakes: none (row 2).
- `the_change_replaced_moves_every_stone` — layer 1 Unit — fakes: none (row 3).
- `a_run_name_nested_under_a_step_changing_moves_that_stone` — layer 1 Unit — fakes: none.
- `a_walks_step_line_marked_moves_no_stone` — layer 1 Unit — fakes: none (row 4).
- `standing_marks_alone_move_no_stone` — layer 1 Unit — fakes: none (row 5).
- `gates_and_posts_never_carry_moves` — layer 1 Unit — fakes: none.
- `a_stone_whose_step_line_is_not_drawn_carries_none` — layer 1 Unit — fakes: none.
- `a_step_change_gives_the_published_stone_moves_and_the_next_view_has_none` — layer 1 Unit — fakes: `MockJourneyServer`, `MockClock` through `DeskPorts` — new in one view only (CP-582).
- `a_mark_that_ages_to_two_minutes_gives_no_moves` — layer 1 Unit — fakes: same (row 5).
- `the_same_project_named_again_draws_its_marks_with_no_moves` — layer 1 Unit — fakes: same (row 6).
- `the_first_opening_since_start_has_no_mark_and_no_moves` — layer 1 Unit — fakes: same (row 7).
- `lost_while_plan_runs_and_answering_with_review_gives_moves_in_the_first_view_after` — layer 1 Unit — fakes: same (row 8).
- `lost_and_answering_with_the_same_steps_gives_none` — layer 1 Unit — fakes: same (row 9).
- `coming_back_from_another_screen_with_no_new_mark_gives_none` — layer 1 Unit — fakes: same.

#### Implement

Infer from failing tests.

# Hint: a pure function over the scene and the marked *Running now* part. It matches `stone-{i}` to `step-{i}` by position, because both are enumerated from the same `change.steps`. A stone's lines are taken in the order the change line, its step line, then the step line's nested lines at any depth. Wire it in `screen/project.rs` before `marked.parts` moves into the body.

#### Verification gate

Run this task's own tests by their ids: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::scene desk::tests::change_marks) && (cd products/ka-desk && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, the existing scene and desk tests pass with every assertion unchanged, and the architecture test still passes (`scene/moves.rs` imports `change_marks::Marked` and `view::Part`, and `change_marks` imports nothing of `scene`).

### Task 9: The mark on a step keeps its key through pending, refused and superseded openings (`crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 5. Test Additions
- spec CP-583

**What to build:** the desk test `pending_refused_and_superseded_openings_keep_the_published_opening_serial` also asserts that, after the three openings, the mark on "Step: review" has the same key it had before them. Every assertion it makes today stays, the published opening serial and the mark's words "Updated · just now" included.

#### Behaviours to verify (existing test, one assertion added)

- `pending_refused_and_superseded_openings_keep_the_published_opening_serial` — layer 1 Unit — fakes: as today — the mark on "Step: review" has the same key after the three openings as before them, and reads "Updated · just now".

#### Implement

Tests cannot go red.

Reason: the ledger already keeps a standing mark's key (the committed `domain::change_marks` and `desk::tests::change_marks` tests pass on it at the base), and a pending, refused or superseded opening touches neither the open project nor the ledger. The test asserts the serial and the mark's words and never compares a key, so the assertion is a missing proof of existing behaviour.

#### Verification gate

Run this task's own test by its id: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- pending_refused_and_superseded_openings_keep_the_published_opening_serial)`.

Pass criteria: the test passes with the key assertion added and every earlier assertion unchanged.

### Task 10: The surface's scene object type names the movement key (`web/src/bridge/port.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 3. Sub-jobs
- design § Sub-job B — `web/src/bridge/`
- design § 5. Test Additions
- spec CP-582

**What to build:** `SceneObject` gains `readonly moves?: string`, with a TSDoc contract that it is present only in the view that first gives the stone its movement, and that its value is the movement's key. Type only.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run the type check: `(cd products/ka-desk/web && pnpm exec tsc --noEmit)`.

Pass criteria: the type check passes, and `SceneObject` in `web/src/bridge/port.ts` carries `moves` as an optional readonly string.

### Task 11: The motion controller plays one stone movement per key (`web/src/motion/move.ts`, `web/src/motion/index.ts`, `web/src/motion/timings.ts`, `web/tests/ui/move.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job C — `web/src/motion/`
- design § 4. Code Strategy
- design § 5. Test Additions
- design § Architect Review Notes
- spec CP-571
- spec CP-572
- spec CP-585
- spec CP-586

**What to build:** `createMove(effects, runs)` in `move.ts`, wired into `createMotion`, and `Motion` gains `readonly move: (object: HTMLElement, key: string) => void`. Key elements:
- It starts one movement on `object` for a key not seen on that object before, while motion runs and no earlier movement of that object is under way. A key met while motion is stopped, or while an earlier movement runs, counts as seen and is never played later.
- A stop cancels a movement under way through `effects.cancelAll`, which leaves the object where the stylesheet draws it.
- `timings.ts` holds the movement's named duration, 240 ms, from DESIGN's *Live state change* row. The form and distance are the build's call within the design's requirement: `translate` only, starting and ending at rest, no colour, no opacity, the ball riding along and still hopping.

#### Behaviours to verify (developer adds tests to `web/tests/ui/move.test.ts`, which mirrors `src/motion/move.ts`; `motion.test.ts` is not touched)

- `a_stone_movement_is_one_translate_only_animation_that_ends_at_rest_within_240_ms` — layer 4 UI — fakes: none, a real `createMotion(window)` and real DOM — one animation on the object, `translate`-only keyframes from rest to rest, done and still within 240 ms (CP-571 row 1).
- `no_keyframe_of_the_movement_holds_a_colour_or_an_opacity` — layer 4 UI — fakes: none (CP-585).
- `the_balls_hop_keeps_running_and_no_other_scene_object_gets_an_animation` — layer 4 UI — fakes: none (CP-571, CP-585).
- `the_same_key_again_plays_nothing` — layer 4 UI — fakes: none.
- `another_key_while_the_first_runs_neither_restarts_nor_cancels_it` — layer 4 UI — fakes: none (CP-571 row 2).
- `a_key_seen_on_one_stone_does_not_suppress_another_stone` — layer 4 UI — fakes: none — two elements given the same key each play once.
- `with_pause_or_reduced_motion_no_animation_runs_and_resuming_plays_nothing_for_that_key` — layer 4 UI — fakes: none (CP-572 row 1).
- `pausing_120_ms_into_a_movement_leaves_no_running_animation_the_object_at_its_place_and_unpausing_plays_nothing` — layer 4 UI — fakes: none (CP-572 row 2).

#### Implement

Infer from failing tests.

# Hint: keyframes move `translate` only and start and end at rest, the same pattern the stone's ball and the change-line rise use. That leaves the stone's place, depth and colour untouched, and the ball, a child, moves with it while its inner shape keeps hopping. Duration: a named constant in `timings.ts` equal to DESIGN's *Live state change* row, 240 ms. Track the last key per element, a `WeakMap`, and whether that element's movement is under way. Start it through `effects`, as the rise does, so a stop reaches it.

#### Verification gate

Run this task's own tests by their ids, and the motion tests beside them: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/move.test.ts tests/ui/motion.test.ts)`.

Pass criteria: this task's tests pass, and `motion.test.ts` passes with every assertion unchanged.

### Task 12: The scene hands a moving stone to motion (`web/src/view/scene.ts`, `web/tests/ui/scene.test.ts`, `web/tests/ui/move.test.ts`)

**Dependencies:** Task 10, Task 11
**Cites:**
- design § 1. Change Summary
- design § Sub-job D — `web/src/view/`
- design § 5. Test Additions
- design § Architect Review Notes
- spec CP-570
- spec CP-573
- spec CP-582
- spec CP-585
- spec CP-586

**What to build:** `scene.ts` keeps whether it has drawn once. On every later `update`, once `arrange` has put the objects in the page, it calls `motion.move(element, object.moves)` for each drawn object whose record carries `moves`. The scene starts no animation itself, and the first drawing hands nothing.

#### Behaviours to verify (developer adds tests to `web/tests/ui/scene.test.ts`, and the page-wired cases to `web/tests/ui/move.test.ts` through `tests/ui/support/renderer.ts`)

- `a_newer_scene_with_a_moving_stone_hands_its_element_and_key_to_move_once_after_it_is_in_the_page` — layer 4 UI — fakes: a recording `Motion` with `move` a `vi.fn<Motion["move"]>()`, the object checked with `satisfies Motion` (CP-573 rows 1–2).
- `the_first_drawing_hands_nothing` — layer 4 UI — fakes: the same recording `Motion`.
- `a_gate_or_post_is_never_handed_to_move` — layer 4 UI — fakes: the same recording `Motion`.
- `a_stone_that_leaves_is_removed_at_once_with_no_movement` — layer 4 UI — fakes: the same recording `Motion`.
- `a_view_whose_step_line_words_differ_but_gives_no_stone_moves_starts_no_movement` — layer 4 UI — fakes: the mock bridge, as the motion tests' page-wired cases use (CP-582).
- `while_a_stone_moves_and_a_change_line_rises_a_control_acts_at_the_press_focus_ring_stays_visible_and_the_page_is_not_reloaded` — layer 4 UI — fakes: the mock bridge (CP-585, CP-580).

The existing in-place, box and order assertions of `scene.test.ts` stay.

#### Implement

Infer from failing tests.

#### Verification gate

Run this task's own tests by their ids, and the files beside them: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/scene.test.ts tests/ui/move.test.ts && pnpm exec tsc --noEmit)`.

Pass criteria: this task's tests pass, the existing `scene.test.ts` tests pass with every assertion unchanged, and the type check passes.

### Task 13: The page draws the new lines through its existing change-line path (`web/tests/ui/project-view.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the two readings' lines
- design § 5. Test Additions
- spec CP-579
- spec CP-580
- spec CP-585

**What to build:** page-level tests that hand the page views carrying a line of the new kind, keyed by reading and kind and marked as a change. They prove the rise, the focus and the contrast of the new lines. No production change.

#### Behaviours to verify (developer adds tests to `web/tests/ui/project-view.test.ts` and `web/tests/ui/reflow-and-contrast.test.ts`)

- `a_reading_line_appearing_in_a_newer_view_rises_once_with_its_words_in_the_first_frame_fully_opaque` — layer 4 UI — fakes: the mock bridge as today (CP-579 row 1).
- `a_return_replacing_a_withdrawal_rises_again` — layer 4 UI — fakes: the mock bridge.
- `an_age_only_change_moves_nothing` — layer 4 UI — fakes: the mock bridge (CP-576).
- `a_view_100_ms_into_the_rise_that_marks_step_review_neither_restarts_nor_stops_it` — layer 4 UI — fakes: the mock bridge (CP-579 row 3).
- `with_pause_on_a_return_line_appears_at_rest_with_no_animation` — layer 4 UI — fakes: the mock bridge (CP-579 row 2).
- `a_withdrawal_line_appearing_keeps_the_typed_text_and_focus_scrolls_nothing_announces_nothing_and_reloads_nothing` — layer 4 UI — fakes: the mock bridge — with "a half-typed name" in the "Project name" field and focus there (CP-580).
- `text_contrast_is_at_least_4_5_to_1_on_the_reading_line` — layer 4 UI — fakes: as today — the fixture view gains one such line, and its ground stays the part's opaque paper, so CP-489's lightest and darkest scene colours never reach it.

#### Implement

Tests cannot go red.

Reason: `web/src/view/project-view.ts` already draws any line marked `marks_change` that first appears in a newer view of the same screen and hands it to `motion.rise` (the committed test `a_change_line_that_appears_in_a_newer_view_rises_once_and_an_age_change_does_not_move_it` passes on it at the base). The core's new lines arrive in that shape, so no production code of the page changes.

#### Verification gate

Run this task's own tests by their ids: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/project-view.test.ts tests/ui/reflow-and-contrast.test.ts)`.

Pass criteria: the added tests pass with every existing assertion of both files unchanged.
