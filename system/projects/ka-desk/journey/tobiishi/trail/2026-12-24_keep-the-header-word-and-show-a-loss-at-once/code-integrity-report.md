# Code integrity report — 2026-12-24_keep-the-header-word-and-show-a-loss-at-once

Integrity: pass

The code already does what its intent says. Every test the change carries, and the two places where
this review made the tests stronger, pass against the code as the developer left it. No code was
changed. Two tests of the opening's loss asserted less than the intent asks, so this review widened
them. That is the whole finding.

## Deferrals

**None.** The newest closing marker, `developer: 2026-12-24_keep-the-header-word-and-show-a-loss-at-once — implementation complete`
(1bdb3612), carries no `Deferred:` line, so the four checks have nothing to run on.

## What was reviewed

The change's code under `products/ka-desk/crates/ka-desk-core/`, every file the branch alters
against `main` at 4cba1aad:

- `src/domain/project.rs`, `src/domain/project/reading_changes.rs`: the listing in force read back
  (`ReadingChanges::listing`, `OpenProject::listing`), and `walks_listed_at_loss`, copied in `lose`
  when a loss begins.
- `src/domain/project_screen.rs`: the header's one walk-states listing (`header_walks`), which feeds
  the words, the title, `state_from_answer` and `state_unread`.
- `src/domain/screen/project.rs`: `offers_of`'s arm for a core marked unreachable while the open
  project is not lost.
- `src/domain/desk.rs`, `src/domain/desk/following.rs`: `project_on` moved into `desk.rs`, with no
  change to how it works.
- `src/domain/desk/opening.rs`: `Asked`, the generation noted at the ask, and the opening's `lose`
  with its hand-off to the open project and its late check.
- `tests/architecture/core-public-items.txt`, and the test files of Tasks 1 to 4.

The page (`web/`), the app crate and the ports are unchanged, as the design says. The Behave
scenarios QA committed belong to QA's step. The close runs them, and this review did not judge them.

## The intent it was checked against

- `tl_instruction.md`, Tasks 1 to 4 with their *Behaviours to verify* and *Held by review* lists:
  the primary intent.
- `change_spec.md`, CP-612 to CP-630: the behavioural rules behind the plan.
- `change_design.md`, § 3 Sub-jobs A to C, § 5 Test Additions, and the Architect Review Notes. The
  design is cited because the plan's tasks cite it, and because it carries the reading of CP-629
  that the plan builds (*Calls made*, call 3).
- `deferred_decisions.md`: the design's *reading set aside* entry for CP-629.
- `docs/fdr.md` exists, and it was read only through the spec's citations (R-102, R-123).
- `docs/SDD.md` § 3, the parts table, was read for the placement step.

Each behaviour in the plan was walked against the tests that claim it:

| Intent | Proved by |
|---|---|
| Task 1: the listing read back, and the copy at a loss (CP-612, CP-614, CP-624) | `reading_changes/tests.rs`, four cases; `project/tests.rs`, six cases, including the new project's default |
| Task 2: the header and the title through a loss (CP-612 to CP-615, CP-619) | `header_at_a_loss.rs`, nine cases; `lost_and_withdrawn.rs`, three tick-level cases; the two Gap 5 setups, where only the setup changed |
| Task 3: an opening's loss reaches the open project at once (CP-616 to CP-618) | `lost_opening.rs`, six cases, widened by this review (below) |
| Task 4: a late lost answer marks nothing (CP-629), and `offers_of`'s arm | `lost_opening.rs`, four cases, the two late ones widened by this review (below) |
| The architecture row (CP-623) | `cargo test -p ka-desk-core --test architecture`, 9 passed |

## The tests added or fixed

Both are fixes to tests in `crates/ka-desk-core/src/domain/desk/opening/tests/lost_opening.rs`.
Each test asserted less than the intent asks.

1. **The view right after an opening's loss is now checked whole, against what a loss the follow
   loop finds draws.** CP-616 asks the first view after the step to show "everything CP-91 lists
   for a loss": the lost line naming the open project's instance and the time read, "every held
   reading marked "Old" with the time it was read", and the header and the title. The request asks
   for it "exactly as a loss found by the follow loop does". The plan's Task 3 cases say the view
   "carries `lost`, "Old" on every held reading and the title". The four marking cases checked only
   that a lost line existed, the header's own "Old", and the words. No part's lines were checked.
   A new helper, `assert_shown_as_a_loss_the_follow_loop_finds`, builds the expected screen the way
   the follow loop's loss reaches it: the same open project, lost through `OpenProject::lose` at
   the opening's moment, drawn with an empty listing, as `offers_of` gives a lost project on a core
   marked unreachable. The helper then requires the published view to equal it in the lost line,
   the header's old mark, the words, the title and every part. It also requires the held walk's
   line in *Running now* to be marked old. Four cases now call it: the same core with another
   project, the same core after a withdrawal, another instance on the same core, and the open
   project opened again.
