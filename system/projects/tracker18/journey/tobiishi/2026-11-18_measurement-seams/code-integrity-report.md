# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** 2026-11-18_measurement-seams (tracker18) — the timed-run harness takes its measurements
handed in.
**Mode:** workflow. **Outcome:** clean pass. The code already did what its intent says. One
assertion was added to a test, and no code was changed.

Every product path below is relative to the product root, `products/tracker18/`.

---

## Deferrals

**None.** The newest closing marker on the branch (`developer: 2026-11-18_measurement-seams —
implementation complete`) carries no `Deferred:` line and no `Failing:` line, so there is no
deferral to check and no case to leave alone.

## What was reviewed

- `tests/timed_run.py` — the `contextlib` import, the `Measurement` alias, `main` (its 16
  keyword-only measurement inputs, the no-directory branch and the body), and the eight block
  runners `_run_new_actions`, `_run_move`, `_run_filter`, `_run_sort`, `_run_summary`,
  `_run_delete`, `_run_rename` and `_run_project_delete`.
- `tests/integration/test_timed_run.py` — the four rejecting tests
  (`test_timed_filter_failures_reach_main_verdict`, `test_timed_sort_failures_reach_main_verdict`,
  `test_timed_run_includes_summary_failure_in_exit_status`,
  `test_a_failed_rename_or_other_action_makes_the_run_exit_nonzero`), the rename test's docstring,
  the new `WHOLE_RUN_LABELS` and `MEASUREMENT_INPUTS` constants, and the two new tests
  (`test_main_hands_each_measurement_what_the_real_one_receives`,
  `test_main_prints_a_handed_in_creates_measurements_rows`).
- The reviewed diff is the branch against its merge base, `fe5c8cf`: the developer's commits
  `a068d2c` (red), `8699f29` (green), `41f6f2e` (Task 2 review) and `d2d0797` (marker).

## The intent it was checked against

- `tl_instruction.md` — Task 1's *What to build*, its *Behaviours to verify* and *Held by review*,
  and Task 2's *Deliverables verified by review*.
- `change_spec.md` — CP-439 to CP-451, and its Examples table.
- `change_design.md` — § 3's call contract table, § 4's hints, § 5's test rows and checks outside
  the suite, and the Architect Review Notes.
- `docs/fdr.md` — read for context. It has no sentence on the harness.

## Placement

The parts table is `docs/SDD.md` § 3. Its six parts are `domain`, `application`, `persistence`,
`web`, `surface` and `main`. `tests/` belongs to none of them: the units table puts it in the
product-root unit's frame, beside `main.py` and `errors.py`.

| Logic the change wrote | Owning part | Result |
|---|---|---|
| `main`'s 16 measurement inputs and its body in `tests/timed_run.py` | **no owning part** | stays in the harness, where the measurements already live |
| The `Measurement` alias | **no owning part** | stays in the harness |
| The eight block runners' new parameters | **no owning part** | stays in the harness |
| The two new tests and their constants | **no owning part** | stays beside the harness's other tests |

Nothing was moved, so there is no placement commit. This agrees with `change_design.md` § 2 and its
Architect Review Notes, kind (e).

## Language resolution

- **Python** — step 1 of the chain, `project.md` `Languages:` (`Python, JavaScript`). Packet
  opened: `languages/python/README.md`, and every concern file it routes — `toolchain.md`,
  `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md`, and
  `engineering/testing_python.md` outside the folder. `engineering/arch_defaults.md` and
  `engineering/testing_doctrine.md` were read beside them.
- **JavaScript** — step 1, the same line. Its router, `languages/javascript/README.md`, was opened.
  No JavaScript file is in this change, so none of its concern files bore on the review.

How the code meets the bar:

- `testing_python.md` § Rules, *"The seam is a hand-written fake passed to the constructor — not
  `monkeypatch.setattr` on the module under test"*, and `testing_doctrine.md` § *Reach a
  collaborator through a seam; never patch the subject* — **met.** The four rejecting tests hand
  their stand-in through `main`'s input, and the CP-444 grep prints nothing.
