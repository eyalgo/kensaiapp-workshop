# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `tracker18 · tobiishi · 2026-11-18_carry-tracker17-code`, tracker17's tracker carried into
tracker18 and run on 8018.
**Reviewed by:** the Senior Engineer, `development-code-integrity`, 2026-11-18.
**Commits:** `8f334a24f0a68c717419a8ee332f500d5e98fcb7` (red: the tests, failing as the run left them),
then the green commit that carries this report with the fixes.

## The verdict, in brief

The carried code does what the spec says. The comparison with tracker17's copy holds exactly. The
only changes to the product code are the port and the eleven name constants that CP-2 allows. The
suite passes, and so do the gates. Two checks the change added let something through that the spec
refuses, and nine docstrings and comments still pointed at tracker17's own records. All of these are
fixed on this branch, in test code and in docstrings and comments only. No product behaviour changed.

## Deferrals

None. The closing marker (`0ee36b02419599cb23752d5c00f3bb275f48cf46`, `developer:
2026-11-18_carry-tracker17-code — implementation complete`) carries no `Deferred:` line and no
`Failing:` line.

## What was reviewed

Everything the change put under `products/tracker18/`: the carried parts (`domain/`,
`application/`, `persistence/`, `web/`, `errors.py`, `main.py`, `web/style.css`), the manifest,
`uv.lock`, `.gitignore`, `README.md`, and the whole `tests/` tree. That tree holds the carried unit,
integration and architecture modules, `tests/conftest.py`, `tests/fakes.py`, `tests/timed_run.py`,
the rewired `tests/architecture/test_trace.py` and the new
`tests/architecture/test_copy_stands_alone.py`. The `.behave/` folder was read for CP-19 only.

## The intent it was checked against

- `tl_instruction.md`, tasks 1 to 16, with each task's behaviours to verify and its *Held by review*
  item.
- `change_spec.md`, CP-1 to CP-31 and its Examples table.
- `change_design.md` § 5, rows R-1, R-2 and R-3. These are the checks the suite cannot hold, and
  the design names code integrity to run them.
- `deferred_decisions.md`, for what the change hands on.
- No `docs/fdr.md` content was needed beyond what the spec cites.

## Language resolution

