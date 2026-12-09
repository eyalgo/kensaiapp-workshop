# Tech Lead instruction — keep-the-project-view-truthful: the open project view says only what the journey server gives

**Category:** bug
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened, and its concern files read (conventions, layout, errors and logging, quality gates, testing, gate environment); TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened; this change touches no TypeScript file
**Product root:** `products/ka-desk` — every path below is relative to it.
**Scope:** While a project is open and its server is connected but no longer lists `read_journey`, *Where the project stands* and *Walked so far* say they cannot be shown yet (CP-110, CP-111) and return on their own (CP-112); each change is marked in words with its age (CP-439); the line under a step that shares its name stops using the word "run" (CP-116); one composed test proves it (CP-119).

---

## Project layout

```
products/ka-desk/
  crates/
    ka-desk-core/src/
      domain.rs                                  ← modified (re-exports JourneyChange)
      domain/
        words.rs                                 ← modified (new constants; STEP_RUN's words)
        project.rs                               ← modified (journey offer state)
        project/
          tests.rs                               ← modified (layer 1)
        desk/
          following.rs                           ← modified (hands the offer on)
          following/
            tests.rs                             ← modified (layer 1)
        project_screen.rs                        ← modified (reading status moves in; walked part)
        project_screen/
          stands.rs                              ← modified
          running.rs                             ← modified (reading status moves out)
          changed.rs                             ← new
          tests.rs                               ← modified (layer 1)
        screen/
          tests.rs                               ← modified (layer 1)
    ka-desk-app/tests/
      journey_withdrawal.rs                      ← new (layer 2)
```

The module set is unchanged: every edit is inside `ka-desk-core`'s `domain`, and the one new file, `changed.rs`, is a submodule of `project_screen` (`project_screen.rs` declares `mod changed;`). No port, adapter, command, view field or web file changes. The parts table of `docs/SDD.md` § 3 puts every piece of logic in `project-view`, in `crates/ka-desk-core`; no task puts logic anywhere else.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split — Sub-job A:** the design's one sub-job holds two jobs. Its new constants are copy that no test can assert (Task 1, review-verified). Its `STEP_RUN` words sit on the design's atomic-landing edge with the update of `two_steps_named_audit_each_show_their_run` (Task 2), so that pair is one task and the constants cannot share it: the pair is test-first, the constants are not.
- **Task split — Sub-job D:** the design bundles three responsibilities: the stands part, the walked part, and the change line with its age rules. They are Task 5, Task 6 and Task 7. Each is independently testable and leaves the suite green. The reading status (`Status`, `status`) moves into `project_screen.rs` inside Task 5, because Task 5 is the first task that needs it from there; running.rs imports it from there in the same task, so no task leaves two copies.
- **Task order — change line last in the core:** the change line (Task 7) is built after the two parts it sits in (Tasks 5 and 6), so `changed_line` is never an unused function at any task's landing. Tasks 5 and 6 therefore assert the first and the last line of each part and the absence of every held line, and Task 7 asserts each part's whole list of lines in order. Task 7 changes no assertion Task 5 or Task 6 made.
- **Behaviour locked — `changed_line` for another part:** the design fixes `changed_line(project, part: PartKey)` and says it is called for two parts only. The input leaves open what it gives for the other three keys. Pinned to `None`, because no words exist for them. The design's signature is kept; narrowing it to a two-valued type would change the design's interface.
- **Behaviour added — Task 3:** an answer for another opening (`open_serial` differs) changes neither `journey_returning` nor `journey_change`, and does not move `seen_at`. It is implied by `apply`'s first guard and absent from design § 5. Also added: `OpenProject::new` sets the four new fields as the design says (§ 3 Sub-job B, and § 5's *Switching project drops the change line* edge).
- **Behaviour added — Task 4:** a tick with no project open asks the clock for nothing it did not ask for before, and an offers answer from a core other than the open project's core leaves the project untouched. Both are implied by § 3 Sub-job C's "when the core's server is connected and the open project is on that core", and absent from § 5.
- **Behaviour added — Task 5 and Task 6:** a `read_journey` answer that fails its check, with no value held before it, draws the unavailable line. `change_design.md` Architect Review Notes logs this as reachable by construction, and § 5 asserts no test of it. It is pinned here because the status move makes it a behaviour of both parts.
- **Behaviour locked — the two readings of "unavailable" take their key and position from the design:** `journey-unavailable` at index 0 of *Where the project stands*, `count-unavailable` at index 0 of *Walked so far*. Task 5 asserts the first for CP-115's focus place. Task 6 asserts the second so the two parts read alike.
- **Task shape — Task 8 and Task 9:** both are already-green. Their subjects are built by earlier tasks of this plan, and I read the existing guard test `no_view_holds_a_move_control_or_an_answer_field` (`domain/screen/tests.rs`) and the project view's words: no constant in `words.rs` holds `answer`, `approve`, `reject` or `send`, and the project view draws no key named `move`. Neither task has a red phase to manufacture.
- **Hints carried:** the hints of design § 4 for B, C, D and E are carried into Tasks 3, 4, 5, 7 and 9. Their last sentences are cut back to the approach. The D hint is split across Tasks 5 and 7 by what each task builds.
- **Packet — doc example:** `conventions.md` § *Documentation comments* requires a `///` with a worked example, run as a test, on each public item. `JourneyChange` and `OpenProject::see_offers` are new public items, so Task 3 carries that as a rule held by review. The existing public items of the crate carry no example, and this change does not add them.
- **The required architecture test is not planned:** `deferred_decisions.md` already holds it as an open packet departure, handed on by `development-design` with its reason. This plan adds no task for it.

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

