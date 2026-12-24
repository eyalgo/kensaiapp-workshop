# Tech Lead instruction — keep-the-header-word-and-show-a-loss-at-once: keep the header's and the title's words when the server is lost, and show a loss met by an opening at once

**Category:** bug
**Behaviour:** changing
**Language resolution:** Rust — step 1, project card `Languages:` — packet `README.md` opened (`rust/README.md`, routing to its seven concern files; the file and function budget read in `rust/conventions.md`, the layer-1 layout in `rust/testing.md`); TypeScript — step 1, project card `Languages:` — packet `README.md` opened (`typescript/README.md`); no TypeScript file is touched
**Product root:** `products/ka-desk` — every path below is relative to it.
**Scope:** While the open project's server is lost, the header and the title keep the words the header read just before the loss, marked "Old". An opening's `read_journey` that meets the server lost marks the open project lost in the same step, unless the answer is late. Both are the core's `domain` layer only; the page, the app crate and the ports do not change.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/
    src/domain/
      project.rs                                        ← modified (listing(), walks_listed_at_loss, lose)
      project/
        reading_changes.rs                              ← modified (the listing read back)
        reading_changes/tests.rs                        ← modified
        tests.rs                                        ← modified
      project_screen.rs                                 ← modified (the header's listing)
      project_screen/
        tests.rs                                        ← modified (one `mod header_at_a_loss;` line)
        tests/header_at_a_loss.rs                       ← new
        tests/running_now.rs                            ← modified (setup only)
        tests/state_and_parts.rs                        ← modified (setup only)
      screen/project.rs                                 ← modified (offers_of)
      desk.rs                                           ← modified (project_on moves here)
      desk/
        following.rs                                    ← modified (loses project_on)
        following/tests/lost_and_withdrawn.rs           ← modified
        opening.rs                                      ← modified (hand-off, noted generation, late check)
        opening/tests.rs                                ← modified (one `mod lost_opening;` line)
        opening/tests/lost_opening.rs                   ← new
    tests/architecture/core-public-items.txt            ← modified
```

`crates/ka-desk-core/src/domain/project_screen/tests/header_at_a_loss.rs` and `crates/ka-desk-core/src/domain/desk/opening/tests/lost_opening.rs` are new children of test files that already hold sibling children; each is declared with one `mod` line from its parent (`tests.rs`). `desk/opening/tests/` already holds `kept_changes.rs`.

SDD § 3 parts table read: `project-view` owns "validated readings, freshness, header priority … and renderable view records", so what the header reads at a loss, the listing the open project keeps, and the listing the view draws from sit in `project-view`'s code (Tasks 1, 2, 4). `desk-dispatch` owns "handing each named command and each tick to the part whose rule it is", so the moved `project_on` and the opening's hand-off sit in its code (Tasks 3, 4). No new module, edge or part is added beyond the one `desk.rs` → `domain::project` import `change_design.md` § 2 names.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split — sub-job A cut into Task 1 and Task 2.** Design § 3 gives A as one sub-job. Task 1 makes the listing readable and copies it when a loss begins (`ReadingChanges` read, `OpenProject::listing()`, `walks_listed_at_loss`, its capture in `lose`), and it leaves the suite green by itself: the field is `pub` and `lose` reads `listing()`, so nothing is dead code under `cargo clippy -D warnings`. Task 2 is the header rule and the committed tests whose setup it changes. Only the header rule and the two Gap 5 setups are the atomic-landing pair in § 3, so only they are one task.
- **Task split — sub-job C cut into Task 3 and Task 4; sub-job B joins Task 4.** Design § 3 gives C one sub-job and builds B before it. B (`screen/project.rs` `offers_of`) has no test of its own: § 5's B row says its only test is C's late cases. Written as a task of its own it would have none (Step 2's no-coverage row), and its arm is observable only where a core is unreachable while the open project is not lost, a state that arises only from a late lost answer. So B joins the late check as one task, Task 4 (CP-629). The hand-off itself (CP-616, CP-617, CP-618) is Task 3, and its tests do not need B. Build order becomes A, then the hand-off, then the late check with B. `docs/nfdr.md` § 1.2 is not touched by the new order.
- **Placement kept — the late check sits in `opening.rs`.** Design § 2 puts the comparison beside CP-78's generation check, where only the opening holds the generation it asked at. The rule it serves is `project-view`'s freshness, and the open project's own `lose` applies it. Kept as designed.
- **Tick-level cases moved from C to Task 2.** Design § 5 files `following/tests/lost_and_withdrawn.rs` under C. Its new cases assert the header words after a withdrawal and a loss, so they go red and green with Task 2's header rule. Left with C they would sit in a task whose subject was already green, with no red phase. The file is in the design's files table and is not over its budget.
- **Public-item line moves with the item.** `core-public-items.txt` is a scan of every `pub` item, so the architecture test fails the moment the field is added without its line. The line is edited in Task 1, the task that adds `walks_listed_at_loss`; Task 1's gate runs the architecture test. Task 3 also runs it, for the one new import edge.
- **Behaviour added (Task 1):** a `ReadingChanges` value never given a listing reads the walks reading as not listed. § 5 omits it, and the committed `a_lost_server_marks_the_header_and_the_title_old_with_no_walks_reading_held` relies on it: it calls `lose` on a project built without a baseline and still asserts "State cannot be shown yet".
- **Behaviour added (Task 4):** a core with no connection when the opening asked counts as older than any generation, so a connection recorded before the lost answer lands makes it late. § 3 C states it under *Exposes* and § 5 has no case for it.
- **Behaviour added (Task 3):** a loss met by an opening when no project is open marks nothing. The committed `a_lost_opening_answer_opens_nothing_and_shows_the_unreachable_line` already covers it, so the gate runs it and Task 3 adds no new test for it.
- **Gap 5 tests widened to a gate, not a rewrite.** Spec Gap 5 and design § 5 allow any other committed test the suite shows failing on this change to change only its setup. Several committed tests set `lost_since` directly (`walked_and_change_ages.rs`, `stands.rs`, `change_lines.rs`, `running_now.rs` line 259, `state_and_parts.rs` lines 251, 265, 410, `screen/tests.rs`, `scene/tests.rs`); reading them, none asserts the header words, so none is expected to change. Task 2's gate runs the whole `project_screen`, `screen`, `scene` and `desk::following` modules to catch one that does.
- **Hints carried.** Each hint in design § 4 is carried into its task's `#### Implement`. B's hint and C's late-check hint (the 50-line ceiling of `land`) are in Task 4. A hint that carried an implementation was cut back to the approach.
- **Gates are narrowed.** The card names no unit-tier command (`gate_suite.py unit-tier` exits 1), so each gate names the task's own modules by their path filter with `cargo test -p ka-desk-core --lib`, from the product's folder. The whole suite runs once, at the close.
- **Nothing dropped.** Every behaviour of design § 5 reaches a task: the `reading_changes` and `project/tests.rs` rows to Task 1; the `header_at_a_loss.rs`, `running_now.rs`, `state_and_parts.rs` and `lost_and_withdrawn.rs` rows to Task 2; the first six cases of the `lost_opening.rs` row to Task 3; its late cases and B's row to Task 4; the architecture row to Tasks 1 and 3.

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

### Task 1: The open project keeps the listing it had when a loss began (`crates/ka-desk-core/src/domain/project/reading_changes.rs`, `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs`, `crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain/project/tests.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job A — `domain`, `project-view`: the header's words at a loss
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-612
- spec CP-614
- spec CP-624

**What to build:** The open project records, when a loss begins, whether the listing in force named `read_walk_states`, and keeps that answer for the whole loss. Key elements:
- `ReadingChanges` gains a crate-visible read of the listing it holds: the two readings' `listed_before`, with the journey flag the caller gives, as an `Offers`. A value never given a listing reads both as not listed.
- `OpenProject` gains a crate-visible `listing() -> Offers`: `journey` is `journey_offered`, the other two come from that read.
- `OpenProject` gains `pub walks_listed_at_loss: bool`, `false` on a new project, beside its siblings. `lose` sets it from `listing().walk_states` only when the loss begins (`lost_since` is `None` on entry) and never otherwise. It is read only while `lost_since` is `Some`; nothing reads it yet.
- `core-public-items.txt`: the `OpenProject` struct line gains the new field, in the position the struct declares it.

#### Behaviours to verify (developer adds tests to the layer folders named below)

- `a_value_never_given_a_listing_reads_every_reading_as_not_listed` — layer 1 Unit — fakes: none — in `domain/project/reading_changes/tests.rs`; a default `ReadingChanges` read back with the journey flag given gives `change_step` and `walk_states` not listed and the journey flag as given
- `the_baseline_offers_are_the_listing_read_back` — layer 1 Unit — fakes: none — in `reading_changes/tests.rs`; a baseline built from offers with `walk_states` listed reads `walk_states` listed and `change_step` as the offers said
- `a_taken_listing_replaces_the_listing_and_a_withdrawal_reads_back_as_not_listed` — layer 1 Unit — fakes: none — in `reading_changes/tests.rs`; after `take` of a listing that drops `walk_states`, the read gives it not listed, and a later listing that names it again gives it listed
- `the_listing_read_carries_the_journey_flag_it_is_given` — layer 1 Unit — fakes: none — in `reading_changes/tests.rs`; the journey flag is the argument's, whatever the two readings held
- `the_projects_listing_is_its_journey_flag_with_the_two_readings_listing` — layer 1 Unit — fakes: none — in `domain/project/tests.rs`; `listing()` gives `journey_offered` with the two readings' last listing
- `a_loss_copies_the_walks_reading_as_listed_when_it_began` — layer 1 Unit — fakes: none — in `project/tests.rs`; a project whose listing named `read_walk_states`, then `lose`, has `walks_listed_at_loss` true
- `a_loss_copies_the_walks_reading_as_withdrawn_when_it_began` — layer 1 Unit — fakes: none — same file; a listing that dropped `read_walk_states` before `lose` gives `walks_listed_at_loss` false
- `a_listing_taken_during_the_loss_leaves_the_copy_as_it_was` — layer 1 Unit — fakes: none — same file (CP-614); after `lose`, a `ReadingChanges::take` that changes the walks listing and a second `lose` of the same loss leave `walks_listed_at_loss` as copied
- `a_later_loss_after_a_valid_answer_copies_the_listing_again` — layer 1 Unit — fakes: none — same file (CP-614, "a later loss starts again"); after a loss, a valid answer that ends it, a listing that withdraws `read_walk_states` and a new `lose`, the field reads false

#### Implement

Infer from failing tests.

# Hint: Capture before `lost_since` is filled, keyed on whether it was `None` on entry — the same "first moment only" shape `get_or_insert_with` already gives `lost_since`. A second `lose` in the same loss changes neither.

#### Verification gate

Run this task's own tests by their path filters, from the product's folder: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::project::reading_changes::tests domain::project::tests) && (cd products/ka-desk && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, the two filtered modules pass with every committed assertion unchanged, and the architecture test passes with the new `OpenProject` line.

### Task 2: The header and the title keep the words they showed when the server was lost (`crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/project_screen/tests.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/header_at_a_loss.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs`, `crates/ka-desk-core/src/domain/desk/following/tests/lost_and_withdrawn.rs`)

**Dependencies:** Task 1 (the header reads `walks_listed_at_loss`, and the new tests set it and call `lose`)
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job A — `domain`, `project-view`: the header's words at a loss
- design § 4. Code Strategy
- design § 5. Test Additions
- design § Architect Review Notes
- spec CP-612
- spec CP-613
- spec CP-614
- spec CP-615
- spec CP-619
- spec CP-621
- spec § Locked Answers (the divergence record — self-review 2026-12-24)

**What to build:** `project_screen` decides the header's state words, the title, `state_from_answer` and `state_unread` from one walk-states listing: `walks_listed_at_loss` while `lost_since` is `Some`, `offers.walk_states` while connected. While lost the header reads "Walk running" only where the reading was listed at the loss and its held answer reads a walk as running, and "State cannot be shown yet" in every other case. `state_unread` is never true while lost, and `state_from_answer` is false where the reading was not listed at the loss. The title takes the same words with "Old". While connected every output is as today. `old` and every part's own status call keep today's inputs (CP-619). The `project_screen` doc comment says which listing the header reads, since it now differs from the parts'.

The committed tests `a_lost_server_keeps_the_state_it_last_read_marked_old` (`tests/running_now.rs`) and `a_lost_server_with_held_answers_still_names_its_groups` (`tests/state_and_parts.rs`) set `lost_since` directly and never the new field. They change in setup only: each sets `walks_listed_at_loss = true` beside its `lost_since`, and every assertion stays. They are one task with the header rule because no green point lies between them (§ 3, atomic-landing edge). `tests.rs` gains one line, `mod header_at_a_loss;`.

#### Behaviours to verify (developer adds tests to `domain/project_screen/tests/header_at_a_loss.rs` and `domain/desk/following/tests/lost_and_withdrawn.rs`)

Each `header_at_a_loss.rs` case builds a lost project directly and hands `project_screen` `Offers::default()` as a lost project's offers, unless it says otherwise.

- `a_walk_held_as_running_then_withdrawn_then_lost_keeps_state_cannot_be_shown_yet_old` — layer 1 Unit — fakes: none — running walk held, `walks_listed_at_loss` false: state "State cannot be shown yet", `old` "Old", title "tracker18 — State cannot be shown yet · Old"
- `a_walk_held_as_running_and_still_listed_at_the_loss_keeps_walk_running_old` — layer 1 Unit — fakes: none — listed at the loss: "Walk running", "Old", title "tracker18 — Walk running · Old"
- `a_walks_reading_listed_with_no_answer_at_the_loss_keeps_state_cannot_be_shown_yet_old` — layer 1 Unit — fakes: none — listed, nothing held: "State cannot be shown yet" with "Old"
- `a_walks_answer_reading_no_walk_running_at_the_loss_keeps_state_cannot_be_shown_yet_old` — layer 1 Unit — fakes: none — listed, held answer with no running walk: "State cannot be shown yet" with "Old"
- `a_project_opened_while_the_reading_was_not_listed_then_lost_keeps_state_cannot_be_shown_yet_old` — layer 1 Unit — fakes: none — built through `ReadingChanges::baseline` without `walk_states`, then `lose`: "State cannot be shown yet" with "Old"
- `the_words_stay_whatever_the_core_lists_while_the_project_is_lost` — layer 1 Unit — fakes: none — CP-614; the same lost project under `everything_offered()`, `without_walk_states()` and `Offers::default()` gives the same state and title
- `the_header_and_the_title_never_read_resting_or_not_read_yet_while_lost` — layer 1 Unit — fakes: none — CP-615; over every case above, neither phrase is in the state or in the title
- `a_walks_reading_not_listed_at_the_loss_gives_no_answer_and_no_unread_state` — layer 1 Unit — fakes: none — `state_from_answer` false and `state_unread` false
- `running_now_still_holds_the_walk_marked_old_beside_a_header_that_cannot_be_shown_yet` — layer 1 Unit — fakes: none — CP-619; withdrawn then lost: *Running now* still shows the held walk marked old, while the header reads "State cannot be shown yet"
- `a_withdrawal_then_a_loss_over_ticks_reads_state_cannot_be_shown_yet_old_and_stays` — layer 1 Unit — fakes: `Mocks` (a journey server scripted tick by tick; the clock), handed in through `DeskPorts` — in `following/tests/lost_and_withdrawn.rs`; a walk read as running, a tick's listing that withdraws `read_walk_states`, then a tick's listing that is unreachable: "State cannot be shown yet" with "Old" and the matching title; three more lost ticks leave both unchanged
- `a_server_that_answers_again_after_a_withdrawal_and_a_loss_follows_the_readings` — layer 1 Unit — fakes: `Mocks`, as above — same file (CP-614); a tick that answers with `read_walk_states` listed and the walk running shows "Walk running" with no "Old"
- `a_withdrawal_made_while_connected_then_a_second_loss_keeps_state_cannot_be_shown_yet_old` — layer 1 Unit — fakes: `Mocks`, as above — same file (CP-614)

#### Held by review

- The header's words while connected are unchanged — held by the committed `project_screen::tests::state_and_parts` cases, which this task's gate runs with every assertion as committed, and by reading the diff to see that the connected branch still feeds `offers.walk_states`.

#### Implement

Infer from failing tests.

# Hint: One header walk-states listing — the field while lost, `offers.walk_states` while connected — feeds one header status: `status(&walk_states, true, lost)` where listed, `CannotBeShown` where not. `running`, the words, the title, `state_from_answer` and `state_unread` all read that status, so they cannot disagree. `old` and the parts' own `status(…, offers.walk_states, lost)` calls stay as they are.

#### Verification gate

Run this task's own tests and the modules that set a lost project by path filter, from the product's folder: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::project_screen domain::screen domain::scene domain::desk::following)`.

Pass criteria: this task's tests pass, and every committed test in those modules passes with its assertions unchanged. The two Gap 5 tests differ from the base only in their setup.

### Task 3: A loss met by an opening reaches the open project in the same step (`crates/ka-desk-core/src/domain/desk.rs`, `crates/ka-desk-core/src/domain/desk/following.rs`, `crates/ka-desk-core/src/domain/desk/opening.rs`, `crates/ka-desk-core/src/domain/desk/opening/tests.rs`, `crates/ka-desk-core/src/domain/desk/opening/tests/lost_opening.rs`)

**Dependencies:** Task 2 (its tests assert the header and title words Task 2 builds)
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job C — `domain`, `desk-dispatch`: an opening's loss reaches the open project
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-616
- spec CP-617
- spec CP-618
- spec CP-621
- spec CP-630

**What to build:** An opening's `Answer::Lost` still records the loss on the connection as today and then, in the same hold, hands the loss to the open project on that core. Key elements:
- `project_on` moves from `desk/following.rs` into `desk.rs`, unchanged and private, so both children use one lookup. `following.rs` loses its copy and changes nothing else. `desk.rs` gains an import of `domain::project` (`OpenProject`) for it.
- In `desk/opening.rs` the opening's `lose` takes the moment, calls `Connections::lose` as today and keeps the failure it returns, then calls `OpenProject::lose(now)` on `project_on(session, &at.core)`. Everything else of the opening is as today: nothing opens, the typed name stays, the field's control is withdrawn through the connection mark with today's words, the failure is logged, the next tick tries again.
- An open project on another core is not touched. An open project on a core another instance shares is.
- `opening/tests.rs` gains one line, `mod lost_opening;`.

#### Behaviours to verify (developer adds tests to `domain/desk/opening/tests/lost_opening.rs`)

Every case hands the desk the crate's `Mocks` through `DeskPorts`: a journey server whose `read_journey` answers lost for the opening, the clock, the log, settings. Where a project is open it is tracker18 of "/a" with a walk read as running.

- `a_lost_opening_of_another_project_on_the_same_core_marks_the_open_project_lost_at_once` — layer 1 Unit — fakes: `Mocks` — CP-616; the owner names ledger of "/a" and its read is lost; the view right after, with no tick, carries `lost`, "Old" on every held reading and the title "tracker18 — Walk running · Old"; ledger does not open and tracker18 stays
- `after_a_withdrawal_a_lost_opening_keeps_state_cannot_be_shown_yet_old` — layer 1 Unit — fakes: `Mocks` — CP-616 with CP-612; the same, after a tick that withdrew `read_walk_states`; the title is "tracker18 — State cannot be shown yet · Old"
- `a_lost_opening_of_a_project_of_another_instance_on_the_same_core_marks_the_open_project_lost` — layer 1 Unit — fakes: `Mocks` — CP-617; an instance "/sat" sharing "/a"'s core; the opening of a "/sat" project is lost; tracker18 of "/a" shows `lost` and "Old"
- `a_lost_opening_of_the_open_project_itself_marks_it_lost_and_keeps_it_open` — layer 1 Unit — fakes: `Mocks` — CP-616; tracker18 opened again by name and lost; `lost` and "Old", and the project stays open with its serial
- `a_lost_opening_on_another_core_leaves_the_open_project_untouched` — layer 1 Unit — fakes: `Mocks` — CP-617; tracker18 has no `old`, no `lost`, and the same state and title
- `a_lost_opening_still_opens_nothing_keeps_the_name_withdraws_the_control_and_logs_one_line` — layer 1 Unit — fakes: `Mocks` — CP-618, CP-630; in each case above, nothing opens, the "Project name" field keeps the typed name, the field is withdrawn with `WITHDRAWN_UNREACHABLE`, and the log gets today's one line
- `the_next_answer_after_an_openings_loss_shows_reading_again_and_clears_the_marks` — layer 1 Unit — fakes: `Mocks` — CP-616's end; after the opening's loss, a tick whose listing and reading answer shows "Reading again", and `old` and `lost` go

#### Implement

Infer from failing tests.

# Hint: Keep today's `connections.lose(…)` call and the failure it returns first. Then, in the same hold, hand `now` to `project_on(session, &at.core)`'s `lose`, as `ask_offers` does under one hold, so no publish sees the connection mark without the project's. `land` is at its 50-line ceiling: keep its lost arm one call, and add no line to it.

#### Verification gate

Run this task's own tests and the desk's modules by path filter, from the product's folder: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::desk) && (cd products/ka-desk && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass; every committed `domain::desk` test passes with its assertions unchanged, `a_lost_opening_answer_opens_nothing_and_shows_the_unreachable_line` and the older-process opening test included; the architecture test passes with the one new `desk.rs` → `domain::project` edge and no cycle.

### Task 4: A late lost answer marks nothing on the open project (`crates/ka-desk-core/src/domain/desk/opening.rs`, `crates/ka-desk-core/src/domain/desk/opening/tests/lost_opening.rs`, `crates/ka-desk-core/src/domain/screen/project.rs`)

**Dependencies:** Task 1 (`OpenProject::listing()`), Task 3 (the hand-off the late check gates, and `lose` taking the moment)
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job B — `domain`, `project-view`: the open project's view on a core marked unreachable
- design § Sub-job C — `domain`, `desk-dispatch`: an opening's loss reaches the open project
- design § 4. Code Strategy
- design § 5. Test Additions
- design § Architect Review Notes
- spec CP-629
- spec CP-618
- spec CP-621

**What to build:** An opening's lost answer is late where the core's connection generation, when the answer lands, is newer than the one noted when the opening asked; a late answer does not mark the open project lost, and the open project's view stays as it was. Two pieces, one behaviour:
- `desk/opening.rs`: `ask_and_apply` notes `connections.generation(core)` in the hold that already calls `start_reading`, and the opening's `lose` passes over the hand-off to `OpenProject::lose` when the core's generation is newer than the noted one. A core with no connection when the opening asked counts as older than any (`Option<Generation>` ordering already puts `None` below any `Some`). The connection mark, the failure line and the retry are as today.
- `screen/project.rs` `offers_of`: where the core's connection is `Unreachable` and the open project is not lost, the view draws from the project's own `listing()`. A core that is `Connected` gives its offers as today. `NotYet`, or `Unreachable` with the project lost, gives `Offers::default()` as today. `offers_of` therefore needs the open project beside the listed instance.

#### Behaviours to verify (developer adds tests to `domain/desk/opening/tests/lost_opening.rs`)

Every case hands the desk `Mocks`, with tracker18 of "/a" open and a walk read as running. The late cases set up at the `land` seam: the test module, a child of `opening.rs`, calls its private `land` on a session it builds, with the generation noted when the opening asked.

- `a_lost_opening_answer_after_the_core_listed_again_marks_nothing_on_the_open_project` — layer 1 Unit — fakes: `Mocks` — CP-629; the opening asks at generation 1; before its lost answer lands the core is recorded `Connected` at generation 2; right after, the open project is not lost, and its state, title, `old` and parts are those before the answer; the field is withdrawn as today and ledger does not open
- `a_lost_opening_answer_after_the_core_answered_a_reading_marks_nothing_on_the_open_project` — layer 1 Unit — fakes: `Mocks` — the same, with a reading of generation 2 having answered after the listing
- `a_listing_at_the_same_generation_taken_after_the_ask_still_marks_the_open_project_lost` — layer 1 Unit — fakes: `Mocks` — not late: a listing of the same server process, taken after the ask and before the lost answer, leaves the answer's loss marking the project (Architect Review Notes, the late answer); this case already passes after Task 3 and pins the guard's boundary
- `a_core_with_no_connection_when_the_opening_asked_counts_as_older_than_any_generation` — layer 1 Unit — fakes: `Mocks` — a connection recorded after the ask, before the lost answer, makes the answer late

#### Held by review

- `offers_of`'s `Unreachable`-and-not-lost arm has no test of its own: its observable is the late cases above, which assert the open project's header, title, `old`, `lost` and parts as they were. The arm and the other three branches are held by reading the diff against § 3 Sub-job B's list.

#### Implement

Infer from failing tests.

# Hint: Lateness is the comparison CP-78's `is_from_an_older_process` makes, applied to the noted generation in place of the answer's own. `land` is at its 50-line ceiling (lines 158–207 at the base): carry the noted generation with the token in one value, or by another route that adds no line to `land`, and keep the lost arm one call, to the opening's `lose`. `offers_of` needs the open project beside the listed instance; its `match` gains the `Unreachable`-and-not-lost arm.

#### Verification gate

Run this task's own tests and the modules it changes by path filter, from the product's folder: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::desk::opening domain::screen)`.

Pass criteria: this task's tests pass, and every committed test in those modules passes with its assertions unchanged.
