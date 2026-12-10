# Tech Lead instruction — mark-every-change-of-state-live: mark every change of state on the project view, and time it

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`
**Product root:** products/ka-desk — every path below is relative to it. Every command below is run from the change worktree's root, as the card's `Test command:` is.
**Scope:** the core works out each change mark and keeps its memory, the page draws what the view gives and raises a new mark through motion, the return line is reworded, and the two timing tests also require the mark.

Every word this change publishes comes from the change folder's `change_text.md`, verbatim: the line mark for a new line, the line mark for changed words, the header's mark, the "no longer there" line, and the reworded return line.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/src/domain/
    age.rs                                  ← new
    age/tests.rs                            ← new
    change_marks.rs                         ← new
    change_marks/
      snapshot.rs                           ← new
      compare.rs                            ← new
      place.rs                              ← new
      tests.rs                              ← new
      tests/running_now.rs                  ← new
      tests/stands_and_walked.rs            ← new
      tests/header_and_ends.rs              ← new
    project_screen.rs                       ← modified
    project_screen/running.rs               ← modified
    project_screen/stands.rs                ← modified
    project_screen/changed.rs               ← modified
    project_screen/tests/state_and_parts.rs ← modified
    project_screen/tests/change_lines.rs    ← modified (one test added)
    view.rs                                 ← modified
    view/project.rs                         ← modified
    view/tests.rs                           ← modified
    screen.rs                               ← modified
    screen/project.rs                       ← modified
    session.rs                              ← modified
    desk.rs                                 ← modified
    desk/tests.rs                           ← modified (declares the new child)
    desk/tests/change_marks.rs              ← new
    words.rs                                ← modified
  crates/ka-desk-core/src/domain.rs         ← modified
  web/src/bridge/port.ts                    ← modified
  web/src/bridge/index.ts                   ← modified
  web/src/view/change-mark.ts               ← new
  web/src/view/project-view.ts              ← modified
  web/src/view/header.ts                    ← modified
  web/src/style.css                         ← modified
  web/tests/ui/change-marks.test.ts         ← new
  web/tests/ui/project-view.test.ts         ← modified
  web/tests/ui/support/screens.ts           ← modified
  web/tests/e2e/project.spec.ts             ← modified
```