### Task 1: The new published words (`crates/ka-desk-core/src/domain/words.rs`)

**Dependencies:** None

**What to build:** The constants the later tasks draw their words through, each holding the change text's string verbatim. Where `change_text.md` is in the change folder, every string comes from it and is never reworded. Where it gives a string no place, record that in Developer Review Notes and add nothing of your own.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `words.rs` `AGE` is exactly `"{age}"`, and `AGE_COUNT` is exactly `"{age count}"` — the placeholders design § 3 Sub-job A fixes.
- `words.rs` `STANDS_CANNOT_BE_SHOWN` — equals the change text's line saying the open stations and the seed being worked cannot be shown yet, and names both.
- `words.rs` `WALKED_COUNT_CANNOT_BE_SHOWN` — equals the change text's line saying the number of stations walked cannot be shown yet.
- `words.rs` `STANDS_WITHDRAWN` and `WALKED_WITHDRAWN` — each equals the change text's words saying the part changed and when, and each holds `{age}` once.
- `words.rs` `STANDS_BACK` and `WALKED_BACK` — each equals the change text's words on the return, names what can be shown again (the open stations and the seed; the number of stations walked), holds `{age}` once, and says nothing of anything that could not be shown.
- `words.rs` `AGE_JUST_NOW`, `AGE_MINUTES`, `AGE_HOURS`, `AGE_DAYS` and `AGE_ONE_DAY` — each equals the change text's string; the middle three each hold `{age count}` once; `AGE_JUST_NOW` and `AGE_ONE_DAY` hold none.
- `words.rs` `STEP_PLACE` — changed only where `change_text.md` gives that line new words; otherwise it reads as at the base. Either way it still says the step's place cannot be shown yet.
- `words.rs` no other constant's words change, and `STEP_RUN` is untouched by this task: `git diff "$(git merge-base main HEAD)" -- products/ka-desk/crates/ka-desk-core/src/domain/words.rs` shows only added lines, apart from `STEP_PLACE` where the change text gave it words.

#### Implement

Verified by review — no test.

#### Verification gate

Run a narrowed command that reaches what the task changes: `cargo check --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --locked`, from the change worktree's root. Never the card's whole `Test command:` — the whole suite runs once, at the close.

