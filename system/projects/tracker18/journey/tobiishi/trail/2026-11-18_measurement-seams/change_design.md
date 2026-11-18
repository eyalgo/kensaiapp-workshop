# Change Design — the timed-run harness takes its measurements handed in

**Date:** 2026-11-18
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** no
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, with every concern file it routes and `testing_python.md`; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, with its concern files; no JavaScript file is in this change

---

## 1. Change Summary

`main` in `tests/timed_run.py` gains one keyword-only input for each of the 16 timed actions
CP-439 lists. Each input defaults to the harness's real measurement for that action, bound in the
signature. `main` hands each one, by keyword, exactly what the real measurement receives today, at
the same point in the run, and passes its results to the same `verdict`. The four tests in
`tests/integration/test_timed_run.py` that swap a measurement with `monkeypatch.setattr(harness, …)`
hand their stand-in to `main` through that input instead, with the same cases, ids and assertions.
Two new tests prove the input contract: what each input receives, and when, and that a stand-in's
own results reach the verdict. Only those two files change. The limit, the fixtures, the volume, the
actions timed and the 106 lines the run prints stay as they are.

Every path below is relative to the product root, `products/tracker18/`.

---

## 2. Blast Radius

`docs/SDD.md` § 3's parts table places nothing here. Its six parts are `domain`, `application`,
`persistence`, `web`, `surface` and `main`. `tests/` belongs to none of them: it sits in the product
root unit's frame. The new logic is harness logic and stays in the harness (Architect Review Notes,
kind e).

| Module | Status | What changes |
|---|---|---|
| `tests/` — `tests/timed_run.py` | Modified | `main` gains 16 keyword-only measurement inputs, each defaulting to the real measurement. The block runners `_run_new_actions`, `_run_move`, `_run_filter`, `_run_sort`, `_run_summary`, `_run_delete`, `_run_rename` and `_run_project_delete` are handed the measurement they run, keyword-only and with no default. Modified signatures: `main` and those eight runners. `main`'s no-directory branch stops calling `main` again. |
| `tests/` — `tests/integration/test_timed_run.py` | Modified | The four rejecting tests hand their stand-in through `main`'s input and drop the `monkeypatch` fixture. The rename test's docstring loses its "no seam" sentence (CP-446). Two new tests (§ 5). |
| `domain/`, `application/`, `persistence/`, `web/`, `web/surface/`, `main.py`, `errors.py` | Unchanged | — |
| `tests/fakes.py`, `tests/architecture/` and every other test module | Unchanged | — |
| `products/tracker17/` | Unchanged | — (CP-451) |

**No transitive blast radius.** `docs/nfdr.md` § 1.2's import walks cover the product's parts, and
no part imports `tests/`. Only `tests/integration/test_timed_run.py` imports the harness: it loads
`tests.timed_run` by name and reaches nothing else of it through another module. Of `main`'s
callers, the operator's `python3 tests/timed_run.py` and the 22 existing `harness.main(…)` calls use
the two positional inputs only, and those keep their position and their defaults (CP-440). No test
calls a block runner (`grep -n "harness\._run_"` finds none), so the runners' new signatures reach
no caller outside `main`.

---

## 3. Sub-jobs

The change sits in one module, `tests/`. It has two seams in two files, changed for different
reasons, with ordering edges between them, so the design cuts below module granularity (Step 3,
single-module case).

### Sub-job A — `tests/timed_run.py`, the harness's entry
**Scope:** `main`'s signature and body, the eight block runners' signatures, and one type alias for
a measurement. No measurement function, fixture, constant, label, report line or `verdict` changes.

**Exposes:**

```
main(
    directory: Path | None = None,
    timer: Callable[[], float] = time.perf_counter,
    *,
    project_creates: Measurement = timed_creates,
    task_add: Measurement = measure_task_volume,
    task_edit: Measurement = measure_task_edit,
    label_add: Measurement = measure_label_add,
    label_remove: Measurement = measure_label_remove,
    name_save: Measurement = measure_operator_name,
    comment_add: Measurement = measure_comment_add,
    assignee_add: Measurement = measure_assignee_add,
    assignee_remove: Measurement = measure_assignee_remove,
    status_move: Measurement = measure_task_move,
    status_filter: Measurement = measure_task_filter,
    priority_sort: Measurement = measure_task_sort,
    project_summary: Measurement = measure_project_summary,
    task_delete: Measurement = measure_task_delete,
    project_rename: Measurement = measure_project_rename,
    project_delete: Measurement = measure_project_delete,
) -> int
```