2. **The late cases now also require the parts to stay as they were.** CP-629 says the open project
   "keeps the view it has". The plan's Task 4 cases say "its state, title, `old` and parts are those
   before the answer". The plan's *Held by review* line says `offers_of`'s arm is proved only by
   those cases, which "assert the open project's header, title, `old`, `lost` and parts as they
   were". The shared `Shown` value compared the title, the words, the old mark, the lost line and
   "Reading again", and not the parts. `Shown` now carries the parts too. The two late cases, and
   the other-core case's before-and-after comparison, compare them as well.

**Proof that the widened check means something.** With `offers_of`'s arm changed to list
`read_change_step` and `read_journey` as not offered, the header stays "Walk running" with no
"Old". The comparison before this review therefore passes. Run under that change, the two late
cases now fail on "state, title, old, lost, reading again and parts": 8 passed, 2 failed. The
change was then reverted, and the file is unchanged on the branch.

## The finding

**No bugs.** The code matches its intent in every behaviour the plan names, and no red test was
found, so there is no red commit and no code fix.

- Two tests were widened, as described above. Neither went red.
- No misplacement and no split (below).
- The production code holds to the bar. No unit builds its own collaborator. No unit test touches
  a real resource: each desk case hands in the crate's `Mocks` through `DeskPorts`, and each project
  case uses plain values. Every touched production file is within the 400-line budget, and every
  touched test file within the 800-line budget. `land` stays at its 50 lines.
- Reading the diff, as the plan asks under *Held by review*:
  - **Task 2.** While connected, the header reads `offers.walk_states` exactly as at the base.
    `header_walks` gives `status(…, true, false)` where the reading is listed and `CannotBeShown`
    where it is not, which is the same as the base's `status(…, offers.walk_states, false)`. `old`
    and every part keep their own `offers` inputs (CP-619).
  - **Task 4.** `offers_of` has four outcomes, and each matches § 3 Sub-job B's list: `Connected`
    gives its offers. `Unreachable` with the project not lost gives `project.listing()`. `NotYet`
    gives an empty listing, and so does `Unreachable` with the project lost.

## Calls made

1. **CP-618's "the "Project name" field keeps the typed name" is not asserted in the core's tests.**
   - *Question:* the plan's Task 3 case `a_lost_opening_still_opens_nothing_keeps_the_name_withdraws_the_control_and_logs_one_line`
     asks for it, and the developer recorded it as not delivered. Is that a missing test?
   - *Readings weighed:* (a) a core test owes it; (b) the core holds nothing that could show it.
   - *Taken:* (b). The view's `ProjectField` carries no typed-text value, and the session keeps the
     typed name only while the opening is in flight (`session/opening.rs`). The lost answer ends
     the opening (`end_opening`), so after that the text exists only in the page. The page keeps
     it, and the committed page test the spec's *Verified Claims* ran holds it:
     `a_withdrawal_line_appearing_keeps_the_typed_text`. The rest of that case is checked in every
     `lost_opening.rs` case: nothing opens, the control is withdrawn with `WITHDRAWN_UNREACHABLE`,
     and the log gets one line. The log is checked through the mock's `times(1)` expectation, which
     a dropped desk verifies.
   - *Whose document:* the Tech Lead's plan (`tl_instruction.md`, Task 3).
   - *If reversed:* the core would have to hold the typed text after an opening ends. That is a
     new piece of state the spec does not ask for, and a design change, not a test.
2. **What "exactly as a loss found by the follow loop does" is checked against.**
   - *Question:* CP-616's view could be checked part by part with hand-written expected lines, or
     against the screen the follow loop's own loss draws.
   - *Taken:* the second. The request's words are a comparison with the follow loop's loss, and
     the follow loop marks a loss through `OpenProject::lose` and draws a lost project with an
     empty listing (`following.rs` `ask_offers`; `offers_of`). The oracle repeats that path and
     shares no code with the opening's hand-off, so it fails if the hand-off misses the project,
     marks it at another moment, or leaves a part unmarked.
   - *Whose document:* the spec (`change_spec.md`, CP-616), the Product Owner's.
   - *If reversed:* the expected parts would be written out line by line. That is a larger test
     that proves the same thing.
3. **The late cases are held to the design's reading of CP-629, not to the spec's letter.**
   - *Question:* CP-629 counts any usable answer from the same core after the ask, a listing or a
     reading, as making the lost answer late. The design and the plan count only an answer from a
     newer server process (a newer connection generation).
   - *Taken:* the plan's and the design's reading. The test
     `a_listing_at_the_same_generation_taken_after_the_ask_still_marks_the_open_project_lost`
     stands as written. The design set the letter aside on recorded grounds: the adapter answers one
     request per core at a time, and the spec's own Locked Answers Gap 7 limits the exception to a
     lost answer that comes back "after that core has already answered again". That decision, and
     its *reading set aside* entry in `deferred_decisions.md`, were made upstream. This review did
     not make them and does not reverse them.
   - *Whose document:* the Architect's design, against the Product Owner's spec. The open
     `deferred_decisions.md` entry hands the choice to `shukuba-refine`.
   - *If reversed:* the same-generation case would flip to "marks nothing", and `lose` in
     `opening.rs` would need a count of answers taken since the ask in place of the generation
     comparison.