Pass criteria: every criterion above is met on reading the diff; the check exits 0 with no warning.

---

### Task 2: The step's run line without the word "run" (`crates/ka-desk-core/src/domain/words.rs`, `crates/ka-desk-core/src/domain/project_screen/tests.rs`)

**Dependencies:** None

**What to build:** `STEP_RUN` takes the change text's words, keeping its `{run name}` placeholder and no form of "run" outside it (CP-116). The test that asserted the old literal words changes with it, because the pair has no green point between them: this task's two edits are one task.

#### Behaviours to verify (developer modifies `domain::project_screen::tests`)

- `two_steps_named_audit_each_show_their_run` (modified) — layer 1 Unit — fakes: none — each `audit` step's run line holds its run name exactly as given (`audit-a`, `audit-b`) and, outside that name, no form of "run" ("run", "runs", "running", "ran") in any letter case; the `place` line follows it; the lone `merge` step has no run line. It builds the expected text through `words::STEP_RUN` and `words::fill`, and asserts the absence of "run" over the words that remain once the run name is taken out.
- `a_run_name_that_itself_holds_run_is_shown_as_given` — layer 1 Unit — fakes: none — two steps named `plan` with run names `run-1` and `run-2` show `run-1` and `run-2` unchanged; only the line's own words are free of "run".

#### Implement

Infer from failing tests.

#### Verification gate

Run this task's own tests by their ids: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- --exact domain::project_screen::tests::two_steps_named_audit_each_show_their_run domain::project_screen::tests::a_run_name_that_itself_holds_run_is_shown_as_given`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: both tests pass (`2 passed; 0 failed`).

---

### Task 3: The journey offer on the open project (`crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/src/domain/project/tests.rs`)

**Dependencies:** None

**What to build:** `OpenProject` learns whether `read_journey` is offered, whether an offer that came back still awaits its first answer, the last CP-439 change, and the latest moment it was given (design § 3 Sub-job B).

- `pub enum JourneyChange { Withdrawn(Moment), Back(Moment) }`, re-exported from `domain.rs` beside `OpenProject`.
- Four `pub` fields on `OpenProject`, set by `OpenProject::new`: `journey_offered: bool` (`true`), `journey_returning: bool` (`false`), `journey_change: Option<JourneyChange>` (`None`), `seen_at: Option<Moment>` (`None`).
- `pub fn see_offers(&mut self, journey: bool, now: &Moment)` follows the design's transition table. In every case it records `now` in `seen_at`.

  | Held before | `journey` | After |
  |---|---|---|
  | offered, not returning | `true` | unchanged |
  | offered, not returning | `false` | not offered; `journey_change = Withdrawn(now)` |
  | offered, returning | `true` | unchanged |
  | offered, returning | `false` | not offered, not returning; `journey_change` unchanged |
  | not offered | `true` | offered, returning; `journey_change` unchanged |
  | not offered | `false` | unchanged |

- `apply_journey` keeps its signature. When the journey slot takes the answer (a valid answer, or a refused or unusable one from the current server process) and `journey_returning` is set, it clears `journey_returning` and sets `journey_change = Back(now)`.
- Every method that takes a `now` (`apply_journey`, `apply_change_step`, `apply_walk_states`, `lose`, `end_reading_again`, `see_offers`) records it in `seen_at`, keeping the later of the held moment and `now` by `since_start`.
- `lose` leaves `journey_offered`, `journey_returning` and `journey_change` as they are.

#### Behaviours to verify (developer adds tests to `domain/project/tests.rs`)