- `conventions.md` § Constructs, *"Several collaborators arrive keyword-only, and none carries a
  default"* — **met by the eight block runners**, whose parameters are all keyword-only with no
  default. **Departed from by `main`**, whose 16 inputs each default to the real measurement. That
  departure is already handed on as a *packet departure* entry in `deferred_decisions.md` (§ *`main`'s
  measurement defaults*), written by development-implementation. This review read it and agrees
  with it (Calls made, call 2). It is not one of the two conflicts this skill repairs in its own
  run: `main` builds its collaborators because it is the harness's composition root, which is what
  `arch_defaults.md` § *Composition Root* gives that function.
- `arch_defaults.md` § *Dependency Graph Rules*, *"Only the composition root imports concrete
  implementations"* — **met.** `main` is the one function in the harness that names the real
  measurements and builds the clock, the saved data and the sites. Each runner is handed
  everything it uses.
- `testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing real* — **does
  not bear.** Every test in this change is a layer-3 Application test, as the test file's opening
  docstring and `change_design.md` § 5 state. Each writes only in its own `tmp_path`.
- `conventions.md` § Typing and § Comments and docstrings — **met.** `Callable` comes from
  `collections.abc`, unions are PEP 604, every runner and `main` are annotated, and `main`'s
  docstring states its call contract.
- `quality_gates.md` § *What a product installs* (Ruff) — **met.** `uv run --locked ruff format
  --check .` printed "188 files already formatted" and `uv run --locked ruff check .` printed "All
  checks passed!", both run from the product root over the finished tree, this review's edit
  included.
- `errors_logging.md` § Exiting, the `main(argv: …)` spelling — **inherited, not new.** `main` kept
  the parameters it had at the base and still ends the file as `sys.exit(main())`.

## Tests added or fixed

- **Strengthened `test_main_hands_each_measurement_what_the_real_one_receives`.** It now also
  asserts that the 16 sites handed to the 16 measurements are 16 different objects. The docstring
  says so too.
  - **Why.** CP-441 says each action's measurement receives "the action's own site", and
    `change_design.md` § 3's table repeats it. The test checked each action's saved data, its
    timer and its keywords, but not its site. The suite's other assertions only catch a wrong site
    when the real measurement then fails on it. That does not happen for an action that only reads.
  - **Proof that it catches a fault.** I edited `_run_sort` for a moment so the sort was handed the
    filter's site, then put the file back. Every assertion the test made before passed, `main`
    returned 0, and only the new assertion failed (`assert 15 == 16`). A second edit, handing the
    task edit the task-add site, was already caught by the test's `status == 0`.
- No test was found wrong. Every other behaviour in Task 1's *Behaviours to verify* has a test that
  says what the intent says:
  - The four rejecting tests keep their 13 ids and every assertion. Each hands its one stand-in in
    through the matching input (CP-445). The rename test's docstring no longer says `main` has no
    seam (CP-446).
  - The receives test covers what each input receives and when (CP-439, CP-441):
    - each input is called once, in CP-439's order;
    - the creates get `site`, `to_time` and `timer`, with `to_time == specs()`;
    - the Summary gets `today`, and it is the harness's own `_local_today`;
    - each `saved_data` is on its action's own folder, and each `timer` is the one handed to `main`;
    - each call comes right after its fixture line, and the creates come before any line;
    - the run returns 0 and prints the default run's labels.
  - The creates test covers a handed-in measurement's rows reaching the verdict (CP-441). Its rows
    are the run's first lines, the refused one makes `main` return 1, and no later line reads
    `refused` or `over`.
  - The tests on the `whole_run` fixture call `main(directory, timer)` and are unedited, so they
    still cover CP-440.

## The finding

**No issues.** The code does what its intent says, and nothing was misplaced. No bug was found and
no code was changed. One assertion was added to a test that already passed (above). The two items
under *Held by review* in Task 1 hold when the diff is read:

- The no-directory branch opens the temporary directory on a `contextlib.ExitStack` and runs the
  same body, with every input reaching it. There is no second call to `main`.
- None of the eight block runners takes a default on any parameter. Only `main` has defaults.

The checks outside the suite in Task 2 were run again on the finished tree, from the product root:

- CP-444: the grep printed nothing and exited 1.
- CP-446: the grep for "no seam" printed nothing and exited 1.
- CP-443: the constants read `LIMIT_SECONDS = 1.0`, `TASK_VOLUME = 1000` and
  `COMMENTS_PER_TASK = 20`.
- CP-451: `git diff --stat` against the merge base, over `products/`, lists only the two
  tracker18 test files.
- CP-442: `python3 tests/timed_run.py` printed 106 lines, none of them reading `over` or `refused`,
  and exited 0.
- CP-450: Ruff passed both checks, as given above.

## Calls made

1. **What the Summary's input is called.**
   - **The question.** `change_design.md` § 3 and `tl_instruction.md` Task 1 name it
     `project_summary`. The code names it `summary_open`, which was the developer's call
     (recorded in the green commit and the marker's Developer Review Notes).
   - **The readings.** (a) Keep `summary_open`. (b) Rename it to `project_summary` and narrow the
     guard in `test_timed_summary_validates_rows_independently`. That guard refuses the bare word
     `project_summary` anywhere in the harness's Summary text, as the name of an oracle the harness
     must not use.
   - **Taken: (a).** CP-439 leaves naming to the design, and the design's own rule is that each
     name says which action it times. `summary_open` meets that rule. Reading (b) would loosen a
     standing independence check, and the plan says nothing else in that file changes. (a) is
     also the smaller change and the easier one to reverse.
   - **Whose document.** The Architect's (`change_design.md` § 3) and the Tech Lead's
     (`tl_instruction.md` Task 1).
   - **If they rule the other way.** The input is renamed in `main`, in `_run_summary`, in the
     Summary rejecting test and in `MEASUREMENT_INPUTS`. The guard's pattern is then narrowed so
     that it still refuses the oracle names.
2. **Whether `main`'s defaults are repaired here or handed on.**
   - **The question.** `conventions.md:141-142` forbids a default on a collaborator.
   - **The readings.** (a) The code builds its own collaborator, so this review must repair it.
     (b) It is another packet conflict whose only fix changes an interface, so it is handed on.
   - **Taken: (b).** `main` is the composition root, which may name and build concrete
     implementations (`arch_defaults.md` § *Composition Root*). The defaults are what CP-439 and
     CP-440 ask for. With no defaults, `main()`, `main(directory)` and `main(directory, timer)`
     would no longer behave as at the base. The existing entry in `deferred_decisions.md` already
     hands the conflict on, so this run wrote no new one.
   - **Whose document.** The PM's, at `shukuba-refine`, where that entry is placed. The rule
     itself belongs to the Python packet's owner.
   - **If they rule the other way.** The spec's CP-440 has to move first, because no code can meet
     both the rule and CP-440.
3. **How "the action's own site" is checked.**
   - **The question.** `Site` exposes nothing public that links it to its saved data.
   - **The readings.** (a) Reach through the private attributes, `site._tracker._saver`, and
     compare with `saved_data`. (b) Assert that the 16 sites are 16 different objects. (c) Rely
     on the delegated real measurement failing on a wrong site.
   - **Taken: (b).** (a) would make the test read inside the subject, which
     `testing_doctrine.md` § *Reach a collaborator through a seam* warns against. (c) misses an
     action that only reads (shown above). (b) catches a site handed to two actions. Together with
     the saved-data check and the delegated measurements passing, it pins each site to its own
     action.
   - **Whose document.** The Product Owner's (`change_spec.md` CP-441) and the Architect's
     (`change_design.md` § 3).
   - **If they rule the other way.** The assertion is removed, or replaced once `Site` offers a
     public way to read its saved data.

## Test evidence

- One full run of the card's `Test command:`, through the gate tool with `--gate code-integrity`:
  exit 0, "3473 passed, 2 skipped in 429.54s (0:07:09)". The one-minute load average was about 3.1
  before the run and about 4.6 after it, so the CP-447 repeat clause did not come into play. Its
  `Environment:` line is the one under the verdict above. No earlier full-card run was made.
- The strengthened test on its own: "1 passed in 4.25s". It failed with the sort handed the
  filter's site, and with the task edit handed the task-add site. Both edits were undone, and
  `cmp` against the saved copy confirmed the harness was put back byte for byte.
- `uv run --locked ruff format --check .` and `uv run --locked ruff check .`, from the product root:
  both exited 0.