## Placement

The parts table (`docs/SDD.md` § 3) was read, and every piece of new logic is already in the part
that owns it. Nothing was moved, so there is no `… — placement` commit.

| Logic | File | Owning part | Result |
|---|---|---|---|
| `ReadingChanges::listing`: the listing in force read back | `project/reading_changes.rs` | `project-view` (validated readings, freshness) | already there |
| `OpenProject::listing`, and `walks_listed_at_loss` copied in `lose` | `project.rs` | `project-view` | already there |
| `header_walks`: the header's one walk-states listing | `project_screen.rs` | `project-view` (header priority, renderable view records) | already there |
| `offers_of`'s arm for a core marked unreachable while the project is not lost | `screen/project.rs` | `project-view` (renderable view records) | already there |
| `project_on`, moved with no change to how it works | `desk.rs` | `desk-dispatch` (handing each command and tick to the part whose rule it is) | already there |
| `Asked`, the late check, and the hand-off to `OpenProject::lose` | `desk/opening.rs` | `desk-dispatch` | already there, beside CP-78's generation check, which sits in the same file at the base. Whether to hand an answer's loss to the open project is dispatch. The open project's own `lose` applies the loss (design, Architect Review Notes (e)) |

## Split

**None.** No touched file ends over its budget. Production files, with a budget of 400: `project.rs`
300, `project/reading_changes.rs` 162, `project_screen.rs` 198, `screen/project.rs` 84, `desk.rs`
227, `desk/following.rs` 325, `desk/opening.rs` 295. Test files, with a budget of 800:
`desk/opening/tests/lost_opening.rs` 406 after this review, `desk/opening/tests.rs` 642,
`project/tests.rs` 545, `desk/following/tests/lost_and_withdrawn.rs` 389,
`project_screen/tests/header_at_a_loss.rs` 169. Both commit checks over the branch exited 0:
`check_size_guard.py --branch` and `check_moved_tests.py --branch`.

## The language resolution

- **Languages:** Rust, TypeScript, declared in `project.md` `Languages:` (chain step 1).
- **Rust:** the packet was opened at `languages/rust/README.md`, which routes seven concerns. Each
  file was read whole: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`,
  `errors_logging.md`, `testing.md` and `environment.md`. Beside them, `arch_defaults.md` and
  `testing_doctrine.md` were read whole. The lines that bore on this review:
  - `conventions.md` § *File and function budget*: "A production file is at most 400 counted lines,
    and a function is at most 50 lines". Held, as § Split shows.
  - `conventions.md`, "A unit is given its collaborators through a trait", with `arch_defaults.md`
    § *Dependency Graph Rules*. Held: the desk reaches the journey server, the clock and the log
    only through `DeskPorts`.
  - `testing.md`, "Layer 1 lives in a child file beside the module and may reach private items".
    Held: `lost_opening.rs` is a child of `desk/opening/tests.rs` and reaches the private `land`
    and `Asked`.
  - `testing.md`, the mock rule, "`mockall`'s checked mock", with `testing_doctrine.md`
    § *Below end-to-end, a test's double is the language's checked library mock*. Held: the desk
    cases use the crate's `Mocks`.
  - `testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing real*. Held: no
    test reads a file, the clock or a process.
  - `quality_gates.md`, `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
    Both were run after this review's edit, and both are clean.
  - `toolchain.md`, "CI builds and tests with `--locked`". Every cargo command this review ran
    carried `--locked`, and `Cargo.lock` is unchanged.
  - `errors_logging.md` bore on nothing this change wrote: no function gains a failure path, and
    the opening logs the one line `Connections::lose` returns, as at the base.
  - `layout.md`: the new test files are non-`mod.rs` children named for what they hold.
  - `environment.md` bore on nothing this review ran. The tests ran on the host, and the close runs
    the gate in the environment it names.
- **TypeScript:** the packet was opened at `languages/typescript/README.md`. It bore on nothing,
  because the change touches no TypeScript file.

## Tests run

Each command ran from `products/ka-desk` in the change's worktree, by module filter, as
§ *How the tests get run* asks. The card's whole `Test command:` was not run, because that run is
the close's.

- Before any edit: `cargo test --locked -p ka-desk-core --lib -- domain::project domain::screen domain::scene domain::desk`
  gave 370 passed and 0 failed. `cargo test --locked -p ka-desk-core --test architecture` gave 9
  passed.
- After the edit: `cargo test --locked -p ka-desk-core --lib -- domain::desk::opening::tests::lost_opening`
  gave 10 passed. `cargo test --locked -p ka-desk-core --lib -- domain::desk::opening domain::screen domain::project_screen`
  gave 170 passed and 0 failed.
- `cargo fmt --all --check` is clean, and so is
  `cargo clippy --workspace --all-targets --locked -- -D warnings`.
