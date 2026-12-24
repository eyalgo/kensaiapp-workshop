# Tech Lead instruction — mark-the-header-and-keep-journey-words-on-reopen: mark the header when the walks reading goes or comes back, and keep the journey reading's lines through the same project opened again

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, project card `Languages:` — packet `README.md` opened (`rust/README.md`, routing to its seven concern files; the file and function budget read in `rust/conventions.md`); TypeScript — step 1, project card `Languages:` — packet `README.md` opened (`typescript/README.md`, routing to its seven concern files)
**Product root:** `products/ka-desk` — every path below is relative to it.
**Scope:** The core says which header mark stands (the withdrawal mark, the return mark or CP-505's "Updated") and keeps the journey reading's CP-439 line through the same project opened again; the page draws a header mark or a CP-439 line it already drew without moving it.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/
    src/domain.rs                                        ← modified (re-exports HeaderWords, LatestChange)
    src/domain/
      change_marks.rs                                    ← modified (mod header; Drawing; the ledger's header record)
      change_marks/
        header.rs                                        ← new (the header record, HeaderWords)
        header/tests.rs                                  ← new
        tests.rs                                         ← modified (the Shot builder)
        tests/header_and_ends.rs                         ← modified
      project.rs                                         ← modified (re-export LatestChange; keep_journey_change)
      project/
        reading_changes.rs                               ← modified (numbering, LatestChange, latest)
        reading_changes/tests.rs                         ← modified
        tests.rs                                         ← modified
      project_screen.rs                                  ← modified (state_unread)
      project_screen/tests/state_and_parts.rs            ← modified
      project_screen/tests/change_lines.rs               ← modified
      screen/project.rs                                  ← modified (HeaderWords, walks_change)
      words.rs                                           ← modified (two templates)
      desk/
        opening.rs                                       ← modified (carry the journey change)
        opening/tests.rs                                 ← modified (one `mod kept_changes;` line)
        opening/tests/kept_changes.rs                    ← new
        following/tests/withdrawal.rs                    ← modified (Gap 10)
        tests/change_marks.rs                            ← modified (`mod header;`, Gap 10)
        tests/change_marks/header.rs                     ← new
    tests/architecture/core-public-items.txt             ← modified
  web/
    src/view/header.ts                                   ← modified
    src/view/project-view.ts                             ← modified
    tests/ui/change-marks.test.ts                        ← modified
    tests/ui/project-view.test.ts                        ← modified
```

`crates/ka-desk-core/src/domain/desk/opening/tests/` does not exist yet: creating `kept_changes.rs` creates it, and `opening/tests.rs` declares it with `mod kept_changes;`. `header/` under `change_marks/` is created the same way for `header/tests.rs`.

SDD § 3 parts table read: `project-view` owns header priority, freshness and renderable view records, so every new piece of core logic below sits in `project-view`'s code. `desk-dispatch` only hands the project its own carry. `view-renderer` owns keyed DOM updates, and the rise stays started through `motion.rise`.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split:** design § 3 sub-job A1 bundles the numbering, the header record, the two templates, `state_unread` and the ledger's wiring with the Gap 10 tests. The atomic-landing edge binds only the wiring and the two Gap 10 tests (each asserts the header mark the wiring replaces), so only they are one task (Task 5). The numbering (Task 1), the header record (Task 2), the templates (Task 3) and `state_unread` (Task 4) each leave the suite green by themselves, so each is its own task.
- **Reordered / build sequence:** design § 3 says all four sub-jobs start in parallel. Inside A1, Task 5 uses what Tasks 1 to 4 make, so it comes after them; A2 splits into the method (Task 6) and its call (Task 7, which uses a file Task 5 creates). B1 and B2 use nothing and sit last. `docs/nfdr.md` § 1.2 is not violated by this order.
- **Placement kept:** `HeaderWords` is declared in `change_marks/header.rs` (Task 2) and reaches `Drawing` through `change_marks.rs`, as the design says it is re-exported from `domain.rs`. `header.rs` imports `snapshot` and `place`, and `project` (`LatestChange`, `ReadingChange`) only; it imports nothing from `change_marks.rs` itself, so the parent-and-child pair forms no cycle for the crawk check (`rust/testing.md`'s architecture test).
- **Public-item list moves with the item that adds it.** `core-public-items.txt` is a scan of every `pub` item in the crate, private modules included, so the architecture test fails the moment a task adds one without its line. The list edit is therefore in the task that adds the item (Task 1: `LatestChange`; Task 2: `HeaderWords` and the re-exports; Task 4: `state_unread`; Task 5: `Drawing`'s new fields and `ChangeMarks`), where the design lists them together. Each of those tasks' gates runs the architecture test.
- **Behaviour locked — names of the two changed Gap 10 tests.** Design § 5 says each is renamed "to say so" and gives no name. Task 5 names them `a_walk_states_withdrawal_gives_the_header_the_withdrawal_mark_and_keeps_every_standing_mark` and `a_withdrawal_or_return_gives_the_header_its_mark_and_the_return_mark_replaces_the_updated_one`, the behaviour each now asserts.
- **Behaviour added:** "a drawing whose walks change was already taken gives the standing mark again, with its stamp unchanged" sits in Task 2's list as its own case. It is CP-594's "no new mark on an age-only view" at the record's level, and design § 5's last sentence in that row covers it only by implication.
- **Behaviour added — A2's "giving way to another screen" case.** Design § 5 places it in `desk/tests/change_marks/header.rs`. The project already stays in the session through such a screen, so this case may pass on its first run. It is one behaviour among the red ones of Task 7 (`kept_changes.rs` cannot compile red-free without `keep_journey_change`'s call), so it stays in Task 7 as a regression proof for CP-596. If it is green on its first run, the developer records that in Developer Review Notes and does not manufacture a red.
- **Dead-code warnings between tasks.** `ReadingChanges::latest` (after Task 1), the header record (after Task 2) and `OpenProject::keep_journey_change` (after Task 6) are crate-visible and unused until the task that calls them. Rust warns on each. `cargo test` does not fail on a warning, and the close's `cargo clippy --workspace --all-targets -- -D warnings` runs on the finished change, where each is used. No `#[allow]` is to be added to make a task's own build quiet.
- **Words — no copy written here.** The design says Task 3's two templates are taken verbatim from `change_text.md`, which the Content Editor writes after this plan and before the developer. The plan therefore names no string. A task that publishes text cannot be finished without that file, so Task 3 says so.
- **Gate commands:** the card names no unit-tier command (the gate tool's `unit-tier` call exits 1), so each gate is narrowed to the task's own module path or test file. Rust gates run `cargo test -p ka-desk-core <module path>`, which also runs the module's doc tests, and the architecture test (`--test architecture`) where the task adds a `pub` item. Web gates run one test file through vitest. The whole suite, the Behave scenarios and clippy run once, at the close. QA's red scenarios stay red until Tasks 5, 7, 8 and 9 have all landed (design § 3).

## Corrections owed while there

- `crates/ka-desk-core/src/domain/project/reading_changes.rs:1-5` — the module doc says only what *Running now* draws is held, and `latest` now also feeds the header's mark → say the held changes are what *Running now* and the header's mark draw. Rides Task 1 (that task already opens this file).
- `crates/ka-desk-core/src/domain/change_marks.rs:55-58` and `:69-70` — the `Header` struct doc and `Drawing`'s doc say the header's words are given only while they come from an answer; the ledger now also takes words drawn while the reading is unread or not given → say so. Rides Task 5 (that task already opens this file).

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

### Task 1: The walks reading's change, numbered (`crates/ka-desk-core/src/domain/project/reading_changes.rs`, `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs`, `crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job A1 — `crates/ka-desk-core` domain: the header's withdrawal and return marks
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-593

**What to build:** `ReadingChanges` numbers each withdrawal or return it takes, per reading, and says one reading's latest change with its number. Key elements: a new `pub struct LatestChange { pub change: ReadingChange, pub number: u64 }` (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`), re-exported through `project.rs` and `domain.rs`, and a crate-visible `ReadingChanges::latest(&self, reading: Reading) -> Option<LatestChange>` that gives `None` for `Reading::Journey` and for a reading that never changed. The number is the count of changes taken for that reading, so two changes of one reading never share one. The existing `line` and `stamp` behave as they do.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs`)

- `latest_numbers_each_change_of_one_reading_in_order` — layer 1 Unit — fakes: none, a pure value — a withdrawal gives number 1, the return after it 2, a second withdrawal 3, each with its kind
- `the_two_readings_count_apart` — layer 1 Unit — fakes: none — a change of `walk_states` and one of `change_step` each start at number 1
- `a_listing_that_repeats_the_last_one_takes_no_number` — layer 1 Unit — fakes: none — the same offers taken twice leave `latest` unchanged
- `baseline_with_a_kept_value_keeps_its_numbers_and_counts_on` — layer 1 Unit — fakes: none — `baseline(offers, Some(&kept))` then a change gives the number after the kept one's
- `latest_of_the_journey_reading_is_none` — layer 1 Unit — fakes: none — `latest(Reading::Journey)` is `None`; so is `latest` of a reading that never changed
- Every existing assertion in the file stays as it is.

#### Implement

Infer from failing tests.

# Hint: Each `Track` counts the changes it has taken, and the `Latest` it makes carries that count. The count lives on the track, not on `Latest`, so `baseline`'s clone of a kept value keeps counting from where it was.

Also: add `LatestChange` to `project.rs`'s `pub use reading_changes::…` line and to `domain.rs`'s `pub use project::…` line, and update `core-public-items.txt` for the new item and both lines, until `cargo test -p ka-desk-core --test architecture` passes. Correct the module doc as *Corrections owed while there* says.

#### Verification gate

Run `(cd products/ka-desk && cargo test -p ka-desk-core domain::project::reading_changes && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, every existing test of the module passes, and the architecture test passes with the public-item list matching.

### Task 2: The header's mark record (`crates/ka-desk-core/src/domain/change_marks/header.rs`, `crates/ka-desk-core/src/domain/change_marks/header/tests.rs`, `crates/ka-desk-core/src/domain/change_marks.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** Task 1 (uses `LatestChange`)
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the header's withdrawal and return marks
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-592
- spec CP-593
- spec CP-594

**What to build:** `change_marks/header.rs` holds the header record and its rule: which mark stands beside the header's state words, as a kind and a stamp. Key elements: `pub enum HeaderWords<'a> { Unread, NotGiven(&'a str), FromAnswer(&'a str) }`, with `Unread` for the walk-states reading offered and not answered yet, `NotGiven` for words drawn while the reading is not given (not offered while connected, or unusable with nothing held), and `FromAnswer` for words drawn from its answer (CP-502 (b)'s term). A mark kind with three values, `Updated`, `WalksWithdrawn`, `WalksBack`. A record holding the last words drawn from an answer, the walks change last taken, the last words drawn while the reading was not given, and the standing mark with its kind. One method takes the drawing's `HeaderWords`, its `walks_change: Option<LatestChange>` and the drawing's `Stamper`, and gives the mark to draw. `change_marks.rs` declares `mod header;` and re-exports `HeaderWords`; `domain.rs` re-exports it from there. The ledger's own `Header` struct and `record_header` stay as they are in this task (Task 5 replaces them), so name the new record so it does not clash with `Header`. `header.rs` imports `snapshot`, `place` and `project` only, never the parent module `change_marks`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/change_marks/header/tests.rs`)

- `a_withdrawal_gives_the_withdrawal_mark_from_walk_running` — layer 1 Unit — fakes: none, a `Stamper` over a local counter — from `FromAnswer("Walk running")`, a fresh withdrawal with `NotGiven("State cannot be shown yet")` gives the withdrawal kind with a new stamp
- `a_withdrawal_gives_the_withdrawal_mark_from_words_that_already_read_cannot_be_shown` — layer 1 Unit — fakes: none — the same from `FromAnswer("State cannot be shown yet")`
- `a_return_while_the_words_are_not_from_an_answer_leaves_the_withdrawal_mark_standing` — layer 1 Unit — fakes: none — a return with `NotGiven` or `Unread` words keeps the withdrawal's stamp and takes nothing
- `a_return_gives_the_return_mark_on_the_first_answer_words` — layer 1 Unit — fakes: none — then `FromAnswer("Walk running")` gives the return kind with a new stamp
- `a_return_to_the_same_words_as_before_the_withdrawal_still_gives_the_return_mark` — layer 1 Unit — fakes: none
- `a_reading_first_listed_after_the_opening_gives_updated_when_its_answer_changes_the_words` — layer 1 Unit — fakes: none — `NotGiven(CANNOT)` views, then `FromAnswer(RUNNING)` with no walks change gives `Updated`; the same with an `Unread` view between still gives `Updated`
- `a_reading_first_listed_after_the_opening_gives_nothing_when_its_answer_keeps_the_words` — layer 1 Unit — fakes: none — `NotGiven(CANNOT)` then `FromAnswer(CANNOT)` gives no mark
- `the_projects_first_reading_gives_no_mark` — layer 1 Unit — fakes: none — `Unread` views, then `FromAnswer(RUNNING)` gives none
- `a_withdrawal_replaces_a_standing_updated_mark_and_it_never_comes_back` — layer 1 Unit — fakes: none — `Updated` standing, then a withdrawal gives the withdrawal kind; after the return, the view gives the return kind with no `Updated`, even where the words differ from the last drawn from an answer
- `the_next_answer_with_other_words_after_a_return_gives_updated_again` — layer 1 Unit — fakes: none — CP-505's comparison is against the words drawn in the return's view
- `each_change_gives_a_new_stamp` — layer 1 Unit — fakes: none — withdrawal, return, withdrawal again give three different stamps
- `a_withdrawal_and_a_return_taken_between_two_drawings_give_the_return_mark` — layer 1 Unit — fakes: none — the drawing sees the later change only, with `FromAnswer` words
- `an_updated_mark_is_drawn_on_answer_words_only_and_a_walks_mark_on_any_words` — layer 1 Unit — fakes: none — `Updated` standing with `NotGiven` words is not drawn; the withdrawal and return kinds are drawn on `Unread`, `NotGiven` and `FromAnswer` alike
- `a_walks_change_already_taken_gives_the_standing_mark_with_its_stamp_unchanged` — layer 1 Unit — fakes: none — the same `LatestChange` seen again gives no new stamp (CP-594)

#### Implement

Infer from failing tests.

# Hint: One method takes a drawing's `HeaderWords` and `walks_change` with the drawing's `Stamper`, and returns the mark to draw, as its kind and stamp. Order inside it: (1) a walks change is fresh when it is `Some` and differs from the one last taken. (2) A fresh withdrawal stamps the withdrawal mark and is taken. (3) A fresh return stamps the return mark only on `FromAnswer(w)`. It is then taken, and `w` becomes the words last drawn from an answer. On any other words it is left untaken, so the next drawing tries again, and the standing mark is left as it is. (4) With no fresh change, `FromAnswer(w)` runs CP-505's comparison: against the last words drawn from an answer when there are some, and with none yet against the last `NotGiven` words, marking only when those exist and differ. Then `w` is recorded. (5) The last `NotGiven` words are set on `NotGiven`, cleared on `FromAnswer` and left alone on `Unread`, so an unread view between them does not hide the change. (6) What is drawn: an `Updated` mark only on `FromAnswer`, as today; a walks mark on any words.

Also: update `core-public-items.txt` for `HeaderWords` and the two re-export lines, until `cargo test -p ka-desk-core --test architecture` passes.

#### Verification gate

Run `(cd products/ka-desk && cargo test -p ka-desk-core domain::change_marks && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, every existing ledger test still passes unchanged, and the architecture test passes.

### Task 3: The two header mark templates (`crates/ka-desk-core/src/domain/words.rs`, `crates/ka-desk-core/src/domain/change_marks/header/tests.rs`)

**Dependencies:** Task 2 (adds to the test file Task 2 creates)
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the header's withdrawal and return marks
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-598

**What to build:** `words.rs` gains two constants, the withdrawal mark's template and the return mark's template, each ending ` · {age}` (`words::AGE`). Their words are taken verbatim from this change's `change_text.md`, which the Content Editor writes before the developer runs; the developer writes no string of its own, and a string that cannot be placed as written goes to Developer Review Notes, never reworded. The existing `STATE_MARK` (`"Updated · {age}"`) is not changed.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/change_marks/header/tests.rs`)

- `each_header_mark_template_ends_with_the_age_and_no_final_period` — layer 1 Unit — fakes: none — each template ends ` · {age}` and has no final period
- `the_two_header_mark_templates_differ` — layer 1 Unit — fakes: none
- `neither_header_mark_claims_a_walk_started_or_stopped_or_reads_as_updated` — layer 1 Unit — fakes: none — neither holds any of the whole words "started", "stopped", "ended", "finished", "done", "new", "updated" or "changed", in any case
- `the_return_mark_holds_no_whole_word_state` — layer 1 Unit — fakes: none — in any case, because the header's words beside it may still read "State cannot be shown yet"
- `neither_header_mark_names_a_change_step_run_station_seed_or_file` — layer 1 Unit — fakes: none — neither holds "change", "step", "run", "station", "seed" or "file" as a whole word

#### Implement

Infer from failing tests.

#### Verification gate

Run `(cd products/ka-desk && cargo test -p ka-desk-core domain::change_marks::header)`.

Pass criteria: this task's tests pass and Task 2's tests still pass.

### Task 4: `ProjectScreen.state_unread` (`crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job A1 — `crates/ka-desk-core` domain: the header's withdrawal and return marks
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-592

**What to build:** `ProjectScreen` gains `pub state_unread: bool`, true exactly when the walk-states status is `Status::Unread`. `state_from_answer` and every other field are as they are.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs`)

- `the_state_is_unread_while_the_walk_states_reading_is_offered_and_has_not_answered` — layer 1 Unit — fakes: none — an opened project with the reading offered and no answer yet has `state_unread` true
- `the_state_is_not_unread_once_the_reading_is_answered` — layer 1 Unit — fakes: none
- `the_state_is_not_unread_when_the_reading_is_not_offered` — layer 1 Unit — fakes: none
- `the_state_is_not_unread_when_the_reading_is_unusable_with_nothing_held` — layer 1 Unit — fakes: none
- The existing `state_from_answer` assertions stay.

#### Implement

Infer from failing tests.

# Hint: `state_unread` reads the `walks` status `project_screen` already works out.

Also: add the field's line to `core-public-items.txt` (the `ProjectScreen` line), until `cargo test -p ka-desk-core --test architecture` passes.

#### Verification gate

Run `(cd products/ka-desk && cargo test -p ka-desk-core domain::project_screen && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass, every existing `project_screen` test still passes, and the architecture test passes.

### Task 5: The ledger gives the header's marks, and the two Gap 10 tests change with it (`crates/ka-desk-core/src/domain/change_marks.rs`, `crates/ka-desk-core/src/domain/change_marks/tests.rs`, `crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs`, `crates/ka-desk-core/src/domain/screen/project.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks/header.rs`, `crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** Task 1 (uses `LatestChange` and `latest`), Task 2 (uses the header record and `HeaderWords`), Task 3 (uses the two templates), Task 4 (uses `state_unread`)
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job A1 — `crates/ka-desk-core` domain: the header's withdrawal and return marks
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-592
- spec CP-593
- spec CP-594
- spec CP-595
- spec CP-601
- spec CP-611

**What to build:** `Drawing` drops `state_from_answer: Option<&str>` for `state: HeaderWords<'a>` and gains `walks_change: Option<LatestChange>`. `ChangeMarks` replaces its `Header` field and `record_header` with the header record of Task 2, and `mark` hands it both fields with the drawing's `Stamper`. It picks the template by the mark's kind and builds the `Mark` through `place::mark`. `screen/project.rs` builds `HeaderWords` (`state_from_answer` → `FromAnswer(state)`, else `state_unread` → `Unread`, else `NotGiven(state)`) and `walks_change` from `project.reading_changes.latest(Reading::WalkStates)`. The `Shot` builder in `change_marks/tests.rs` and the three `Drawing` literals in `change_marks.rs`'s doc tests take `state` and `walks_change`: the builder maps its `state(words)` to `FromAnswer` and its default to `Unread`, so every existing ledger test draws what it drew, and it gains a step for `NotGiven` words and one for a walks change. The two committed tests below change in this same task, because each asserts the header mark that this change replaces (the atomic-landing edge of design § 3), and keep every other assertion they hold:

- `a_walk_states_withdrawal_gives_the_header_no_mark_and_keeps_every_standing_mark` (`desk/following/tests/withdrawal.rs`) is renamed `a_walk_states_withdrawal_gives_the_header_the_withdrawal_mark_and_keeps_every_standing_mark`. `state_mark` is `None` becomes the withdrawal mark, ending "· just now". It still asserts the state words, the title and every standing mark.
- `a_withdrawal_or_return_gives_no_mark_and_ends_none_and_the_header_mark_keeps_its_key` (`desk/tests/change_marks.rs`) is renamed `a_withdrawal_or_return_gives_the_header_its_mark_and_the_return_mark_replaces_the_updated_one`. At 100 s the header mark is the withdrawal mark at "just now" with a new key. At 200 s it is the return mark at "just now", with a key different from both the withdrawal mark's and the "Updated" mark's. It still asserts the step's key, its "Updated · {age}" words at each age, and that *Running now*'s walks lines carry no mark.

`desk/tests/change_marks.rs` gains `mod header;` and `change_marks/header.rs` is new, because the parent is near its budget. `ChangeMarks::mark` keeps its early return while the server is lost, so the header record does not move and no header mark is drawn.

#### Behaviours to verify (developer adds tests as the layers below name)

In `crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs`, through `ChangeMarks::mark` with the `Shot` builder:
- `a_withdrawal_mark_key_is_first_given_once_and_ages_with_the_same_key` — layer 1 Unit — fakes: none — its key is in `first_given` in the drawing that gives it and in no later one; at 190 s after it was given it reads "· 3 min ago" with the same key
- `a_lost_drawing_draws_no_header_mark_and_leaves_the_ledger_as_it_was` — layer 1 Unit — fakes: none
- `the_first_drawing_after_a_loss_draws_the_standing_mark_again_with_its_key_and_older_age` — layer 1 Unit — fakes: none — the same walks change, the same key, the age moved on
- `a_withdrawal_first_seen_after_a_lost_drawing_gives_its_mark_at_just_now` — layer 1 Unit — fakes: none
- `another_project_or_instance_draws_no_header_mark_and_switching_back_draws_none` — layer 1 Unit — fakes: none
- `header_words_not_from_an_answer_draw_no_header_mark` (existing, line 32) passes unchanged.

In `crates/ka-desk-core/src/domain/desk/tests/change_marks/header.rs` (new), layer 1 Unit, fakes: the scripted `MockJourneyServer` and `MockClock` through `DeskPorts`, as `desk/tests/change_marks.rs` uses them:
- `a_walks_withdrawal_marks_the_header_beside_the_cannot_be_shown_words` — "Walk running", then `read_walk_states` not listed gives "State cannot be shown yet" with the withdrawal mark at "just now", and the title "tracker18 — State cannot be shown yet"
- `a_walks_return_marks_the_header_with_a_new_key` — then listed again, answering no walk running, gives the return mark at "just now" with a new key
- `a_reading_listed_after_the_opening_gives_updated_when_the_words_change` — opened with walk-states not listed, then listed answering a running walk: "Walk running" with "Updated · just now"; the same answering none gives no header mark
- `a_withdrawal_made_while_lost_gives_its_mark_after_the_server_answers` — lost, the listing without walk-states while lost, then answers: no header mark while lost, then the withdrawal mark at "just now"
- `a_standing_header_mark_is_not_drawn_while_lost_and_is_drawn_again_with_the_same_key` — a withdrawal mark at "1 min ago", then lost: `state_mark` is `None` and "Old" is shown; at "2 min ago", lost three minutes, then a listing still without the reading: the same key, "· 5 min ago"
- `a_header_mark_stays_through_the_same_project_opened_again` — a withdrawal mark at "1 min ago", the same project named again: the same key, "· 1 min ago" in the view after the opening, with the header still reading "State cannot be shown yet", never "Resting"
- `a_header_mark_ends_on_a_switch` — the owner opens ledger, then tracker18: neither view has a header mark
- `a_header_mark_stays_through_a_screen_that_hides_the_project_view` — back from such a screen, the same key and age
- `the_other_readings_going_and_coming_back_give_the_header_no_mark` — `read_change_step` withdrawn, then listed again: the header mark is unchanged at each step; `read_journey` withdrawn while "Walk running" gives no new header mark

In `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` and `desk/following/tests/withdrawal.rs`, the two Gap 10 edits above. In `change_marks/tests.rs` and the doc tests, the compile-level edits above; "Step: review keeps its key through a walks withdrawal" is the existing test's assertion and stays.

#### Implement

Infer from failing tests.

# Hint: `mark` keeps its early return while lost. The header's stamps come from the same `Stamper` over `after.issued`, so `first_given` holds the header's new key without a change. Pick the template by the mark's kind and build the `Mark` through `place::mark`, as today. `screen/project.rs` maps `state_from_answer` → `FromAnswer(state)`, else `state_unread` → `Unread`, else `NotGiven(state)`, and reads `walks_change` from `project.reading_changes.latest(Reading::WalkStates)`. The ledger keeps `None` for no header record yet, or makes the record `Default`; either way `for_project` resets it on a switch.

Also: update `core-public-items.txt` for `Drawing`'s line, `ChangeMarks`'s line (wherever its fields change) and any other line this task changes, until `cargo test -p ka-desk-core --test architecture` passes (the `HeaderWords` re-exports are Task 2's). Correct the two docs *Corrections owed while there* names.

#### Verification gate

Run `(cd products/ka-desk && cargo test -p ka-desk-core domain::change_marks && cargo test -p ka-desk-core domain::desk && cargo test -p ka-desk-core domain::project_screen && cargo test -p ka-desk-core --doc && cargo test -p ka-desk-core --test architecture)`.

Pass criteria: this task's tests pass; the two renamed tests pass with their new assertions; every other test of those paths passes with its assertions unchanged; the doc tests compile and pass; the architecture test passes.

### Task 6: `OpenProject::keep_journey_change` (`crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain/project/tests.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job A2 — `crates/ka-desk-core` domain: the journey reading's change kept through the same project opened again
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-596
- spec CP-597

**What to build:** `OpenProject` gains a crate-visible method, `keep_journey_change(&mut self, kept: Option<&JourneyChange>)`, or a name of the same meaning, called on a project just made by `OpenProject::new` and before its first `apply_journey`: a kept `Back(moment)` stands as `journey_change` with that moment; a kept `Withdrawn(moment)` stands as `journey_change` and sets `journey_returning`, so the project's next usable `read_journey` answer turns it into `Back(now)` by the existing rule in `apply_journey`; `None` changes nothing.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project/tests.rs`, and one to `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs`)

- `a_kept_return_stands_with_its_moment_through_a_valid_answer` — layer 1 Unit — fakes: none — a kept `Back(m)` gives `journey_change` `Back(m)`, and it stays so through a valid `apply_journey`
- `a_kept_withdrawal_becomes_the_return_at_the_first_usable_answer` — layer 1 Unit — fakes: none — `Withdrawn(m)` stands until the first usable `apply_journey`, which turns it into `Back(now)`
- `a_lost_answer_leaves_a_kept_withdrawal_standing` — layer 1 Unit — fakes: none
- `keeping_nothing_changes_nothing` — layer 1 Unit — fakes: none — with `None`, `journey_change` stays `None` through a valid answer, as today
- `a_kept_return_line_reads_its_age_from_the_kept_moment` — layer 1 Unit — fakes: none — in `change_lines.rs`, a return line on a project whose `journey_change` was kept through `keep_journey_change`, with `seen_at` 120 s after its moment, reads "· 2 min ago", keyed `changed-back`, with `marks_change`
- Every existing assertion in these files stays, `no_change_line_shows_while_the_server_is_lost` included.

#### Implement

Infer from failing tests.

# Hint: The method sets `journey_returning` rather than writing `Back(now)` itself, so the return is given by the one rule that gives it today, in the same view that shows the answer.

#### Verification gate

Run `(cd products/ka-desk && cargo test -p ka-desk-core domain::project:: && cargo test -p ka-desk-core domain::project_screen)`.

Pass criteria: this task's tests pass and every existing test of those paths passes unchanged.

### Task 7: An opening of the same project carries the journey change (`crates/ka-desk-core/src/domain/desk/opening.rs`, `crates/ka-desk-core/src/domain/desk/opening/tests.rs`, `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks/header.rs`)

**Dependencies:** Task 5 (adds to the test file Task 5 creates), Task 6 (calls `keep_journey_change`)
**Cites:**
- design § 1. Change Summary
- design § Sub-job A2 — `crates/ka-desk-core` domain: the journey reading's change kept through the same project opened again
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-596
- spec CP-597
- spec CP-611

**What to build:** `open()` in `desk/opening.rs` reads the outgoing project's `journey_change` when its instance and name equal the opening's, as `reading_changes_at_opening` reads `reading_changes`, and hands it to the new project through Task 6's method before `apply_journey`. Another project, or the same name in another instance, carries nothing. `opening/tests.rs` gains only its `mod kept_changes;` line.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs`, and one to `desk/tests/change_marks/header.rs`)

In `kept_changes.rs`, layer 1 Unit — fakes: the `MockJourneyServer` and `MockClock` of `desk/opening/tests.rs`, through `DeskPorts`:
- `a_kept_return_stands_through_the_same_project_opened_again` — `read_journey` withdrawn, back, and 2 min later the same project named again: the view after the opening draws "Station and seed details shown again · 2 min ago" in *Where the project stands* and "Stations walked so far shown again · 2 min ago" in *Walked so far*, keyed `changed-back`, in the same places as before
- `a_kept_withdrawal_stands_in_the_view_drawn_before_the_openings_answer_and_becomes_the_return_at_it` — `read_journey` withdrawn at 10 s, listed again at 190 s with the tick's own journey read held in flight (marked in flight, as `begin_reading` checks), and the same project named again: the in-flight view draws the withdrawal line in both parts, keyed `changed-withdrawn`, "· 3 min ago"; the view after the opening's answer draws the two return lines, keyed `changed-back`, "· just now"
- `a_kept_line_ends_on_a_switch` — a return line standing, the ledger project opened, then tracker18 again: neither view draws a CP-439 line; the same name in another instance draws none
- `a_kept_line_stands_beside_what_the_server_does_not_give` — after the opening, the kept return line stands in *Where the project stands* beside "The finish line can't be shown yet.", and the part keeps its other lines

In `desk/tests/change_marks/header.rs`, layer 1 Unit — fakes: as Task 5's:
- `a_journey_line_stays_through_a_screen_that_hides_the_project_view` — a withdrawal line of CP-439 standing, the body becomes a screen that hides the project view, then the project view again: the line is drawn with the same key and its age moved on. This may pass on its first run (the project already stays through such a screen); the red of this task is carried by the four behaviours above.

#### Implement

Infer from failing tests.

# Hint: Read the kept change from `session.project` when its instance and name equal `at`'s, before `session.project` is replaced, beside `reading_changes_at_opening`. Call the method before `project.apply_journey`.

#### Verification gate

Run `(cd products/ka-desk && cargo test -p ka-desk-core domain::desk)`.

Pass criteria: this task's tests pass and every existing test of the path passes unchanged.

### Task 8: The header draws a mark it already drew without moving it (`web/src/view/header.ts`, `web/tests/ui/change-marks.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job B1 — `web/src/view/`: the header's mark drawn again
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-599
- spec CP-600
- spec CP-602

**What to build:** `drawStateMark` in `header.ts` takes the mark's element off the page when the view gives no mark, without handing `undefined` to the `ChangeMark`, so the key the `ChangeMark` remembers survives views that give none, such as those while the server is lost. The header's mark rises when the view gives a key different from the last key the header's controls drew, and the controls are not being drawn for the first time. Everything else in `drawStateMark` stays: the element leaves the page when no mark is given and comes back after the state words. `change-mark.ts` is not changed, so line marks behave exactly as today.

#### Behaviours to verify (developer adds tests to `web/tests/ui/change-marks.test.ts`)

- `a_header_mark_drawn_again_after_a_lost_server_has_no_animation` — layer 4 UI — fakes: none, real `createRenderer`, real `createMotion(window)` and the mock bridge as the file's helpers use them — a header mark `mark-3`, then a view with no `state_mark`, then `mark-3` again with an older age: its words show and it has no animation; `mark-4` after that rises once
- `a_header_mark_drawn_again_in_a_view_with_a_new_open_serial_has_no_animation` — layer 4 UI — fakes: as above — the same project named again, `mark-3` again with a new `open_serial`
- `a_withdrawal_style_mark_in_place_of_updated_rises_once_for_240_ms_and_the_state_words_do_not_move` — layer 4 UI — fakes: as above — `translate` from `0px 8px`; a view that changes only its age starts nothing; a view 120 ms into the rise neither restarts nor cuts it
- `a_return_style_mark_shows_its_words_and_nothing_runs_while_motion_is_stopped` — layer 4 UI — fakes: as above — with pause on, and again with reduced motion on
- `a_header_mark_that_rises_moves_no_control_and_keeps_focus_and_typed_text` — layer 4 UI — fakes: as above — while it rises "Pause motion" acts at the press, the focused control's whole focus ring stays visible and the page is not reloaded; with "a half-typed name" in the "Project name" field and focus there, a new header mark keeps the text and the focus, scrolls nothing, is not in a live region and reloads nothing
- `a_view_with_other_state_words_and_no_state_mark_draws_no_header_mark_and_runs_nothing` — layer 4 UI — fakes: as above — no `.header-mark` and nothing runs
- Every existing test of the file stays as it is.

#### Implement

Infer from failing tests.

# Hint: When the view gives no mark, take the mark's element off the page without handing `undefined` to the `ChangeMark`, so the key it remembers survives.

#### Verification gate

Run `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/change-marks.test.ts)`.

Pass criteria: this task's tests pass and every existing test of the file passes unchanged.

### Task 9: A CP-439 line drawn again after a lost server does not rise (`web/src/view/project-view.ts`, `web/tests/ui/project-view.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job B2 — `web/src/view/`: CP-439's lines drawn again after a lost server
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-599
- spec CP-602

**What to build:** A part's line list keeps the set of keys it drew in its last update for a view that was not lost (`body.lost` absent). A line with `marks_change: true` arriving in an update rises only when its key is not in that set. On an update for a lost view, the set stays as it was. In any run of views that are not lost, the set is the keys drawn just before, so the rule is today's rule unchanged there.

#### Behaviours to verify (developer adds tests to `web/tests/ui/project-view.test.ts`)

- `a_return_line_drawn_again_after_a_lost_view_shows_its_words_and_has_no_animation` — layer 4 UI — fakes: the mock bridge, as today — a CP-439 return line keyed `changed-back` standing, then a view with `lost` set and no CP-439 line, then a view without `lost` drawing the same key again
- `a_new_return_line_after_a_loss_rises_once` — layer 4 UI — fakes: the mock bridge — a `changed-withdrawn` line standing, then lost, then a view drawing `changed-back`: the return line rises once, because a new key is not "drawn again"
- `a_return_line_drawn_again_in_a_view_with_a_new_open_serial_has_no_animation` — layer 4 UI — fakes: the mock bridge
- The existing `a_return_replacing_a_withdrawal_rises_again` and `an_age_only_change_moves_nothing` pass as they stand.

#### Implement

Infer from failing tests.

# Hint: Thread whether the view is lost from `draw` through the part's `update` into its line list's `update`, nested lists included. Compare an arriving line's key against the remembered set rather than against `kept`.

#### Verification gate

Run `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/project-view.test.ts)`.

Pass criteria: this task's tests pass and every existing test of the file passes unchanged.