- **Python, JavaScript.** Declared on the project card's `Languages:` line, step 1 of the chain.
- **Python packet opened.** `<CORE>/doctrine/engineering/languages/python/README.md` routes seven
  concerns, and each was read: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`,
  `errors_logging.md`, `environment.md`, and `testing_python.md`, which sits outside the folder.
  `<CORE>/doctrine/engineering/arch_defaults.md` and
  `<CORE>/doctrine/engineering/testing_doctrine.md` were read beside them.
- **JavaScript packet opened.** `<CORE>/doctrine/engineering/languages/javascript/README.md` routes
  its seven concerns to its own folder. None of them bears on this change: it writes no `.js`,
  `.mjs` or `.cjs` file, and `web/surface/` is as at the base.
- **What the bar found.** The code this run wrote follows `conventions.md`. Its lines are within
  100 columns, it uses builtin generics, it opens with `from __future__ import annotations`, and its
  value class is a frozen dataclass. `testing_python.md` § *Enumerate from disk*: both walks read the
  tree with `os.walk` or `rglob`. No unit test touches a real resource, because the run added no
  layer-1 test. `arch_defaults.md` § *Dependency Graph Rules*: the product code is tracker17's by
  syntax tree, and its composition root is `main.py`, as SDD § 3 says. For the timed run's harness,
  see *Calls made*, item 6.
- **One divergence from the packet, taken from the run itself.** `environment.md` § *Default and CI
  alignment* puts Python's gates in a Linux container at CI's version. The product has no CI, so the
  gate tool chose the owner's Mac (`Environment: owners-mac — no CI`).

## Placement (Step 0)

The parts table, `docs/SDD.md` § 3, was read. **No new logic in any part.** The change's product
logic is tracker17's, at tracker17's paths. The identity comparison (below, R-1) prints `SAME` for
every carried `.py` file but `main.py` and `web/pages.py`. Those two differ only by CP-2's two
exceptions. Every piece of new logic is test code under `tests/`: the harness's clock and day
parameters, the re-run guard, the trace reader and sweep, and the walk. No part of the table owns
`tests/`, and design § 2 *Placement* says so. Nothing was moved, so there is no `— placement` commit.

## The tests added or fixed

All are in the red commit, written from the spec before any fix.

1. **`tests/architecture/test_copy_stands_alone.py::test_a_sys_path_edit_or_a_file_load_under_another_name_fails`**
   (new, layer 6, no fakes). CP-16: the walk fails on "any call of a `sys.path` method" and on "a
   module loaded from a file path through `importlib`". The test spells each of those under the
   names Python's imports give it: `import sys as system`, `from sys import path`, `from sys import
   path as search`, `from importlib.util import spec_from_file_location as locate`, and a loader
   reached through `from importlib import machinery as loaders`. **Red**: the walk found only the
   last one.
2. **`test_a_sys_path_insert_in_a_conftest_fails_naming_file_and_line`** (tightened). CP-16 names "any
   assignment to `sys.path`, or to a slice or item of it". The fixture now also holds a plain
   assignment and an item assignment. Green: the walk already caught both.
3. **`tests/architecture/test_trace.py::test_the_sweep_checks_identifiers_against_tracker18s_records`**
   (three assertions added). The spec's Examples row is: a docstring in `web/pages.py` that cites
   "design § 3 C, D-6" is not allowed. The sweep caught `D-6` and let `design § 3` through, and the
   same went for `Design § 4` and `design § 3 A.3`. One more assertion keeps `SDD § 3`, `SM-5` and
   `docs/DESIGN.md` passing. **Red.**
4. **`tests/integration/test_start.py::test_every_line_the_start_section_quotes_is_a_line_tracker18_prints`**
   (new, layer 2, no fakes, reads the README). CP-25: "every line it quotes as printed by the tracker
   is the line tracker18 prints." It checks the four quoted blocks of *Starting the tracker again*:
   the ready line, the unreadable-data line, the second-tracker refusal and the address refusal. Each
   is compared with the module's own expected lines, the ones its real-start tests assert, at the
   section's example location. The second-tracker line is spelled from `change_text.md` and also
   checked against `main.ANOTHER_TRACKER_LINE`. Green.
5. **`tests/integration/test_start.py::test_the_readme_says_nothing_of_drivers_end_to_end_tests_themes_or_the_pause`**
   (new, layer 2, no fakes). CP-27 says no sentence of the README is about "the browsers the tests
   drive, their drivers, the end-to-end tests, the themes or the pause". The developer's README test
   checks the browser and library names, but not these four subjects. The test also checks that
   "browser" stays, as CP-27 allows. Green.

## The finding

**Two defects in the change's own checks, each caught by a red test and then fixed:**

- **The walk missed renamed imports** (CP-16, CP-17). A `conftest.py` with `from sys import path`
  and then `path.insert(0, …)` would have passed. That is the very shim this change removed, so the
  walk would not have guarded the removal. Fix: `names_in` reads the module's imports, and the
  `sys.path` and loader checks use every name those imports give.
- **The sweep let a tracker17 change-design section through** (CP-10, the spec's "design § 3 C, D-6"
  example). Seven docstrings in the real tree held one. Fix: `CHANGE_DESIGN_SECTION` refuses a
  numbered `design §` or `Design §` pointer. tracker18's `docs/DESIGN.md` numbers no section, and
  its SDD is cited as `SDD § …`.

**Stale pointers fixed, in docstrings and comments only** (CP-8 to CP-10, the design's R-2):

| File | Was | Now |
|---|---|---|
| `web/pages.py` (five docstrings) | `(design § 3 C)` / `(design § 3 D)` | removed |
| `web/routes.py:501-502` | `(design § 3 A.3)`, `design § 3 C` | removed |
| `tests/integration/test_timed_run.py:2374` | `Design § 3, measurement contract point 5:` | removed |
| `tests/integration/test_routes.py:233` | `Design § 4 (form values, strict UTF-8) and QC-9:` | `QC-9:` |
| `tests/unit/test_projects.py:173` | `tracker16-X's project-name tests (SDD § 11 R-5)` | `The predecessor's project-name tests` |
| `tests/unit/test_sorting.py:584` | `the spec's Alpha/Beta fixture` | `the Alpha/Beta fixture` |
| `tests/unit/test_summary.py:99` | `The change spec's Example 9: five Alpha tasks` | `Five Alpha tasks` |
| `tests/integration/test_summary_routes.py:165` | `The spec's Fixture A` | `Fixture A` |
| `tests/integration/test_move_routes.py:268` | `The spec's own title` | `The first title` |

