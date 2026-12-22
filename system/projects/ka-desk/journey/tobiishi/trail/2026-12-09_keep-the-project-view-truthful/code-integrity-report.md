# Code Integrity Report — keep-the-project-view-truthful

Integrity: pass

The change does what its intent says. No test went red against the code, so no code was fixed. The
review added three tests the intent implies and nobody wrote, corrected one test that asserted a
literal instead of the change text's constants, and handed one layout finding on. Paths below are
relative to the product's folder, `products/ka-desk`, unless they start with `system/`.

---

## Deferrals

**None.** The newest closing marker, `developer: 2026-12-09_keep-the-project-view-truthful —
implementation complete` (6a8fcec7), carries no `Deferred:` line, so there were no deferrals to check.

## What was reviewed

The change's production code, on the branch against `main`:

- `crates/ka-desk-core/src/domain.rs` — re-exports `JourneyChange`.
- `crates/ka-desk-core/src/domain/words.rs` — the new strings and the new words of `STEP_RUN`.
- `crates/ka-desk-core/src/domain/project.rs` — the journey offer's state on the open project
  (`see_offers`, the end of a return in `apply_journey`, `seen_at`).
- `crates/ka-desk-core/src/domain/desk/following.rs` — `ask_offers` hands the offer to the open
  project in the same session hold as the connection record.
- `crates/ka-desk-core/src/domain/project_screen.rs`, `project_screen/stands.rs`,
  `project_screen/running.rs` and the new `project_screen/changed.rs` — the two parts drawn through
  the shared reading status, and the change line with its age.

And the change's tests: `domain/project/tests.rs`, `domain/desk/following/tests.rs`,
`domain/desk/tests.rs` (one fixture), `domain/project_screen/tests.rs`, `domain/screen/tests.rs` and
`crates/ka-desk-app/tests/journey_withdrawal.rs`. The Behave feature files and their steps were not
reviewed: they are QA's layer 7, run by the close.

## The intent it was checked against

- `system/projects/ka-desk/journey/tobiishi/2026-12-09_keep-the-project-view-truthful/tl_instruction.md`
  — the primary intent, Tasks 1 to 9.
- `change_spec.md` in the same folder — CP-110 to CP-124, CP-439, CP-440 and the Examples table.
- `change_design.md` in the same folder — § 3's transition table and drawing order, and the
  Architect Review Notes on the return, the loss and the age.
- `change_text.md` in the same folder — every string, checked against `words.rs` constant by constant:
  each of the fifteen new or changed constants equals the change text's words, and `STEP_PLACE` is
  unchanged, as the change text says.
- `docs/fdr.md` exists. It was not opened: the spec cites the FDR rules it rests on (R-21, R-68,
  R-124), and no question of this review turned on them.

## The tests added or fixed

Each is layer 1, with no real resource: the screen tests build values directly, and the follow-tick
tests hand `MockJourneyServer`, `MockClock` and `MockLog` in through `DeskPorts`.

**Added — `domain::project_screen::tests::a_withdrawal_then_a_return_answered_with_two_open_stations_draws_both_parts_from_that_answer`.**
Every screen test of the developer's sets the open project's offer state by hand. None drives it
through the project's own methods, so nothing proved that a withdrawal, an offer that comes back
and its first answer, taken in that order, leave the screen as CP-110, CP-112 and CP-439 say. This
test does that with the Examples' own numbers (rows 1, 2, 3, 9 and 10): withdrawn at 100 s, offered
again 3 minutes later, answered one second after that with two open stations and 80 trail entries.
It asserts that the reading held from before is not drawn while the offer awaits its answer, that the
change line then reads the withdrawal's words at "3 min ago", and that after the answer both open
stations are drawn with their paths, *Walked so far* reads 80 stations, and both change lines carry
the return's words at "just now". Example 3's "both stations show with their paths" had no test
before: the developer's answered-return test uses one station and sets the state by hand.