`crates/ka-desk-app`, `web/src/motion/`, `web/src/logger.ts` and `web/src/main.ts` are not touched. `crates/ka-desk-core/src/domain/screen/tests.rs` (747 lines) and `web/tests/ui/motion.test.ts` (725 lines) are not touched. No touched production file is over its 400-line budget at the base.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Spec contract realized — a standing mark rises once (overrides design §3 Sub-job C and the Architect Review Notes' "A mark rises when its element shows a key it did not show the moment before").** Line keys are positions (`open-{index}`, `station-{index}`, `step-{index}`, `walk-{index}`). When a station is inserted before a marked one, the core's matching keeps the mark on its line, but the page draws that line in another element, which has not shown the mark's key. The design's rule would raise an old mark again. CP-512 says a mark that "appears or is replaced" rises once. Task 7 therefore raises a mark only when its element newly shows the key **and** the project view did not show that key anywhere in the draw just before. `createChangeMark`'s contract is unchanged. A mark that comes back after a loss or a withdrawal still rises, as the design says, because the draw just before did not show it.
- **Files added to Task 1:** `domain/screen/project.rs` builds `Body::ProjectView` field by field, and so does `view/tests.rs` (`project_view()`), so both need `state_mark: None` as soon as the field exists. Design §3 Sub-job A1 lists `view/tests.rs` for its `Line` literals and leaves `screen/project.rs` to A3.
- **File added to Task 2:** `domain.rs` declares `mod change_marks;` and re-exports `ChangeMarks`, `Answered`, `Source`, `Drawing` and `Marked`. Design §3 lists `domain.rs` under A1 only. Without a re-export, nothing uses the new module until Task 4 and `-D warnings` fails on dead code; the types also appear in the public fields of `Session` and `ProjectScreen`.
- **Task split:** design Sub-job A3 held three responsibilities. The groups `project_screen` records (Task 3), the wiring into session, screen and desk (Task 4) and the reworded return line (Task 5) are separate tasks, each testable alone.
- **Task split:** design Sub-job C is Task 7 (line marks) and Task 8 (the header's mark and the body-wide fixtures). The two timing tests are Task 9, because they pass as soon as Tasks 4 and 7 are in.
- **Behaviour locked — a switch while the server is lost.** The design's contract points 1 (a switch starts empty) and 2 (while lost, `after` equals `self`) overlap when the project differs and `lost` is true. Point 1 applies first: `after` is the empty ledger of the new project. CP-508 ends every mark on a switch, whatever the server is doing.
- **Behaviour locked — focus when a line leaves.** Design §5 says focus goes to the line that takes its place, "never to the CP-504 line by position". The page keeps today's positional rule (CP-514, "as it does today (CP-79)") and gains no special case. The test uses the spec's own example, where the line that takes the place is "No station is open.".
- **`now: None`:** `Drawing.now` is the open project's `seen_at`, which is set by the first answer that lands. So `None` occurs only when `answered` is empty. The tests of Task 2 pass `now` by hand.
- **Type upgraded:** the TypeScript `Mark` has `readonly` fields (TypeScript packet, `conventions.md`: "`readonly` on every property and array a caller is not meant to change").
- **Behaviours added:** drawing twice against the returned ledger changes nothing (Task 2; `publish_if_changed` depends on it); "Nothing is running." that appears after a walk ends is marked, which needs the `Running` group to be present with no keys while a walk runs (Tasks 2 and 3); a station inserted before a marked one keeps that mark's key (Task 2); the page does not raise a mark that moved to another line (Task 7); the header's mark stays before "Old" when "Old" was drawn first (Task 8).
- **Required architecture test:** no task for `ka-desk-core`. The design names it as owed and places it with a later change: NFDR RN-31 gives it to the change that first runs where the card installs `cargo-modules`, and the product's decision file outranks the doctrine default (CP-521). The no-new-cycle rule is held by the import list in Task 2 and Task 3.

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {"finding": "readable",
         "runners": [{"platform": "linux",
                      "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml",
                                 "anchor": "runs-on: ubuntu-24.04"}}]},
  "decisions": {"override": null, "amd64": null},
  "candidates": [
    {"language": "typescript", "image": "docker.io/library/node", "tag": "24",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/typescript/environment.md",
                      "anchor": "`docker.io/library/node`"},
     "tag_source": {"file": "products/ka-desk/web/package.json",
                    "anchor": "\"node\": \"24\""}},
    {"language": "rust", "image": "docker.io/library/rust",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "`docker.io/library/rust`"}}
  ],
  "guest": null
}
```

---

### Task 1: The view record and the age words (`crates/ka-desk-core/src/domain/view/project.rs`, `domain/view.rs`, `domain.rs`, `domain/age.rs`, `domain/age/tests.rs`, `domain/project_screen.rs`, `domain/project_screen/changed.rs`, `domain/screen/project.rs`, `domain/view/tests.rs`)

**Dependencies:** None

**What to build:** the view can carry a mark, and the age words have one home that both the change line and the marks can use.

- `pub struct Mark { pub key: String, pub text: String }` in `view/project.rs`, deriving what `Line` derives, re-exported from `view` and from the crate root, with a `///` worked example. `key` changes when the mark is replaced, not when only its age moves on. `text` is the whole mark: its word, ` · `, the age.
- `Line.mark: Option<Mark>` and `Body::ProjectView.state_mark: Option<Mark>`, each absent from the JSON when `None`, as `old` is. `plain()` and `screen/project.rs` set `None`.
- `pub(crate) fn age_words(elapsed: Duration) -> String` in the new module `domain::age`, moved out of `project_screen::changed` with its constants and behaviour unchanged. `changed_line` calls it there. `age` imports `words` only.

#### Behaviours to verify