`SDD § 11 R-5` is the CP-10 case the spec warns of with `S-8`. In tracker17's SDD, R-5 is "A
carried-over rule drifts from tracker16-X". In tracker18's, it is "Safari's driver refuses or behaves
differently". "The spec" and "the change spec" are tracker17's change specs, which tracker18 does
not hold. After the fixes, the comparison with tracker17 still prints `SAME` for every file but
`main.py` and `web/pages.py`, and those two differ only by CP-2's exceptions. A docstring is not part
of the compared tree, and a comment is not part of any syntax tree.

**Held by review, and found to hold:**

- **R-1, the identity comparison** (CP-1 to CP-3). The design § 4 script was run from a scratch
  directory, before and after the fixes. It printed `SAME` for every carried `.py` file but
  `main.py` and `web/pages.py`, and no `ONLY-ONE-SIDE` line. A second comparison masked every
  constant and found both of those trees equal in structure. The only constants that differ are
  `8017 → 8018` in `main.py` and the eleven `tracker17 → tracker18` strings in `web/pages.py`.
  `cmp` of the two `web/style.css` files printed nothing. The diff of `web/surface/` from the base is
  empty.
- **The carried tests keep asserting what they asserted** (CP-7). Every carried test module was
  compared with tracker17's the same way, with its docstrings removed. Six modules differ in
  structure, and each is a module the plan names: `test_trace.py`, `test_timed_run.py`,
  `timed_run.py`, `conftest.py`, `test_pins.py` (the added dev-group test) and `test_start.py` (the
  added README tests). Every other module differs only in constants. A port standing for the
  tracker's own port moves `8017 → 8018`. A name moves `tracker17 → tracker18`. An example path
  `…/products/tracker17/data` moves to `…/tracker18/data`, which CP-16's walk requires. The
  wrong-host cases `localhost:8018` and `evil.example:8018` keep the host as the point. No `8017`
  is left under the product root, docs aside.
- **R-2, what the pointers mean** (CP-9 to CP-11). No tracker17 `CP-` number is left, and the sweep
  refuses every one. Every bare `ADR-<n>` names a tracker18 record, for the decision that record
  makes. The two in `web/routes.py` read `tracker17's ADR-0014` across a line break. Every
  identifier cited from tracker18's own entries, rather than its carried lists, was compared with
  tracker17's entry of the same number: `AC-5`, `AC-7`, `NFR-6`, `NFR-9`, `NFR-11`, `QC-1`, `QC-7`,
  `QC-11`, `QC-30` to `QC-32`, `QC-34` and `QC-39`. Each is tracker17's entry, carried or restated
  with the same subject. `FR-48` is tracker18's own: no pause control on the unreadable-data page.
  It is cited by `test_unreadable_pages.py`, whose
  `test_unreadable_page_offers_no_navigation_or_data_control` refuses every control on that page.
  The one pointer that failed the meaning test is `SDD § 11 R-5`, above.
- **R-3, the Behave folder** (CP-19). `git diff --name-status` of `products/tracker18/.behave` from
  the merge base lists seven added files and nothing else. All seven come from QA's commit
  `a230509f9cdcdc8199babb2a84bb903d1eab2659`, and none is tracker17's
  `summary_due_on_date.feature`, `steps/summary_steps.py` or `tracker_program.py`.

## Calls made

1. **The two timing failures in the red run are the machine, not the code.** The question was
   whether `test_timed_run_exercises_and_reports_task_volume` and
   `test_timed_run_reports_name_save_and_landing_at_exact_volume`, which failed in the red run,
   are today's red. One reading is a defect. The other is the real one-second bar (QC-48) measured
   on a loaded machine. I took the second. `uptime` read a load average of 23.72 at the end of that
   run, which took 876 s. At a load of about 14, the green run passed both, in 430 s. The
   developer's closing run saw the same with another pair. tracker17's copy carries these tests and
   timing unchanged, and this review touched neither. **Whose:** the Tech Lead, for how the suite
   holds QC-48. If they rule the other way, the timing tests would move out of the layers-1-to-4
   run or get their own gate. That belongs to a seed of its own, not this change.
2. **"Any call of a `sys.path` method" includes one under an import's other name.** The question
   was how far CP-16's "any" reaches. The readings: only the dotted spelling `sys.path.<m>`, which
   is the design hint's wording; or every name Python's two import forms bind. I took the second.
   It is the reading the rule's purpose supports, because the shim this change removed can come
   back under another name. It changes nothing on the real tree, and it is easy to reverse. **Whose:**
   the Product Owner (CP-16). If reversed, `names_in` and test 1 above are removed.