**Added — `domain::desk::following::tests::a_withdrawal_ages_as_the_ticks_pass_and_keeps_its_own_moment`.**
CP-439: "The time in them updates as a clock, and that update is not a change of state". The design
(§ 3 Sub-job C, and the Architect Review Notes' "the tick refreshes it each time it asks for offers
while a project is open") makes the tick's offers call what moves the age. No test covered it: the
age tests set `seen_at` by hand. This test withdraws the reading, then ticks at 10 s, 69 s and 75 s
on a server that offers no reading at all, and asserts that the published change line reads "just
now", "just now", then "1 min ago", that the view is published again when the words move, and that
the withdrawal keeps its moment of 10 s throughout. With no reading offered, no answer lands to move
the age, so only the offers call can. Checked: with the `seen_at` refresh removed from `see_offers`,
the test fails at 75 s ("just now" in place of "1 min ago"). A first version, with the other two
readings offered, passed with the refresh removed, because their answers also move `seen_at`. It
was tightened before it was kept.

**Added — `domain::desk::following::tests::a_server_lost_after_a_withdrawal_and_found_listing_read_journey_marks_the_return_once_answered`.**
The design's Architect Review Notes: when the server is found again, the change line "is replaced if
the offer changed while the server was lost", and "A loss neither makes nor clears a mark". The
developer's tests cover a loss with `read_journey` listed throughout, which marks nothing, but not a
loss that comes between a withdrawal and a return. This test withdraws the reading at 10 s, loses the
server at 20 s, and finds it at 30 s listing `read_journey` on a new server process. It asserts the
mark stays `Withdrawn` at 10 s through the loss, and that once found, the reading is read and the
project is no longer lost, the offer is current, and the mark is `Back` at 30 s.

**Fixed — `domain::project_screen::tests::the_same_unanswered_return_keeps_the_withdrawn_words`.**
It asserted `starts_with("No longer given")`, a fragment of the change text typed into the test. The
spec's Locked Answers, Gap 6, and its Examples rows 15 and 16 have every test assert through the
`words` constants, so the line shows whatever the change text gives. It now asserts each part's whole
line, `STANDS_WITHDRAWN` and `WALKED_WITHDRAWN` with the age filled. It passed before and after: the
correction makes it test the right thing, and it found no bug.

Every other test of the change was read against the intent and left as it stands. Each plan
behaviour of Tasks 2 to 9 has its test, under the name the plan gives it.

## The finding

**No bug.** Every test the review added, fixed or reached passed against the code as the developer
left it, so there was no red state and no code fix.

- **No misplacement.** Every piece of new logic is in `project-view` (see *Placement*).
- **No file split.** Every touched production file is within budget (see *Split*).
- **Test gaps closed:** three tests added and one corrected, as listed above.
- **One layout finding handed on.** `project_screen` and its three child modules import each other,
  which is an import cycle under the Rust packet's cycle rule. The change added one of the three
  cycles. It is recorded in this change's `deferred_decisions.md`, beside the open entry for the
  missing architecture test, and the call is below.

## Calls made

1. **An answer the journey slot ignores does not move `seen_at`.** The plan says every method that
   takes a `now` records it in `seen_at`. Its own test list says an answer for another opening leaves
   `seen_at` as it was, and the existing test `an_answer_from_an_older_generation_changes_nothing`,
   which the plan keeps unchanged, compares the whole project after an older-process answer. The
   developer read it as: the moment is recorded when the slot takes an answer (valid, refused or
   unusable) or on a loss, and not for an answer the slot ignores. **Taken:** the developer's reading.
   It is the only one under which the plan's own tests and the kept test all hold. It does not touch
   what `seen_at` is for, the age of a change: every tick with a project open records its moment
   through `see_offers` or `lose`, as the age test above proves. **Whose document:** the Tech Lead's
   plan, Task 3. **If ruled the other way:** `apply` records `now` before its first guard, and the
   test `an_answer_from_an_older_generation_changes_nothing` and the plan's
   `an_answer_for_another_opening_changes_nothing` change their assertion on `seen_at`.
2. **The Task 8 guard scans the five parts' words and the whole view's keys, not the whole view's
   text.** The plan asks that the serialized view's body hold none of the existing guard's tokens. In
   the lost state, the instances row's unchanged line "You can open a project once it answers." holds
   "answer". It is CP-63's line, not a control or a field. The developer scans the five parts' text for
   all five tokens, with "move" unquoted, which is stricter than the existing guard, and checks every
   key of the whole view for an exact match. **Taken:** the developer's reading. CP-440 (1) is about
   controls and fields ("no move control, no answer field and no control that sends an answer"),
   and those are keys of the view, not its words. The text this misses lies outside the five parts,
   and this change does not alter it. **Whose document:** the Tech Lead's plan, Task 8. **If ruled
   the other way:** the whole-view text scan would fail on a line this change does not own, and that
   line's words would have to change, which the spec's CP-117 does not allow.
3. **The instances row's project-name field is not offered while the server is lost.** The plan reads
   the field as offered "false in the withdrawn state and true in the others". In the lost state the
   core cannot be reached, so the field is withdrawn, as the existing test
   `the_field_is_withdrawn_with_each_line_of_cp_63_and_not_offered_while_the_core_is_not_yet`
   already states. **Taken:** the developer's assertion, offered false while withdrawn and while
   lost. It is what CP-63 already requires, and the plan's sentence did not consider the lost state.
   **Whose document:** the Tech Lead's plan, Task 8. **If ruled the other way:** CP-63's existing rule
   would have to change, which this change's spec does not ask for.
4. **The import cycle inside `project_screen` is handed on, not broken here.** The cycle rule binds,
   and a cycle whose modules all lie in one part is the developer's to break. The two cycles through
   `running.rs` and `stands.rs` were already on `main`. This change adds the one through
   `changed.rs`, whose `changed_line` the design fixed as `-> Option<Line>`, built with the parent's
   `plain`. The product has no tool that checks the rule (`cargo-modules` is neither pinned nor
   installed), and the architecture test that would check it is an open packet departure in
   `deferred_decisions.md`. **Taken:** record the cycle there, beside that entry, with a
   behaviour-preserving way to break it, and do not restructure the module here. Breaking it
   unchecked, in one module of a crate that uses the same child-to-parent imports elsewhere, would
   leave the rule unproven. It would also move code this change's design did not lay out.
   **Whose document:** the route, for `shukuba-refine`. The architecture test's unit owns the fix.
   **If ruled the other way:** a later change moves the line helpers and the reading status into a
   sibling module of the three children, with no behaviour change, and this change's tests keep
   passing.

## Placement

The parts table is `docs/SDD.md` § 3. Every piece of logic the change's code commits added was walked:

| Logic | Owning part | Where it is |
|---|---|---|
| The journey offer's state: `JourneyChange`, the four fields, `see_offers`, the end of a return in `apply_journey`, `seen_at` (`domain/project.rs`) | `project-view` ("Validated readings, freshness …") | already there |
| Handing the offer to the open project in the follow tick, and `project_on` (`domain/desk/following.rs`) | `project-view` | already there |
| The shared reading status `Status` / `status`, moved from `running.rs` (`domain/project_screen.rs`) | `project-view` ("renderable view records") | already there |
| The two parts' status-driven drawing (`project_screen/stands.rs`, `walked_part` in `project_screen.rs`) | `project-view` | already there |
| The change line and its age (`project_screen/changed.rs`, a new file the design lists) | `project-view` | already there |
| The new strings (`domain/words.rs`) | `project-view` | already there; no logic |

No move was made, so there is no `… — placement` commit.

## Split

**None.** Rust's budget is 400 counted lines per production file (`conventions.md` § *File and
function budget*). Every touched production file is within it on the branch: `project.rs` 273,
`desk/following.rs` 337, `project_screen.rs` 220, `project_screen/changed.rs` 66,
`project_screen/running.rs` 206, `project_screen/stands.rs` 141, `words.rs` 284, `domain.rs` 39. The
test files have no budget. Nothing was split, so there is no `… — split` commit.