`Measurement` is a harness-level alias for a callable that returns `list[Timed]`, called by keyword
only. The inputs are listed in the order the run times them, which is CP-439's order. The call
contract a stand-in can rely on:

| Input | Called with, by keyword only | Called when |
|---|---|---|
| `project_creates` | `site` (the project site on `directory / "data"`), `to_time` (`specs()`), `timer` (the run's timer) | first, before any line is printed |
| `project_summary` | `site`, `saved_data` (the Summary fixture's own, on `directory / "summary-volume"`), `timer`, `today` (the harness's own date source, `_local_today`) | right after the Summary fixture line |
| each of the other 14 | `site`, `saved_data` (that action's own fixture, on the location it uses today: `task-volume`, `edit-volume`, `label-add-volume`, `label-remove-volume`, `name-volume`, `comment-volume`, `assignee-add-volume`, `assignee-remove-volume`, `move-volume`, `filter-volume`, `sort-volume`, `delete-volume`, `rename-volume`, `project-delete-volume`), `timer` | right after that action's fixture line |

- Each input is called exactly once per run. Its return value goes straight to
  `verdict(results, LIMIT_SECONDS)`, whose rows and status go into `main`'s result as today. A row
  with `created` false prints ` — refused or failed` and makes `main` return 1 (CP-441).
- An input left out is the real measurement, bound in the signature. Swapping a name on the
  harness module no longer changes what `main` runs. After this change the input is the only way
  a stand-in reaches the run (Architect Review Notes).
- `main(None, …)`, `main()` included, runs the same body as `main(directory, …)`, with every
  input it was handed. There is no second call to `main` that could drop one.

**Depends on:** none.

### Sub-job B — `tests/integration/test_timed_run.py`
**Scope:** the four rejecting tests, the one docstring sentence, and the two new tests of § 5.
Nothing else in the file changes. That includes `test_timed_run_exercises_and_reports_task_volume`
and `test_timed_run_reports_name_save_and_landing_at_exact_volume`, which the next station owns.

**Exposes:** nothing to another sub-job.

**Depends on:** Sub-job A. Its stand-ins are handed through A's input names, and they rely on A's
call contract (the keywords each stand-in receives).

**Build sequence:**
```
Sub-job A, then Sub-job B
Atomic-landing edge: A + B — no green point between them. With A alone, the four tests'
  `monkeypatch.setattr(harness, …)` swaps no longer reach `main` (each default is bound in the
  signature), so the real measurement runs and each case's `status == 1` fails. With B alone,
  `main` refuses the new keywords. Both states are red.
```

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `main`'s inputs and their defaults | Each default is the real module-level function, named in the signature. It is not `None` looked up in the body, because a lookup at call time would keep the module-name swap alive. The real functions are all defined above `main`. Pick local names in `main`'s body that differ from the input names. `creates`, the local holding the creates' rows today, is the case to check. |
| A — calling each measurement | Call every measurement by keyword: `site=`, `saved_data=`, `timer=`, plus `to_time=` for the creates and `today=` for the Summary. Then a stand-in can be written keyword-only, as the four tests' stand-ins already are. The four real measurements that take positional arguments today (`measure_task_volume`, `measure_task_edit`, `measure_label_add`, `measure_label_remove`) accept the same names as keywords, so they need no edit. The label loop pairs `LABEL_ADD` with the `label_add` input and `LABEL_REMOVE` with `label_remove`, in place of the module names. |
| A — the eight block runners | Each runner takes its collaborators keyword-only (the directory, the timer, the clock, and the measurement or measurements it runs, plus `today` for the Summary), and none has a default. `_run_new_actions` takes its three measurements and pairs each with its fixture opener and report as it does today. |
| A — the no-directory branch | Do not call `main` again inside the temporary directory. Open the temporary directory and run the one body that the directory branch runs, so every input reaches it with no forwarding list to keep in step. |
| B — the four rejecting tests | None |
| B — the two new tests | A recording stand-in delegates to the real measurement, read off the harness module, with the keywords it received. It then consumes the timer's readings exactly as the real one does, and `_run_readings()` stays aligned. A stand-in that reads no timer (the scripted creates of § 5) needs `_run_readings(creates=())`, which drops the creates' share of the readings. A stand-in can learn which lines were printed before it was called from `capsys.readouterr()`, as long as the test keeps every chunk it reads, so the whole output can still be compared at the end. |

---

## 5. Test Additions

Layers are `testing_doctrine.md`'s, as `docs/nfdr.md` § 9 realizes them. The test file calls itself
layer 3 in its opening docstring: one process, a real `SavedData` in the test's own temporary
folder, `Site` with no socket. Every new or changed test below stays at that layer.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `tests/integration/test_timed_run.py` | 3 — Application | a timer (`_run_readings()`, a `Ticks`), as the `timer` input; a hand-written stand-in for `status_filter`, a function that drives the real `measure_task_filter` through the case's `Intercept` site | **Modify** `test_timed_filter_failures_reach_main_verdict` (3 cases: `refused apply`, `inexact landing`, `changed bytes`). Hand the stand-in as `status_filter=`. Drop the `monkeypatch` parameter and the `setattr`. The ids and all four assertions stay as they are (CP-445). |
| B | same | 3 — Application | the same timer; a stand-in for `priority_sort` driving the real `measure_task_sort` | **Modify** `test_timed_sort_failures_reach_main_verdict` (the same 3 ids) the same way, through `priority_sort=`. |
| B | same | 3 — Application | the same timer; a stand-in for `project_summary` driving the real `measure_project_summary`, passing `today` through | **Modify** `test_timed_run_includes_summary_failure_in_exit_status` (4 ids: `refused`, `failed`, `corrupt`, `mutating`) the same way, through `project_summary=`. |
| B | same | 3 — Application | the same timer; a stand-in for `project_rename`, `task_delete` or `project_delete`, driving that real measurement through an `Intercept` site that refuses | **Modify** `test_a_failed_rename_or_other_action_makes_the_run_exit_nonzero` (3 ids: `rename`, `delete`, `project delete`). Its table maps each case to the input name (`project_rename`, `task_delete`, `project_delete`), the real measurement and the refusal, and the stand-in goes in under that name. Remove the docstring sentence that `main` offers no seam, and the reason built on it (CP-446). Both assertions stay. |
| B | same | 3 — Application | the same timer; 16 recording stand-ins, one per input, each delegating to the real measurement and recording the keywords it received and the lines printed before it was called | **New** `test_main_hands_each_measurement_what_the_real_one_receives`, one whole run with all 16 stand-ins handed in. Asserts: each is called once, in CP-439's order. The creates receive exactly `site`, `to_time` and `timer`, with `to_time == harness.specs()`. The Summary receives exactly `site`, `saved_data`, `timer` and `today`, with `today is harness._local_today`. Every other action receives exactly `site`, `saved_data` and `timer`. Each `saved_data` is on that action's own location under the run's directory (the table in § 3). Each `timer` is the very timer handed to `main`. Each call except the creates comes right after that action's fixture line is printed. The creates are called before any line. `main` returns 0, and the run prints the same labels, in the same order, as the `whole_run` fixture's run. |
| B | same | 3 — Application | the timer `_run_readings(creates=())`; a scripted stand-in for `project_creates` that reads no timer and returns its own `Timed` rows, one of them with `created` false | **New** `test_main_prints_a_handed_in_creates_measurements_rows`. The run's first lines are exactly the stand-in's rows, each printed by `verdict` (the refused one ending ` — refused or failed`). `main` returns 1. Every later line has the label it has in the `whole_run` fixture's run, and none of them reads `refused` or `over`. |

**Covered by existing tests.** These Examples and rule edges are covered by tests that do not
change:

- CP-440: `harness.main(tmp_path)` and `harness.main(tmp_path, _run_readings())` give the same
  output and status as at the base. The `whole_run` fixture and the tests built on it check this,
  for example the exact-line test at line 86, the edit test at line 217 and the block-order tests.
  All of them call `main` with those two positional inputs only.
- CP-439, the filter Example ("the 15 other actions run their real measurements and pass"): the
  filter row above. Its slices assert no `refused` or `over` line outside the filter block.
- CP-441, the Summary Example (refused result → the Summary row reads `refused or failed`, and
  `main` returns 1): the Summary row's `refused` case. That the fixture line comes before the
  stand-in's call is the new receives-test's fixture-line assertion.
- CP-441, the sort Example (results under 1 second print as passing; the stand-in received the sort
  fixture's site and saved data and the run's timer): the new receives-test.
- CP-441's rule edge, a failed rather than refused result: the Summary row's `failed` case.
- CP-448 and CP-449: `test_no_test_patches_a_product_module` in `tests/architecture/test_reach.py`
  and the walk in `tests/architecture/test_contract_fakes.py` run unchanged inside `pytest tests/`.
  Every stand-in in this change is a function or an existing `Intercept`. None defines `save` or
  `now`, and none subclasses a class in `tests/fakes.py`.

**Checks outside the suite.** These Examples are checked by a command or a read, not by a test:

| Spec rule | Check | Passes when |
|---|---|---|
| CP-442 | `python3 tests/timed_run.py`, from the product root | 106 lines, the same labels in the same order as at the base; exit 0 on an unloaded machine |
| CP-443 | Read `tests/timed_run.py`, and `git diff` its constant block against the base | `LIMIT_SECONDS = 1.0`, `TASK_VOLUME = 1000`, `COMMENTS_PER_TASK = 20`, unchanged |
| CP-444 | `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py`, from the product root | no output; exit 1 |
| CP-445 | `uv run --locked pytest --collect-only -q` on the four test functions, before and after | the same 13 ids |
| CP-446 | `grep -n "no seam" tests/integration/test_timed_run.py` | no output |
| CP-447 | `uv run --locked pytest tests/`, from the product root | exit 0. A failure of only the two named timing tests, with `os.getloadavg()[0]` above 12, is decided by a repeat at lower load. Any other failure is this change's. |
| CP-450 | `uv run --locked ruff format --check .` and `uv run --locked ruff check .` | both exit 0 |
| CP-451 | `git diff --stat <base>..HEAD -- products/` | lists only `tests/timed_run.py` and `tests/integration/test_timed_run.py` under `products/tracker18/` |

**What the change stops proving.** No assertion is retired: the four tests keep every assertion
(CP-445). One property goes, on purpose: that a name swapped on the harness module reaches the run.
No test asserted it. The four tests only relied on it, and the CP-444 grep checks that none still
does. The `monkeypatch` fixture parameter leaves the four tests with the `setattr` it served.

The two new tests are whole runs at full volume. Each adds about one run's time to the suite (the
spec measured 13 runs at 415 s, about 32 s each).

---

## Testing the change from outside the code

- The handed-in measurements, and the four tests that hand them in — reached through `browser`, the
  way in `docs/nfdr.md` § 9 records: no scenario can see them. Everything this change adds or
  changes lives in the timed-run harness and its test file, and no page of the tracker runs or shows
  either one. QA's record for this change reaches the same answer ("No reach"). The one behaviour
  an operator sees is the 106 lines and the exit status of `python3 tests/timed_run.py`, and it is
  kept, not changed. It stays held by that command (CP-442).

---

## Records this change makes false

None — read `docs/adr/` (0001 to 0007 and the index), `docs/nfdr.md` (§§ 1.1 to 1.4, § 2's QC-39
and QC-40, § 4's QC-46, § 5, § 9, § 10), `docs/fdr.md` (no sentence on the harness), `docs/SDD.md`
§ 3 and § 4 TS-1, TS-3, TS-4 and TS-7, and the carried tracker17 entries QC-12, QC-28, QC-40, QC-41,
QC-48, QC-60, QC-62 and QC-64. None of them says how `main` is reached, or that a measurement is
swapped by name. Each names `python3 tests/timed_run.py` and its exit status, which stay true.

---

## Architect Review Notes

- **(b) The inputs' names and shape.** CP-439 left both to this design. Each input is named after
  the action, as CP-439 names it, not after the function. `task_add`, not `measure_task_volume`,
  and `name_save`, not `measure_operator_name`, because three of the function names do not say
  which action they time. The names also shadow no module-level function inside `main`. The
  inputs are keyword-only, after `directory` and `timer`, so the 22 existing positional calls keep
  their meaning (CP-440). Rejected: one value object holding all 16 measurements. The request asks
  for "a parameter for each measurement", and a test would have to build that object to replace
  one.
- **(b) Every measurement is called by keyword.** The spec says a stand-in receives what the real
  one receives (CP-441). This design fixes the form: by name. The four existing stand-ins are
  already keyword-only, and the four real measurements that take positional arguments accept the
  same names.
- **(b) Defaults bound in the signature, not looked up at call time.** The spec says an input left
  out runs the real measurement (CP-440), and leaves open how. Binding the real function as the
  default makes the input the only way a stand-in reaches the run. A `None` resolved from the
  module in `main`'s body would leave the `setattr` route working, and the CP-444 grep would then
  guard only a habit. This is also what gives Sub-job A and Sub-job B their atomic-landing edge.
- **(b) The no-directory branch no longer calls `main` again.** Realized by construction (cold-read
  check 5). The base's `return main(Path(temporary), timer)` would have to forward 16 more inputs,
  and one left out would quietly run the real measurement. With one body there is nothing to
  forward. So no test runs `main()` with a stand-in: that test would write into the machine's
  temporary folder rather than its own, and the structure already settles the question.
- **(b) What the Summary's stand-in receives as `today`.** CP-441 says "the run's source of today's
  date". That is the harness's `_local_today`, which `main` passes today. It is not made an
  input: CP-439's domain is the 16 measurements, and the midnight test already hands its own
  `today` to `measure_project_summary` directly.
- **(d) The sub-job cut sits below one module.** See § 3's preamble: two files, with an ordering
  edge and an atomic-landing edge between them.
- **(e) No part owns the new logic.** SDD § 3's `Owns` column covers the six product parts, and
  `tests/` is none of them. The inputs go where the measurements already live: in the harness,
  `tests/timed_run.py`. The new tests sit beside the tests of that harness, in
  `tests/integration/test_timed_run.py`.
- **Packet check — no conflict, and two lines the change brings up to standard.**
  `testing_python.md` § Rules, "The seam is a hand-written fake passed to the constructor — not
  `monkeypatch.setattr` on the module under test", is the line this change exists to meet. It
  answers the packet departure that the carry change's design handed on for these four sites. That
  entry is `shukuba-refine`'s to close, not this run's. The Python conventions' bullet that forbids
  a default on a collaborator binds a unit, and every unit here meets it. The measurements and
  `verdict` build nothing and are handed everything. The eight block runners now take their
  measurement with no default, and their collaborators keyword-only. That last part fixes the
  base's three positional collaborators, because the runners are edited here anyway. The defaults
  sit on `main` only, and `main` is the harness's composition root. It is the one function that
  builds the clock, the saved data and the sites, and it names the real implementations, which is
  what `arch_defaults.md` § Composition Root gives that function. The request asks for those
  defaults ("defaulting to the real one"). No interface or hint here asks for code a packet line
  forbids, and no packet departure is handed on.
- **Delegated gates swept.** Every `verified by:` in `docs/nfdr.md` and `docs/adr/` that names a
  review at `development-design` was read. QC-23, QC-27, QC-39's `.behave/` lock check, QC-46's
  saved field, QC-67, QC-70, QC-73, QC-74 and QC-84 each bind a change to `web`, `web/surface/`,
  `motion.js`, `tracker18.css`, the fonts, `tests/e2e/`'s harness, `.behave/`'s manifest or lock,
  or a saved field. This change touches none of them, so none is triggered. Of the carried entries:
  - **QC-12: holds.** The change adds no part and no module. It adds 16 inputs, one alias and two
    tests, which the request pays for.
  - **QC-41: holds.** No secret is read, held or written.
  - **QC-60: holds.** Only Python 3.11 features: keyword-only parameters, `collections.abc.Callable`,
    and pytest 9.1.1 fixtures already in use.
- **QC-40 review, every-review moment, packages: no advisory.** An OSV batch query
  (`api.osv.dev/v1/querybatch`) on 2026-11-18 returned no advisory for any of the 27 distinct
  packages pinned across `uv.lock` (13) and `.behave/uv.lock` (16). No dependency is added or
  moved.
- **QC-40 review, every-review moment, browser build: not blocking, owed by 2026-12-11.** The
  `.behave/` pin `playwright==1.65.1` installs Chromium 158.0.8127.18 (the installed build reports
  that version). Chrome's release feed, read on 2026-11-18, holds two Stable Channel Updates for
  Desktop with Critical fixes since that build was cut. The update of 2026-11-17 promotes
  158.0.8127.36 and lists six Critical CVEs: CVE-2026-130963, CVE-2026-131031, CVE-2026-131060,
  CVE-2026-131008, CVE-2026-131054 and CVE-2026-130975. The update of 2026-11-11 (157.0.8103.78)
  lists Critical fixes too. The vendor does not say whether 158.0.8127.18 carries either set, so
  this review treats the build as affected. The oldest advisory is 7 days old, inside the 30-day
  window, so the change is not blocked. The pin has to move, or the owner has to record a dated
  exception, by 2026-12-11, the same date tracker17's clock-fake change's design gave for the
  same build. The 2026-11-17 Critical fixes are owed by 2026-12-17. This change does not move the
  pin.
- **QC-40 review, the four browsers: nothing to read.** `tests/e2e/` holds only `.gitkeep`, so there
  is no end-to-end run whose release line (QC-82) could be checked against each vendor's current
  release.
- **QC-40 review, package feed: down.** The checking account has admin on the repository that holds
  tracker18. Its Dependabot alerts endpoint answered "Dependabot alerts are disabled for this
  repository." (403). By QC-40's words the feed is down, so no discrepancy is raised.
- **No ask of QA's step.** QA's record reads "No reach", and nothing in this design needs a
  scenario to change.