- `age_words_below_a_minute_reads_just_now` — layer 1 Unit — fakes: none — at 0 s and 59 s.
- `age_words_counts_whole_minutes_and_hours_without_rounding_up` — layer 1 Unit — fakes: none — "1 min ago" at 60 s, "59 min ago" at 3599 s, "1 hr ago" at 3600 s, "23 hr ago" at 86 399 s.
- `age_words_counts_whole_days` — layer 1 Unit — fakes: none — "1 day ago" at 86 400 s and 172 799 s, "2 days ago" at 172 800 s.
- `a_line_without_a_mark_and_a_view_without_a_state_mark_serialize_as_before` — layer 1 Unit — fakes: none — neither `mark` nor `state_mark` is in the JSON.
- `a_marked_line_serializes_its_key_and_text` — layer 1 Unit — fakes: none — `"mark": {"key": …, "text": …}` with no other field.
- `a_project_view_with_a_state_mark_serializes_it` — layer 1 Unit — fakes: none — `"state_mark": {"key": …, "text": …}`.

The CP-439 age tests in `project_screen/tests/walked_and_change_ages.rs` stay as they are and keep passing.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core -- domain::age domain::view domain::project_screen`, then `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml --workspace --all-targets -- -D warnings` (`ka-desk-app` reads these records) and `cargo fmt --manifest-path products/ka-desk/Cargo.toml --all --check`.

Pass criteria: this task's tests pass, the other tests named by the filter still pass, and both checks are clean.

---

### Task 2: The marks ledger (`crates/ka-desk-core/src/domain/change_marks.rs`, `change_marks/snapshot.rs`, `change_marks/compare.rs`, `change_marks/place.rs`, `change_marks/tests.rs`, `change_marks/tests/running_now.rs`, `change_marks/tests/stands_and_walked.rs`, `change_marks/tests/header_and_ends.rs`, `domain/words.rs`, `domain.rs`)

**Dependencies:** Task 1

**What to build:** `ChangeMarks`, a value that holds what the project view last drew from each reading's answer, with the marks standing on it, and returns the marked view together with the next ledger.

Files and their one job: `change_marks.rs` keeps the standing marks; `snapshot.rs` declares the shapes a drawn view is recorded in; `compare.rs` matches one group's new lines against the ones drawn last; `place.rs` writes the marks' words onto the view.

Key elements:

- `pub enum Source { ChangeStep, WalkStates, Running, Journey }` — `Running` is the "Nothing is running." line, which draws on both readings of *Running now*.
- `pub struct Answered { pub part: PartKey, pub source: Source, pub keys: Vec<String> }` — the top-level line keys one source's answer drew in one part, in drawn order. `keys` may be empty.
- `pub struct ChangeMarks` — private fields; derives `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`. It holds the project last shown (instance folder and name); per part and source, the lines last drawn as a tree of keys and words with each standing mark (kind, key, moment first shown); per part, the "no longer there" line (source, key, moment); the header's state words last drawn from a walk-states answer, with the header's mark; and the next key number.
- `pub struct Drawing<'_>` — `instance: &Path`, `project: &str`, `now: Option<&Moment>`, `lost: bool`, `parts: Vec<Part>` (unmarked), `answered: Vec<Answered>`, `state_from_answer: Option<&str>`.
- `pub struct Marked` — `parts: Vec<Part>`, `state_mark: Option<Mark>`, `after: ChangeMarks`.
- `pub fn mark(&self, drawing: Drawing<'_>) -> Marked` — pure, reads no clock, never mutates `self`.
- `words.rs`: `MARK_NEW`, `MARK_CHANGED`, `STATE_MARK`, `PART_GONE`, each with its `{age}` placeholder, the words verbatim from `change_text.md`.

The contract `mark` keeps:

1. A `project` or `instance` other than the ledger's starts from an empty ledger for that project. This holds while lost too.
2. While `lost`, nothing is marked, no "no longer there" line is inserted, and `after` equals `self` — except on a switch, where `after` is the new project's empty ledger.
3. A group the ledger has never drawn is recorded with no mark. A drawn group is compared with its record. An unchanged line keeps its standing mark. A line whose words changed gets a new mark of the changed kind. A line new to its siblings gets a new mark of the new kind and its nested lines get none. A nested line whose words change under an unchanged or changed parent gets its own mark. An earlier line with no match has left, and the part's "no longer there" line is replaced by a new one with that group as its source. A group absent from `answered` keeps its record and marks untouched, and none of them is drawn, its "no longer there" line included.
4. The header compares `state_from_answer` with the last header words the same way. With `None`, the header's record and mark stay and no mark is drawn.
5. Every drawn mark's text is its kind's template filled with `age_words(now − first shown)`. A "no longer there" line is a `Line` keyed `changed-gone-<n>` with `marks_change: true`. It sits at the end of *Running now*; in *Where the project stands* and *Walked so far* it sits right after the part's last line drawn from the journey answer, so before the CP-439 line.

A mark's key is `mark-<n>` from the ledger's own counter, which only grows.

Imports: `change_marks` and its children import only `view`, `words`, `age`, `ports` and, for the children, `change_marks::snapshot`. None of them imports `project_screen`, `screen`, `session` or `desk`, and no child imports `change_marks.rs`. Shapes the children share live in `snapshot.rs`. `domain.rs` declares the module and re-exports `ChangeMarks`, `Answered`, `Source`, `Drawing`, `Marked`; each new public item has a `///` worked example.

#### Behaviours to verify (parts built by hand or by `project_screen` from `OpenProject` fixtures; `answered` and `Moment`s built by hand, because `project_screen` records no groups until Task 3)

In `change_marks/tests/running_now.rs`:

- `the_first_answer_marks_nothing` — layer 1 Unit — fakes: none — no mark, no "no longer there" line, no header mark.
- `a_new_change_in_flight_marks_its_line_and_not_its_nested_step` — layer 1 Unit — fakes: none.
- `a_line_new_to_its_part_is_marked_new_and_its_nested_lines_are_not` — layer 1 Unit — fakes: none.
- `a_new_step_under_the_same_change_is_marked_and_the_change_line_is_not` — layer 1 Unit — fakes: none.
- `steps_with_the_same_name_are_matched_one_to_one_in_order` — layer 1 Unit — fakes: none.
- `a_state_file_line_replaced_by_a_running_change_line_is_one_left_and_one_new` — layer 1 Unit — fakes: none.
- `an_answer_drawn_with_no_line_then_with_lines_marks_the_new_lines` — layer 1 Unit — fakes: none.
- `nothing_is_running_that_appears_after_a_walk_ends_is_marked` — layer 1 Unit — fakes: none — the `Running` group is recorded with no keys while the walk runs.
- `a_walk_line_leaving_draws_the_gone_line_at_the_end_of_running_now` — layer 1 Unit — fakes: none.
- `walk_states_no_longer_answered_marks_nothing_in_running_now` — layer 1 Unit — fakes: none.
- `an_unusable_answer_with_a_held_value_marks_nothing` — layer 1 Unit — fakes: none.

In `change_marks/tests/stands_and_walked.rs`:

- `a_station_that_opens_is_marked_and_the_open_one_is_not_wherever_it_is_inserted` — layer 1 Unit — fakes: none — before and after the existing station.
- `a_station_inserted_before_a_marked_one_keeps_that_mark_and_its_key` — layer 1 Unit — fakes: none.
- `a_ticked_seed_station_and_the_count_are_marked_and_the_seed_line_is_not` — layer 1 Unit — fakes: none.
- `the_open_station_leaving_marks_no_station_open_and_draws_one_gone_line_naming_nothing` — layer 1 Unit — fakes: none — the gone line is after the answer's lines and before the finish line.
- `a_station_replacing_no_station_open_is_new_and_the_placeholder_draws_a_gone_line` — layer 1 Unit — fakes: none.
- `the_gone_line_comes_before_the_journey_change_line` — layer 1 Unit — fakes: none.
- `a_changed_trail_count_is_marked` — layer 1 Unit — fakes: none.
- `a_journey_reading_withdrawn_and_returned_with_the_same_answer_marks_no_line` — layer 1 Unit — fakes: none.

In `change_marks/tests/header_and_ends.rs`:

- `walks_going_from_running_to_none_mark_the_header` — layer 1 Unit — fakes: none.
- `header_words_not_from_an_answer_draw_no_header_mark` — layer 1 Unit — fakes: none.
- `an_older_mark_keeps_its_key_and_reads_its_age` — layer 1 Unit — fakes: none — "2 min ago", same key.
- `a_line_that_changes_again_gets_a_new_key_at_just_now_and_no_gone_line` — layer 1 Unit — fakes: none — "Step: review" to "Step: close".
- `drawing_again_against_the_returned_ledger_changes_nothing` — layer 1 Unit — fakes: none — same parts, same header mark, `after` equal to the ledger it was drawn from.
- `another_project_or_instance_starts_with_no_mark_and_so_does_switching_back` — layer 1 Unit — fakes: none.
- `a_switch_while_lost_still_drops_the_old_projects_marks` — layer 1 Unit — fakes: none.
- `the_same_project_keeps_every_mark_with_its_first_moment_and_compares_with_the_last_drawn` — layer 1 Unit — fakes: none.
- `while_lost_nothing_is_marked_and_the_ledger_does_not_move` — layer 1 Unit — fakes: none — `after == self`.
- `back_from_lost_a_changed_step_is_marked_at_just_now` — layer 1 Unit — fakes: none.
- `a_part_draws_one_gone_line_and_a_later_removal_replaces_it` — layer 1 Unit — fakes: none.
- `a_mark_on_a_reading_not_drawn_is_hidden_and_returns_with_its_first_moment` — layer 1 Unit — fakes: none — its gone line too.
- `every_mark_is_a_template_filled_with_an_age_alone` — layer 1 Unit — fakes: none — no mark or gone line holds a station, seed, step, change, walk or file name.
- `each_mark_template_ends_with_the_age_and_no_period` — layer 1 Unit — fakes: none — all four templates end ` · {age}`.

#### Implement

Infer from failing tests.

# Hint: The ledger is a value; `mark` builds the next one from `self`, so drawing the same session twice yields the same view. A new mark's moment is `now`.
# Hint (matching one group): pair siblings in two passes. First pair lines whose words are identical, one to one in drawn order, preferring an earlier line with the same key. Then pair what remains by key — such a pair is a line whose words changed. An unpaired new line is new; an unpaired earlier line has left. Recurse into every pair; lines under an unpaired new line get no mark. Compare words only, never `old`, `path` or `marks_change`. The first pass keeps an unchanged station unmarked when another is inserted before it, because keys such as `open-{index}` shift.
# Hint (placing): walk the drawn lines and the record of them side by side; the record was just built from those lines, so the two trees have the same shape.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core domain::change_marks`, then `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings` and `cargo fmt --manifest-path products/ka-desk/Cargo.toml --all --check`.

Pass criteria: this task's tests pass and both checks are clean.

---

### Task 3: The groups each answer drew (`crates/ka-desk-core/src/domain/project_screen.rs`, `project_screen/running.rs`, `project_screen/stands.rs`, `project_screen/tests/state_and_parts.rs`)

**Dependencies:** Task 2

**What to build:** `ProjectScreen` says which top-level lines each reading's answer drew, and whether the header's state words came from a walk-states answer.

- `ProjectScreen` gains `pub answered: Vec<Answered>` and `pub state_from_answer: bool`. `project_screen(project, offers)` keeps its signature and still returns the unmarked screen.
- *Running now*: a `ChangeStep` group while the change-step status is `Value`, a `WalkStates` group while the walk-states status is `Value`, and a `Running` group while both are `Value` — each present even when it drew no line.
- *Where the project stands* and *Walked so far*: a `Journey` group each while `journey_status` is `Value`.
- Lines that say the same whatever a reading answers are in no group: "Reading the journey", the can't-be-shown and can't-be-reached lines, the finish line, the seeds and changes lines, the CP-439 lines.
- `state_from_answer` is true while the walk-states status is `Value`, held answers while lost included.

No existing assertion changes. `project_screen/tests/change_lines.rs` is not edited by this task.

#### Behaviours to verify