- `a_new_project_has_the_journey_offered_and_no_change_and_nothing_seen` — layer 1 Unit — fakes: none — the four fields read `true`, `false`, `None`, `None`.
- `a_listed_journey_changes_nothing_while_offered` — layer 1 Unit — fakes: none — rows 1 and 3: `see_offers(true, …)` on an offered project, returning or not, leaves offered, returning and the change as they were.
- `a_withdrawal_marks_withdrawn_at_that_moment` — layer 1 Unit — fakes: none — row 2.
- `a_withdrawal_while_returning_ends_the_return_and_keeps_the_earlier_change` — layer 1 Unit — fakes: none — row 4: the change is neither replaced nor cleared, because the parts never showed the reading in between.
- `an_offer_that_comes_back_is_offered_and_returning_and_keeps_the_change` — layer 1 Unit — fakes: none — row 5.
- `a_second_withdrawal_before_any_answer_keeps_the_first_moment` — layer 1 Unit — fakes: none — row 6, and the first `Withdrawn` moment is the one that stays.
- `a_valid_answer_ends_a_return_and_marks_back_at_its_moment` — layer 1 Unit — fakes: none — the slot takes the answer; `journey_returning` clears; the change is `Back` at that answer's `now`.
- `a_refused_or_unusable_answer_from_the_current_process_ends_a_return_the_same_way` — layer 1 Unit — fakes: none — the held value is kept and marked old; the change is `Back` at that `now`.
- `an_answer_that_does_not_take_the_slot_leaves_a_return_standing` — layer 1 Unit — fakes: none — `Answer::NotOffered`, `Answer::Lost` and an answer from an older server process each leave `journey_returning` set and the change as it was.
- `an_answer_for_another_opening_changes_nothing` — layer 1 Unit — fakes: none — an arrival whose `open_serial` differs leaves the return, the change and `seen_at` as they were.
- `a_valid_answer_with_no_return_pending_marks_no_change` — layer 1 Unit — fakes: none — an ordinary answer on an offered, not-returning project leaves `journey_change` as it was.
- `a_loss_leaves_the_offer_state_and_the_change_as_they_were` — layer 1 Unit — fakes: none — `lose` after a withdrawal and after a return: offered, returning and change are unchanged.
- `seen_at_keeps_the_latest_moment_across_every_method_that_takes_one` — layer 1 Unit — fakes: none — each of the six methods, given a moment earlier than the held one, does not move `seen_at` back; given a later one, moves it forward.

The existing tests of `domain::project::tests` keep passing unchanged.

#### Held by review

- Each new public item (`JourneyChange`, `OpenProject::see_offers`) carries a `///` contract; `see_offers` carries a worked example that runs under `cargo test --doc` (`conventions.md` § *Documentation comments*). The example is a doc test, outside the seven layers.

#### Implement

Infer from failing tests.

# Hint: `apply` returns what the slot did, the crate's own `Landed`, so `apply_journey` can end a return on the two outcomes that changed the slot. The offer's states are the transition table above, over two booleans plus the held `JourneyChange`.

#### Verification gate

Run this task's own tests by their ids, or a narrowed command that runs them: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::project::tests`, and `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --doc see_offers`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: every test of `domain::project::tests` passes, the existing ones included, and the doc example passes.

---

### Task 4: Handing the offer to the open project (`crates/ka-desk-core/src/domain/desk/following.rs`, `crates/ka-desk-core/src/domain/desk/following/tests.rs`)

**Dependencies:** Task 3

**What to build:** `ask_offers` also takes `now` from the clock port when a project is open, and, inside the same `adjust` hold that records the connection, when the core's server is connected and the open project is on that core, calls `see_offers(offers.journey, &now)` on the project. This is the same core match `lose_project_on` makes. No other step of the tick changes, and no `read_journey` call is sent while it is not listed (CP-119).

#### Behaviours to verify (developer adds tests to `domain/desk/following/tests.rs`)

