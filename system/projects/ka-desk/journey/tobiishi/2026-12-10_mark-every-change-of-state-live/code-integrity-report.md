# Code integrity report — 2026-12-10_mark-every-change-of-state-live

Integrity: pass

**Mode:** workflow (the change pipeline's code-integrity step), project ka-desk.
**Reviewed at:** the change branch after the developer's closing marker (`46adc42f`) and the
changelog report (`f53049fd`).

---

## The deferrals

None. The newest `developer: 2026-12-10_mark-every-change-of-state-live — implementation complete`
marker (`46adc42f`) carries no `Deferred:` line, and the review notes record "Instruction cases not
delivered: 0". So every case of every task is in scope for this review.

## What was reviewed

Every production file the change added or altered under `products/ka-desk/`:

- `crates/ka-desk-core/src/domain/`: the new `age.rs`, `change_marks.rs` and
  `change_marks/{snapshot,compare,place}.rs`; the altered `project_screen.rs`,
  `project_screen/{running,stands,changed}.rs`, `view.rs`, `view/project.rs`, `screen.rs`,
  `screen/project.rs`, `session.rs`, `desk.rs`, `words.rs` and `domain.rs`.
- `web/src/`: the new `view/change-mark.ts`; the altered `view/project-view.ts`, `view/header.ts`,
  `bridge/port.ts`, `bridge/index.ts` and `style.css`.

And their tests: `change_marks/tests.rs` with its three children, `age/tests.rs`,
`desk/tests/change_marks.rs`, the added cases in `project_screen/tests/state_and_parts.rs`,
`project_screen/tests/change_lines.rs` and `view/tests.rs`; `web/tests/ui/change-marks.test.ts`, the
added case in `web/tests/ui/project-view.test.ts`, the fixture in `web/tests/ui/support/screens.ts`,
and the timing tests in `web/tests/e2e/project.spec.ts`.

## The intent it was checked against

- `tl_instruction.md` — Tasks 1 to 9 and their listed behaviours, with its TL Review Notes (the
  "standing mark rises once" contract, the switch-while-lost lock, the focus rule).
- `change_spec.md` — CP-502 to CP-525 and the Examples table.
- `change_design.md` — the contract `mark` keeps (§ 3, A2 points 1 to 5), the matching rule (§ 4),
  the file table (§ 2) and the Architect Review Notes.
- `change_text.md` — the five strings, checked verbatim against `words.rs`: "New · {age}",
  "Updated · {age}" (twice), "Something shown here before is no longer given · {age}" and
  "Station and seed details shown again · {age}".
- `products/ka-desk/docs/fdr.md` exists and was not needed beyond what the spec quotes.

## The tests added or fixed

No existing test was wrong: each one reads the intent, not the code. Three tests were added, for
behaviour the intent states and no test asserted:

1. `back_from_lost_with_the_same_answers_each_standing_mark_is_drawn_again_with_its_age`, in
   `crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs` (layer 1, no fakes). From
   CP-509 ("When the server answers again, each mark still standing under CP-508 is drawn again with
   its age"), CP-518's last clause ("marks still standing come back after recovery") and Example 18
   ("once back, the mark is drawn again with its age; no new mark appears"). The existing lost tests
   proved only that nothing is drawn while lost and that a *changed* answer is marked after it. This
   one proves that a line mark and the header's mark both come back with their first key and an age
   counted from when they were first shown, with no new mark and no "no longer given" line.
2. `a_mark_given_while_its_panel_is_still_entering_arrives_with_the_panel`, in
   `web/tests/ui/change-marks.test.ts` (layer 4, the renderer handed fixture views). From CP-512 ("A
   mark inside a panel still entering arrives with the panel") and the plan's Task 7 rule that a mark
   is handed to motion "after the item is in the page". The existing first-draw test covered a part's
   first draw, not a newer view that lands while the entrance is still running. The test also shows
   that the next replaced mark rises once the entrance has ended, so it would fail if the page never
   raised marks at all.
3. `a_no_longer_given_line_that_appears_or_is_replaced_rises_once`, in the same file. From CP-512
   ("each line of CP-504 that appears or is replaced, rises once") and CP-507 (an age change moves
   nothing). The existing motion test covered a CP-439 change line, not the CP-504 line this change
   adds, and not its replacement.

## The finding

**No bug.** Every added test passed against the code as the developer left it, so there was no red
state to commit.

One departure from the language packet was fixed. TypeScript `conventions.md` asks for "`readonly` on
every property and array a caller is not meant to change". The two view fields this change added to the
bridge's types, `Line.mark` and the project view body's `state_mark`, were declared without it, while
the `Mark` type itself was already `readonly`. Nothing in `web/src/` or `web/tests/` writes either field
(searched for assignments to `.mark` and `.state_mark`; none found). Both are now `readonly` in
`web/src/bridge/port.ts`. This departs from the older fields beside them in the same two types, which
predate the change and are not this change's to touch. The packet wins over the surrounding file
(`languages/README.md` § *Precedence*). `tsc --noEmit`, `oxlint` and `oxfmt --check` are clean after it.

Also checked, and holding:

- **CP-516 and the `view-renderer` row's "must not own Guessing state":** the page compares no line's
  words. It compares only a mark's key with the key its own element last showed, and with the keys the
  project view showed in the draw just before.
- **CP-520, QC-48:** `web/src/logger.ts` still holds no import statement (searched; no line).
- **CP-521, no new import cycle in `ka-desk-core`:** the new modules import only `view`, `words`,
  `age`, `ports` and `change_marks::snapshot`. None imports `project_screen`, `screen`, `session` or
  `desk`, and no child of `change_marks` imports `change_marks.rs`. `screen_and_marks` is not reachable
  from the crate root (`mod screen` is private), so it owes no `///` example. Every new public item
  that is reachable (`Mark`, `ChangeMarks`, `Drawing`, `Marked`, `Answered`, `Source`, `mark`) carries
  one.
- **The desk's one publish path:** `publish_if_changed` publishes only through `update`, which stores
  the ledger in the same hold of the lock as the view. So no published view leaves its ledger unstored.
- **Code that builds its own collaborators, and unit tests that touch a real resource:** none. The ledger
  is a pure value. The desk tests reach the clock and the journey server through the mocked ports
  `desk/tests.rs` hands in.

## Calls made

1. **Whether the two new optional view fields take `readonly`.**
   - The readings weighed: (a) leave them as the design's § 3 Sub-job B writes them (`mark?: Mark`,
     `state_mark?: Mark`), matching the older fields in the same types; (b) mark them `readonly`, as
     the TypeScript packet asks of every property a caller is not meant to change.
   - Taken: (b). The packet binds over the surrounding file. The plan had already set the precedent of
     strengthening this change's types to the packet (its TL Review Notes, "Type upgraded" for `Mark`),
     and no code writes either field, so nothing changes at runtime.
   - Whose call it is: the Tech Lead's, as the plan's owner. The Architect owns the design's type
     sketch.
   - If reversed: drop the two `readonly` words in `web/src/bridge/port.ts`. Nothing else depends on
     them.

## Placement

Walked against the parts table, `products/ka-desk/docs/SDD.md` § 3:

| Logic the change added | Owning part | Where it is | Result |
|---|---|---|---|
| Comparing a view's drawn-from-answer lines with the last drawn, keeping marks, placing their words and the CP-504 line (`change_marks` and children) | `project-view` ("renderable view records", "freshness") | `crates/ka-desk-core` | already there |
| The age words (`age.rs`, moved out of `project_screen::changed`) | `project-view` | `crates/ka-desk-core` | already there |
| Naming the groups each reading's answer drew (`project_screen` and its children) | `project-view` | `crates/ka-desk-core` | already there |
| Holding the ledger in the session (`session.rs`) | `instance-session` (transient session state) | `crates/ka-desk-core` | already there |
| Drawing the view with marks and advancing the ledger (`screen.rs`, `screen/project.rs`, `desk.rs`) | `project-view`; the desk is the core's session service, which SDD § 3 names no part for | `crates/ka-desk-core` | already there |
| The view's new fields on the bridge (`port.ts`, `index.ts`), types only | `surface-bridge` | `web/src/bridge/` | already there |
| Drawing a mark, choosing which to hand to motion (`change-mark.ts`, `project-view.ts`, `header.ts`) | `view-renderer` ("keyed DOM updates") | `web/src/view/` | already there |
| The rise itself | `motion-controller` (existing `rise`, unchanged) | `web/src/motion/` | already there |

Nothing misplaced, so no `— placement` commit was made.

## Split

None. Every production file the change touched is within its language's 400-line budget, at the base
and now. The largest are `crates/ka-desk-core/src/domain/session.rs` (336, base 332),
`crates/ka-desk-core/src/domain/words.rs` (295, base 289), `change_marks.rs` (269, new),
`project_screen.rs` (265, base 241) and `web/src/view/project-view.ts` (211, base 171). Every test file
is within its 800-line budget. The largest is `crates/ka-desk-core/src/domain/view/tests.rs` (509). The
two this review grew are `change_marks/tests/header_and_ends.rs` (239) and
`web/tests/ui/change-marks.test.ts` (426).

## The language resolution

- **Languages:** Rust and TypeScript, step 1 of the chain, the card's `Languages:` line.
- **Rust packet read** (`languages/rust/README.md`): `conventions.md`, `layout.md` and `testing.md` in
  full; `toolchain.md`, `quality_gates.md`, `errors_logging.md` and `environment.md` by their rules.
- **TypeScript packet read** (`languages/typescript/README.md`): `conventions.md`, `layout.md` and
  `testing.md` in full; `toolchain.md`, `quality_gates.md`, `errors_logging.md` and `environment.md` by
  their rules.
- **Read beside them:** `arch_defaults.md` (§ *Dependency Graph Rules*, § *The modules inside one unit
  form no import cycle*, § *The four layers*), `testing_doctrine.md` (§ *Layers 1–5*, § *A unit test
  hands its unit fakes and touches nothing real*, § *Below end-to-end, a test's double is the language's
  checked library mock*) and `languages/developer_standards.md`.
- **What bore on this change:** the TypeScript `readonly` rule (fixed, above); the Rust rule that a
  `///` on a public item carries a worked example (holds); the file and test-file budgets of both
  (hold); the layer-1 child-file layout in Rust and the layer-4 browser tests in TypeScript (hold).

## How the tests were run

Run from the change worktree's root, by name, with the runners the card's `Test command:` names. The
whole suite runs once at the close, so it was not run here.

- `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib --
  domain::change_marks domain::age domain::view domain::project_screen domain::desk domain::screen
  domain::session`: 271 passed, 0 failed. The added core test is among them, and was confirmed by name
  (`-- back_from_lost`: 2 passed).
- `pnpm --dir products/ka-desk/web exec vitest run tests/ui/change-marks.test.ts
  tests/ui/project-view.test.ts tests/ui/motion.test.ts tests/ui/reflow-and-contrast.test.ts
  tests/ui/text-only.test.ts tests/architecture`: 8 files, 94 tests passed, before and after the
  `readonly` fix. `tests/ui/change-marks.test.ts` alone gives 23 passed, the two added ones included.
- Gates over the touched code: `cargo fmt --all --check` clean; `cargo clippy --locked -p ka-desk-core
  --all-targets -- -D warnings` clean; `tsc --noEmit` clean; `oxlint --type-aware --deny-warnings` exit
  0; `oxfmt --check` clean. The added web test was formatted with `oxfmt` before the check.
- Not run by this step: the Playwright timing tests (layer 5), the Behave scenarios (CP-524) and the
  code-quality measurement (CP-525). Each belongs to the close's whole-suite run.