- `each_answer_names_the_lines_it_drew_in_each_part` — layer 1 Unit — fakes: none — the groups of all three parts, keys in drawn order.
- `a_reading_that_answered_with_no_line_still_has_its_group` — layer 1 Unit — fakes: none — includes the `Running` group with no keys while a walk runs.
- `the_nothing_is_running_line_belongs_to_the_running_group` — layer 1 Unit — fakes: none.
- `a_reading_not_shown_unread_or_unreachable_has_no_group` — layer 1 Unit — fakes: none.
- `a_lost_server_with_held_answers_still_names_its_groups` — layer 1 Unit — fakes: none.
- `the_state_words_come_from_an_answer_only_while_walk_states_has_one` — layer 1 Unit — fakes: none — false when not offered or unread.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core domain::project_screen`, then `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings` and `cargo fmt --manifest-path products/ka-desk/Cargo.toml --all --check`.

Pass criteria: this task's tests pass, every existing `project_screen` test still passes, and both checks are clean.

---

### Task 4: The ledger wired into the session, the screen and the desk (`crates/ka-desk-core/src/domain/session.rs`, `domain/screen.rs`, `domain/screen/project.rs`, `domain/desk.rs`, `domain/desk/tests.rs`, `domain/desk/tests/change_marks.rs`)

**Dependencies:** Task 2, Task 3

**What to build:** the published project view carries the marks, and the session remembers what was last drawn.

- `Session` gains `pub marks: ChangeMarks`, starting as `ChangeMarks::default()`, never kept in the setting.
- `pub fn screen_and_marks(session: &Session, revision: Revision) -> (View, ChangeMarks)` in `screen.rs`. For the project view body it passes the unmarked screen through `session.marks.mark(…)`, with `now` the open project's `seen_at`, and returns `Marked.after`. For every other body it returns `session.marks` unchanged. `screen(session, revision)` keeps its signature and returns the first half.
- `Desk::update` builds the view with `screen_and_marks` and stores the ledger in the same hold of the lock in which it stores the view. `publish_if_changed` keeps comparing `screen(…)` with the last view.

#### Behaviours to verify

- `a_published_change_is_marked_and_a_tick_that_changes_nothing_publishes_nothing` — layer 1 Unit — fakes: the desk's mocked ports as `desk/tests.rs` hands them through `DeskPorts`, with a scripted `JourneyServer` and a stepped `Clock`.
- `the_same_project_opened_again_by_name_keeps_the_mark_with_its_age` — layer 1 Unit — fakes: the same.
- `another_screen_advances_nothing_and_the_next_project_view_marks_the_change_at_just_now` — layer 1 Unit — fakes: the same, with a tool missing so the missing-tools screen replaces the body.
- `a_new_desk_over_the_same_setting_starts_with_no_mark` — layer 1 Unit — fakes: the same.

#### Implement

Infer from failing tests.

# Hint: `screen_and_marks` is the one function that both draws and advances. `screen` is its first half, so `publish_if_changed`'s equality check stays true for an unchanged session, because the stored ledger already records what that view drew.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core -- domain::desk domain::screen domain::session`, then `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml --workspace --all-targets -- -D warnings` and `cargo fmt --manifest-path products/ka-desk/Cargo.toml --all --check`.

Pass criteria: this task's tests pass, the existing tests named by the filter still pass unchanged, and both checks are clean.

---

### Task 5: The reworded return line (`crates/ka-desk-core/src/domain/words.rs`, `domain/project_screen/tests/change_lines.rs`)

**Dependencies:** None

**What to build:** `STANDS_BACK` takes the words `change_text.md` gives it. Its key, its place and its `· {age}` ending stay. `WALKED_BACK` and both withdrawn lines keep their words.

#### Behaviours to verify