- `a_tick_whose_offers_drop_read_journey_sends_no_read_journey_call_and_marks_the_project_withdrawn` — layer 1 Unit — fakes: `MockJourneyServer` (its `offers` listing `read_journey` on one tick and not on the next) and `MockClock` through `counting_clock`, both handed in through `DeskPorts` — the project is marked `Withdrawn` at that tick's moment, the project stays open, and the mock records no `read_journey` call on that tick.
- `a_later_tick_that_lists_read_journey_again_reads_it_in_the_same_tick_and_marks_the_project_back` — layer 1 Unit — fakes: as above — the tick calls `read_journey`, the project ends marked `Back`, and it takes one tick (CP-112's 2-second bar, which the 500 ms tick meets).
- `a_server_that_cannot_be_asked_and_then_lists_read_journey_marks_no_change` — layer 1 Unit — fakes: as above — one unreachable tick, then one that lists `read_journey`: `journey_change` stays `None` and the project stays open.
- `a_tick_with_no_project_open_makes_no_clock_call_for_the_offers` — layer 1 Unit — fakes: as above — the mock clock has no `now` expectation for it, and the tick passes.
- `an_offers_answer_from_another_core_leaves_the_open_project_untouched` — layer 1 Unit — fakes: as above — two cores, the project on one; the other core's answer changes neither the offer state nor `seen_at`.

Modify only where an existing test's `MockClock` has no `now` expectation for a tick with a project open: it gains one, and no assertion changes.

#### Implement

Infer from failing tests.

# Hint: take `now` once per `ask_offers`, before the loop, when the core is unreachable or a project is open. Hand the offer on inside the same `adjust` closure as `connections.record`, so that no publish from another thread can see a connection's offers and the project's offer apart.

#### Verification gate

Run this task's own tests by their ids, or a narrowed command that runs them: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::desk::following::tests`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: every test of `domain::desk::following::tests` passes, the existing ones included.

---

### Task 5: *Where the project stands* from the reading status (`crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/project_screen/stands.rs`, `crates/ka-desk-core/src/domain/project_screen/running.rs`, `crates/ka-desk-core/src/domain/project_screen/tests.rs`)

**Dependencies:** Task 1 (`STANDS_CANNOT_BE_SHOWN`), Task 3 (the offer's state on `OpenProject`)

**What to build:** The part draws through the reading status *Running now* already uses (CP-110, CP-112, CP-114).

- `Status` and `status(held, offered, lost)` move from `running.rs` into `project_screen.rs` as `pub(super)`, unchanged in behaviour; `running.rs` imports them from there.
- The journey reading's status is `status(&project.journey, offers.journey && !project.journey_returning, project.lost_since.is_some())`. An offer that came back reads as not offered until its first answer lands.
- `stands_part(project: &OpenProject, offers: Offers) -> Part` (it was `stands_part(&Held<Journey>)`). On `Value` it draws the open-station lines and the seed line as today, with today's old marks. On `CannotBeShown` it draws one line, key `journey-unavailable`, `STANDS_CANNOT_BE_SHOWN`, no old mark, no path. On `Unread` or `Unreachable` it draws nothing. The finish line stays last. `project_screen` passes `offers` to it, and keeps its own signature.

#### Behaviours to verify (developer adds tests to `domain/project_screen/tests.rs`)

Each is built over a held journey with the open station "Look", a picked seed and 79 trail entries.

- `with_the_reading_offered_the_stands_part_reads_as_before` — layer 1 Unit — fakes: none — the open-station, reached-when and seed lines, as the existing tests assert.
- `withdrawn_while_connected_the_stands_part_says_it_cannot_be_shown_and_draws_nothing_held` — layer 1 Unit — fakes: none — the first line is `journey-unavailable` holding `STANDS_CANNOT_BE_SHOWN`; the last is the finish line; no open-station, reached-when, seed, seed-station or count line, no path, no `NO_STATION_OPEN`, no `NO_SEED_PICKED`; no line carries an old mark.
- `an_offer_that_came_back_and_is_not_yet_answered_reads_as_withdrawn` — layer 1 Unit — fakes: none — with `journey_returning` set and the held value from before the withdrawal, the lines are those of the previous test.
- `an_offer_that_came_back_and_was_answered_draws_the_reading` — layer 1 Unit — fakes: none — with `journey_returning` cleared by the answer, the open-station and seed lines are drawn and `journey-unavailable` is gone (CP-112).
- `lost_after_a_withdrawal_keeps_the_held_reading_marked_old` — layer 1 Unit — fakes: none — with `lost_since` set and nothing offered, the lines are drawn from the held reading with `Old · read at` marks (CP-114), and `journey-unavailable` is not drawn.
- `an_unusable_answer_while_offered_keeps_the_previous_value_marked_old` — layer 1 Unit — fakes: none — the previous value is drawn with its old mark.
- `a_journey_answer_that_failed_its_check_with_nothing_held_says_it_cannot_be_shown` — layer 1 Unit — fakes: none — offered, no value, `unusable` set: the part holds `journey-unavailable`.
- `the_unavailable_line_stands_where_the_first_open_station_stood` — layer 1 Unit — fakes: none — index 0 of the part in the withdrawn state, the index of the first open station's line in the offered state (CP-115).
- `the_header_the_title_and_running_now_read_the_same_whether_or_not_the_journey_is_offered` — layer 1 Unit — fakes: none — the screens built with `journey` offered and not offered agree on `title`, `state`, `old`, `lost`, `reading_again` and the *Running now* part (CP-113).

The existing tests keep passing unchanged: `while_lost_every_line_drawn_from_a_held_reading_carries_its_old_mark`, `a_lost_server_keeps_the_state_it_last_read_marked_old`, `a_reading_no_longer_offered_shows_nothing_it_held_and_says_it_cannot_be_shown_yet`.

#### Implement

Infer from failing tests.

# Hint: the `journey-unavailable` line takes the place of the first line the withdrawal removes, at the same index, which is where the page hands a removed line's focus (CP-115); the page needs no change.

#### Verification gate

Run this task's own tests by their ids, or a narrowed command that runs them: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::project_screen::tests`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: every test of `domain::project_screen::tests` passes, Task 2's and the existing ones included.

---

### Task 6: *Walked so far* from the reading status (`crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/project_screen/tests.rs`)

**Dependencies:** Task 1 (`WALKED_COUNT_CANNOT_BE_SHOWN`), Task 3 (the offer's state), Task 5 (the reading status in `project_screen.rs`)

**What to build:** `walked_part(project: &OpenProject, offers: Offers) -> Part` (it was `walked_part(&OpenProject)`) draws the station count through the same status (CP-111). On `Value` it draws the count line as today, with today's old mark. On `CannotBeShown` it draws one line, key `count-unavailable`, `WALKED_COUNT_CANNOT_BE_SHOWN`, no old mark. On `Unread` or `Unreachable` it draws nothing. The seeds and changes lines follow, as today. `project_screen` passes `offers` to it.

#### Behaviours to verify (developer adds tests to `domain/project_screen/tests.rs`)

Each is built over a held journey with 79 trail entries.

- `with_the_reading_offered_walked_shows_the_count_as_before` — layer 1 Unit — fakes: none — `79 stations` (through the words constants), then the seeds and changes lines; the existing `walked_shows_seventy_nine_stations_with_the_two_lines` keeps passing unchanged.
- `withdrawn_while_connected_walked_says_the_count_cannot_be_shown_and_keeps_the_other_two_lines` — layer 1 Unit — fakes: none — the first line is `count-unavailable` holding `WALKED_COUNT_CANNOT_BE_SHOWN`; the last two are the seeds and changes lines; no "79" text, no `WALKED_*STATION*` text, no "0 stations", no old mark.
- `an_offer_that_came_back_and_is_not_yet_answered_walked_reads_as_withdrawn` — layer 1 Unit — fakes: none.
- `an_offer_that_came_back_and_was_answered_walked_shows_the_count` — layer 1 Unit — fakes: none — `80 stations` after the answer (CP-112).
- `lost_after_a_withdrawal_walked_shows_the_held_count_marked_old` — layer 1 Unit — fakes: none (CP-114).
- `a_journey_answer_that_failed_its_check_with_nothing_held_says_the_count_cannot_be_shown` — layer 1 Unit — fakes: none.

#### Implement

Infer from failing tests.

#### Verification gate

Run this task's own tests by their ids, or a narrowed command that runs them: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::project_screen::tests`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: every test of `domain::project_screen::tests` passes.

---

### Task 7: The change line beside each part (`crates/ka-desk-core/src/domain/project_screen/changed.rs`, `crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/project_screen/stands.rs`, `crates/ka-desk-core/src/domain/project_screen/tests.rs`)

**Dependencies:** Task 1 (the words), Task 3 (`journey_change`, `seen_at`), Task 5 (the stands part), Task 6 (the walked part)

**What to build:** `changed.rs` words the last withdrawal or return beside a part, with its relative age (CP-439). `project_screen.rs` declares `mod changed;`, and the two parts call it.

- `pub(super) fn changed_line(project: &OpenProject, part: PartKey) -> Option<Line>`. It gives `None` while the server is lost, `None` when `journey_change` is `None`, and `None` for any part other than *Where the project stands* and *Walked so far*. Otherwise one line, key `changed`, no path, no old mark, whose text is the part's `*_WITHDRAWN` or `*_BACK` constant with `{age}` filled by the age of the change.
- The age is `seen_at` minus the change's moment, by `since_start`, saturating at zero; it reads the change's own moment when nothing was seen after it. It is worded as `AGE_JUST_NOW` below 60 seconds, then `AGE_MINUTES` in completed minutes below one hour, then `AGE_HOURS` in completed hours below 24 hours, then `AGE_ONE_DAY` for one completed day and `AGE_DAYS` for more. A count is never rounded up.
- *Where the project stands* draws the change line after its journey lines and before the finish line. *Walked so far* draws it after the count line and before the seeds and changes lines.

#### Behaviours to verify (developer adds tests to `domain/project_screen/tests.rs`)

- `the_change_line_reads_just_now_at_zero_and_at_fifty_nine_seconds` — layer 1 Unit — fakes: none — `AGE_JUST_NOW`.
- `the_change_line_counts_whole_minutes_and_never_rounds_up` — layer 1 Unit — fakes: none — one minute at 60 s, 59 minutes at 3 599 s.
- `the_change_line_counts_whole_hours_and_never_rounds_up` — layer 1 Unit — fakes: none — one hour at 3 600 s, 23 hours at 86 399 s.
- `the_change_line_counts_whole_days` — layer 1 Unit — fakes: none — `AGE_ONE_DAY` at 86 400 s, two days at 172 800 s.
- `a_change_later_than_the_latest_moment_seen_reads_just_now` — layer 1 Unit — fakes: none — the saturation at zero.
- `with_nothing_seen_after_the_change_the_age_reads_the_changes_own_moment` — layer 1 Unit — fakes: none — `seen_at` is `None`.
- `a_withdrawal_adds_the_change_line_beside_each_part` — layer 1 Unit — fakes: none — *Where the project stands* holds exactly `journey-unavailable`, `changed`, the finish line, in that order; *Walked so far* holds exactly `count-unavailable`, `changed`, `seeds`, `changes`; the `changed` lines hold `STANDS_WITHDRAWN` and `WALKED_WITHDRAWN` with the age filled; neither carries a path or an old mark (CP-439).
- `the_same_unanswered_return_keeps_the_withdrawn_words` — layer 1 Unit — fakes: none — offered again and not answered: the change is still the withdrawal.
- `a_return_replaces_the_words_and_keeps_the_key` — layer 1 Unit — fakes: none — after the answer, each `changed` line holds `STANDS_BACK` / `WALKED_BACK` with the age, and is still keyed `changed`; the lines of `Where the project stands` read the reading's lines then `changed` then the finish line.
- `no_change_line_shows_while_the_server_is_lost` — layer 1 Unit — fakes: none — lost after a withdrawal and lost after a return (CP-114); once found again the line comes back with its age.
- `an_offered_project_that_never_changed_has_no_change_line` — layer 1 Unit — fakes: none.
- `no_other_part_has_a_change_line` — layer 1 Unit — fakes: none — `changed_line` gives `None` for the waits, running and next parts.

#### Implement

Infer from failing tests.

# Hint: the age is a floor division of the elapsed `Duration`'s whole seconds by 60, 3 600 and 86 400, chosen by the first threshold the elapsed time is below. The change line's key is the same `changed` in both of its states, so the page keeps its node while the words move from the withdrawal to the return.

#### Verification gate

Run this task's own tests by their ids, or a narrowed command that runs them: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::project_screen::tests`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: every test of `domain::project_screen::tests` passes.

---

### Task 8: Nothing asks for a move, in each state (`crates/ka-desk-core/src/domain/screen/tests.rs`)

**Dependencies:** Task 5, Task 6, Task 7

**What to build:** Guard tests over the whole session (CP-440's (1) and (3)) in the states this change adds. No production file changes.

#### Behaviours to verify (developer adds tests to `domain/screen/tests.rs`)

- `the_project_view_holds_no_move_control_or_answer_field_in_each_state_of_the_journey_reading` — layer 1 Unit — fakes: none — built as a whole `Session` in the four states offered, withdrawn, offered again and answered, and lost; the serialized view's body holds none of the forbidden tokens the existing `no_view_holds_a_move_control_or_an_answer_field` names.
- `the_instances_row_keeps_its_project_name_field_and_names_no_project_found_in_a_folder` — layer 1 Unit — fakes: none — the row's field reads `offered` false in the withdrawn state and true in the others; no row or line names a project other than the open one.

#### Implement

Tests cannot go red.

Reason: the states they build are drawn by Tasks 3 to 7 of this plan, and the project view has never drawn a move control or an answer field: no constant in `words.rs` holds `answer`, `approve`, `reject` or `send`, and the existing guard over the other bodies passes. If either test goes red, STOP and surface it, because that is a defect and not a missing red phase.

#### Verification gate

Run this task's own tests by their ids, or a narrowed command that runs them: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::screen::tests`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: every test of `domain::screen::tests` passes.

---

### Task 9: The composed test for a withdrawn and returning reading (`crates/ka-desk-app/tests/journey_withdrawal.rs`)

**Dependencies:** Task 4, Task 5, Task 6

**What to build:** One layer-2 test file over `tests/common/composed.rs`, whose server script keeps an `McpHandle` the test uses to change the listed tools (CP-119). Approach: `compose`'s `script_for` closure builds a `ScriptedMcp`, pushes its `handle()` into a shared vector, then returns `.script()`, as `journey_server.rs`'s `a_reading_absent_and_then_listed_is_used_only_once_listed` does.

#### Behaviours to verify (developer adds the file)

- `a_journey_reading_the_server_stops_listing_is_not_called_and_is_used_again_once_listed` — layer 2 Integration — fakes: the scripted MCP server through the recording launcher, and the native mocks of `tests/common/composed.rs` — open "tracker18" with the three readings listed. `set_tools` without `read_journey`, then `follow_once`: no further `read_journey` call is recorded on the handle; *Where the project stands* holds `journey-unavailable` and *Walked so far* holds `count-unavailable`, and neither part has a line from the earlier answer. `set_tools` with `read_journey` again, then `follow_once`: a `read_journey` call is recorded, both parts draw its answer, and the desk was never reopened.

#### Implement

Tests cannot go red.

Reason: the behaviour is built by Tasks 4, 5 and 6 of this plan, which this task depends on, so no test of it can be made to fail first.

#### Verification gate

Run this task's own tests by their ids, or a narrowed command that runs them: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test journey_withdrawal`, from the change worktree's root. Never the card's whole `Test command:`.

Pass criteria: the test passes (`1 passed; 0 failed`).