## The language resolution

- **Rust.** Step 1 of the chain: `system/projects/ka-desk/project.md` `Languages:` names Rust and
  TypeScript. The Rust packet was read: `<CORE>/doctrine/engineering/languages/rust/README.md` and
  every concern it routes, which are `toolchain.md`, `layout.md`, `quality_gates.md`,
  `conventions.md`, `errors_logging.md`, `testing.md` and `environment.md`. Beside it,
  `<CORE>/doctrine/engineering/arch_defaults.md` and `<CORE>/doctrine/engineering/testing_doctrine.md`
  were read.
- **TypeScript.** Resolved by the same step. This change touches no TypeScript file, so its packet
  bore on nothing reviewed.
- **Held against the bar:**
  - No unit builds its own collaborator: `following.rs` reaches the server and the clock only
    through `self.ports`.
  - No unit test touches a real resource.
  - The new public items `JourneyChange` and `OpenProject::see_offers` carry `///` contracts with
    examples that run as doc tests (`conventions.md` § *Documentation comments*).
  - The age's unit sizes are module constants.
  - The change is a closed `enum`, not a string.
  - Clippy with `-D warnings` and rustfmt `--check` are clean.
  - The one departure from the bar is the import cycle in *Calls made* 4.

## Tests run

All from the change worktree's root, never the card's whole `Test command:`:

| Command | Result |
|---|---|
| `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::` (before any edit) | 266 passed, 0 failed |
| `cargo test … -p ka-desk-core --lib -- --exact` the four added or fixed tests | 4 passed, 0 failed |
| `cargo test … -p ka-desk-core --lib -- domain::project_screen::tests domain::project::tests domain::desk::following::tests domain::screen::tests` | 141 passed, 0 failed |
| `cargo test … -p ka-desk-core --doc` | 10 passed, 0 failed |
| `cargo test … -p ka-desk-app --test journey_withdrawal` | 1 passed, 0 failed |
| `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings` | clean |
| `cargo fmt --manifest-path products/ka-desk/Cargo.toml --all --check` | clean |

The close runs the card's whole `Test command:` and every Behave scenario after the security step.