- `the_return_line_names_stations_and_a_seed_and_claims_none_open_or_picked` — layer 1 Unit — fakes: none — on the drawn return line: "station" or "stations" and "seed" or "seeds" are each there as a whole word in any case; no word begins "open" or "pick" in any case; it ends " · just now".

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core domain::project_screen`, then `cargo fmt --manifest-path products/ka-desk/Cargo.toml --all --check`.

Pass criteria: this task's test passes and the existing `project_screen` tests still pass.

---

### Task 6: The view's new fields on the bridge (`web/src/bridge/port.ts`, `web/src/bridge/index.ts`)

**Dependencies:** Task 1

**What to build:** types only, mirroring the core by field name: `export type Mark = { readonly key: string; readonly text: string }`, `mark?: Mark` on `Line`, `state_mark?: Mark` on the project view body, and `Mark` re-exported as a type from `index.ts`. No runtime module changes.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec tsc --noEmit`, `pnpm --dir products/ka-desk/web exec oxfmt --check` and `pnpm --dir products/ka-desk/web exec vitest run tests/architecture`.

Pass criteria: all three are clean.

---

### Task 7: A line's mark, drawn and raised (`web/src/view/change-mark.ts`, `web/src/view/project-view.ts`, `web/src/style.css`, `web/tests/ui/change-marks.test.ts`, `web/tests/ui/project-view.test.ts`)

**Dependencies:** Task 6

**What to build:** the page draws the mark the view gives on a line and hands a newly given one to motion.

- `createChangeMark(doc: Document, className: string)` returns `{ element: HTMLElement; update(mark: Mark | undefined): boolean }`. `update` sets the element's text to `mark.text`, as text and never as markup. It returns true only when the key is new to this element, and false for the same key with a newer age and for no mark. The caller removes the element when `mark` is absent.
- `project-view.ts` puts the mark (class `line-mark`) inside the line's own `li`, right after the line's words and before its old mark, its "Copy path" and its nested list. The age is text of the mark's own element.
- A mark is handed to `surface.motion.rise` after the item is in the page, when `update` returned true and the project view showed that mark's key nowhere in the draw just before. A mark on a part's first draw does not rise; this holds for nested lists too.
- `style.css` gives `.line-mark` `display: inline-block` and a colour that holds 4.5 to 1 on the panel.
- The page compares no line's words with an earlier view's. It starts no animation itself.

#### Behaviours to verify

In `web/tests/ui/change-marks.test.ts`:

- `a_mark_sits_in_its_lines_own_item_after_the_words_outside_the_nested_list_and_every_button` — layer 4 UI — fakes: the bridge double of `tests/ui/support/`, handed to the renderer; fixture views.
- `the_page_draws_no_mark_the_view_does_not_give_when_a_lines_words_differ` — layer 4 UI — fakes: the same.
- `a_newly_given_mark_rises_once_and_the_lines_words_do_not_move` — layer 4 UI — fakes: the same, with `reduced_motion: false` on the view — 8 px over 240 ms.
- `a_newer_age_keeps_the_marks_node_and_starts_nothing` — layer 4 UI — fakes: the same.
- `a_replaced_key_rises_again` — layer 4 UI — fakes: the same.
- `a_mark_on_a_parts_first_draw_does_not_rise` — layer 4 UI — fakes: the same.
- `a_mark_on_a_line_nested_under_a_newly_nested_list_rises` — layer 4 UI — fakes: the same — in a part already drawn.
- `a_standing_mark_that_moves_to_another_line_does_not_rise_again` — layer 4 UI — fakes: the same — a line inserted before a marked one shifts the keys; only the inserted line's new mark rises.
- `with_motion_paused_a_new_mark_shows_its_words_and_nothing_animates` — layer 4 UI — fakes: the same — `document.getAnimations()` holds none running.
- `with_reduced_motion_a_new_mark_shows_its_words_and_nothing_animates` — layer 4 UI — fakes: the same.
- `a_mark_appearing_moves_no_focus_and_a_focused_line_that_gains_one_keeps_it` — layer 4 UI — fakes: the same.
- `no_mark_sits_inside_a_live_region` — layer 4 UI — fakes: the same.