3. **A numbered "design §" pointer is a change-unit form.** The spec's example refuses "design § 3
   C, D-6", and its reason names `D-6`. I read the example as refusing the whole pointer, because
   "design § 3 C" leads to tracker17's change design as surely as `D-6` does. The fix keeps
   `docs/DESIGN.md` and every `SDD §` pointer passing. **Whose:** the Product Owner (CP-10). If
   reversed, `CHANGE_DESIGN_SECTION` is removed, and the seven docstrings stay fixed by review.
   If a later `DESIGN.md` numbers its sections, the pattern needs narrowing.
4. **Pointers to "the spec" are fixed by review, not added to the sweep.** "The spec's Fixture A"
   and "the change spec's Example 9" lead to tracker17's change specs. A word-level rule on "spec"
   would refuse ordinary prose, so these stay under R-2, review at code integrity, as the design
   places them. **Whose:** the Architect (design § 5, R-2).
5. **The sweep checks fewer forms than CP-8 to CP-10 state, and is kept as written.** It refuses
   every `CP-<n>`, which is stricter than CP-9: CP-9 lets this spec's own rule be cited where it is
   realized. It checks only files ending `.py`, `.css`, `.md`, `.toml` or `.txt`, and no folders. It
   looks up no `S-<n>` slice. I ran a probe, not committed, over every docstring and comment the
   sweep reads. It found no `CP-`, no `S-<n>`, no missing folder and no missing file of another kind.
   The only missing path-like strings were `.behave/.venv/`, which the virtual environment creates,
   and prose such as `done/cancelled`. Nothing on the tree depends on these gaps, so the sweep is
   left as written. **Whose:** the Tech Lead. If they want any of them held by a test, it is a
   later change's to add.
6. **The timed run's harness builds its own `SavedData` in each run block.** That is its wiring,
   not a unit reaching a collaborator. The design gave the harness two seams, the clock and the
   day, both landed with no default. `main` builds `SystemClock()` once. Each `_run_*` block makes
   the `SavedData` for its own fixture folder and is called only from `main`. I read the blocks as
   part of the script's entry, the one place it starts anything, which is how the design reads the
   re-run guard. `main(directory=None, timer=time.perf_counter)` keeps a default on its timer,
   because task 13 keeps that signature. The measurements' `monkeypatch.setattr` sites are already
   handed on in `deferred_decisions.md`, as a packet departure from `development-design`. **Whose:**
   the Architect. If ruled a unit, the blocks would take their saved data from `main`, which
   reshapes the harness's entry. That is the same reshaping the deferred entry describes.
7. **The midnight test's bracket days are two fixed due dates, not the days either side of the
   fixed day.** The developer recorded this departure from the plan's hint. I accept it. The
   departure keeps CP-29's three outcomes: either bracketing day passes, and a row fitting neither
   fails. `test_the_fixed_day_and_either_side_each_change_the_page` holds the precondition for the
   fixed day and each day beside it, whatever the machine's zone. **Whose:** the Tech Lead (task
   13). If reversed, the bracket constants change and the precondition test keeps its shape.
8. **The README's quoted lines are checked against the start test's own expected lines.** They are
   not checked against `main.py`'s builders. Those lines are written out in `test_start.py`
   independently of the code, and the real-start tests in the same module assert them against the
   running tracker. **Whose:** the Content Editor, for the words, and the Tech Lead, for the test.

## Test evidence

- An earlier run of the test command exited 1 and printed `Environment: owners-mac — no CI`.
- That earlier run is the red run, made before any fix: 3431 passed, 2 skipped, 4 failed. The
  failures were tests 1 and 3 above, and the two timing cases of *Calls made*, item 1.
- The run this verdict rests on is the green run, issued through the gate tool on the owner's Mac.
  It exited 0, with 3435 passed and 2 skipped.
- These were run from the product root after the fixes, and each exited 0:
  - `uv run --locked ruff format --check .`: "173 files already formatted".
  - `uv run --locked ruff check .`: "All checks passed!".
  - `uv run --locked mypy main.py errors.py domain application persistence web`: "Success: no
    issues found in 28 source files".
  - `python3 -m compileall -q .`.
  - `uv lock --check`: "Resolved 14 packages".
  - `python3 tests/timed_run.py`, run once from the product root and once from another directory.
- Nothing listened on `127.0.0.1:8018` during either suite run. The real-address test passed in
  both.

## What the PM may want from this report at `shukuba-refine`

- *Calls made*, item 1: two tests in the suite measure a real one-second bar, and they fail when the
  machine is heavily loaded. Both of the change's closing runs show it, the developer's and this
  one. It is not this change's defect, and it will recur on any suite run on a busy machine.