In `web/tests/ui/project-view.test.ts` (this one may already pass; it pins today's focus rule against the added line):

- `focus_on_a_line_that_leaves_goes_to_the_line_in_its_place_when_a_gone_line_is_added` — layer 4 UI — fakes: the same — focus on the open station's "Copy path"; the next view has "No station is open.", the seed line, a `changed-gone-1` line and the finish line; focus is on "No station is open.", not on the gone line or the page.

#### Implement

Infer from failing tests.

# Hint: Collect the marks to raise while a list updates and raise them after `arrange`, as change lines are raised today, so motion can tell whether the element sits in a panel still entering. Hand the part's "has drawn" state down to its nested lists; today's per-list flag only covers top-level change lines. The keys shown in the draw just before belong to the whole project view, not to one list. `translate` does not move an inline box, hence the inline block.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/change-marks.test.ts tests/ui/project-view.test.ts tests/ui/motion.test.ts tests/ui/text-only.test.ts tests/architecture`, then `pnpm --dir products/ka-desk/web exec tsc --noEmit`, `pnpm --dir products/ka-desk/web exec oxlint --type-aware --deny-warnings` and `pnpm --dir products/ka-desk/web exec oxfmt --check`.

Pass criteria: this task's tests pass, the other files named still pass, and the three checks are clean.

---

### Task 8: The header's mark (`web/src/view/header.ts`, `web/src/style.css`, `web/tests/ui/change-marks.test.ts`, `web/tests/ui/support/screens.ts`)

**Dependencies:** Task 6, Task 7

**What to build:** the banner draws the view's `state_mark` beside the state words, and the body-wide UI tests cover every kind of mark.

- `header.ts` uses `createChangeMark` with class `header-mark`, placed after the state words and before the "Old" mark. It is handed to `motion.rise` when newly shown, except on the draw that first creates the project controls.
- `style.css` gives `.header-mark` `display: inline-block` and a colour that holds 4.5 to 1 on the banner.
- `tests/ui/support/screens.ts`: the project view body that every body-wide test draws carries one marked line, one gone line (`marks_change: true`) and a `state_mark`, so the contrast and reflow tests measure them.

#### Behaviours to verify

- `the_header_mark_sits_after_the_state_words_and_before_old` — layer 4 UI — fakes: the bridge double of `tests/ui/support/`; fixture views.
- `the_header_mark_stays_before_old_when_old_was_drawn_first` — layer 4 UI — fakes: the same.
- `a_new_header_mark_rises_once_and_the_state_words_do_not_move` — layer 4 UI — fakes: the same, with `reduced_motion: false`.
- `a_header_mark_on_the_first_draw_of_the_controls_does_not_rise` — layer 4 UI — fakes: the same.
- `a_header_mark_the_view_no_longer_gives_is_removed` — layer 4 UI — fakes: the same.

`tests/ui/reflow-and-contrast.test.ts` is not edited; it passes over the added marks.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui tests/architecture`, then `pnpm --dir products/ka-desk/web exec tsc --noEmit`, `pnpm --dir products/ka-desk/web exec oxlint --type-aware --deny-warnings` and `pnpm --dir products/ka-desk/web exec oxfmt --check`.

Pass criteria: this task's tests pass, the contrast and reflow tests pass over the marks, and the three checks are clean.

---

### Task 9: The timing tests require the mark (`web/tests/e2e/project.spec.ts`)

**Dependencies:** Task 4, Task 7

**What to build:** both two-second tests also require that, within the same 2 seconds of the scripted answer changing, the line holding "Change in flight: 2026-12-09_second" carries its mark. Everything they assert today stays: the field's text, its focus, no reload, and "79 stations" at the larger size.

#### Behaviours to verify

- `a_change_on_disk_shows_within_two_seconds_at_trackers_size` — layer 5 End-to-End — fakes: the test build with the scripted journey server (`support/project-mac.ts`) — the `li` holding the changed line has a `.line-mark` ending "· just now", inside the same 2 seconds.
- `a_change_on_disk_shows_within_two_seconds_with_seventy_nine_trail_stations_and_twenty_eight_unpicked_seeds_on_its_disk` — layer 5 End-to-End — fakes: the same — the same requirement.

#### Implement

Tests cannot go red.

Reason: Task 4 publishes the mark and Task 7 draws it, so the added requirement already holds when this task starts.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/project.spec.ts -g two_seconds`, then `pnpm --dir products/ka-desk/web exec tsc --noEmit` and `pnpm --dir products/ka-desk/web exec oxfmt --check`.

Pass criteria: both timing tests pass and both checks are clean.
