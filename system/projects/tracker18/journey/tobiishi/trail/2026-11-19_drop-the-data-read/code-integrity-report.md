# Code integrity report

Integrity: pass
Environment: owners-mac — no CI
Lane check: small

**Change:** `2026-11-19_drop-the-data-read` (project tracker18). **Mode:** workflow, small lane.
**Outcome:** clean pass. The code already did what its intent says. No test was missing or wrong.
This run rewrapped three older docstrings in the edited file to meet the 100-column line rule
(Call 2). The rewrap changes no behaviour.

## Deferrals

None. The newest closing marker, `developer: 2026-11-19_drop-the-data-read — implementation
complete` (`3345a35`), carries no `Deferred:` line and no `Failing:` line. This is a small change, so
the four deferral checks are not run (no plan, no tasks).

## Lane check

All six clauses of `development_flow.md` § *The small lane* hold of the request and the branch's
diff:

1. **The result is settled.** The request names the exact lines to remove (`_data_state`, and in
   the README fresh-clone test `data = PRODUCT_ROOT / "data"`, `before = _data_state(data)` and the
   closing `assert _data_state(data) == before`). It also gives the greps and the suite run that
   show the result.
2. **Nothing about what is built is left open.** The one open-ended instruction is to correct any
   docstring or comment that the removal leaves false or that names a read of `data/`. The
   request's own grep (item 2) settles that, and it prints nothing. Every place the diff changes is
   a test: `git diff --name-only main...HEAD -- products/` prints only
   `products/tracker18/tests/integration/test_fresh_clone.py`. The developer settled no "how" the
   request left open (its review notes report no divergence).
3. **Its premises hold on `main`.** `git show main:products/tracker18/tests/integration/test_fresh_clone.py | grep -n _data_state`
   prints lines 459, 523 and 536, as the request says. The four tests it names exist on the branch:
   `test_fresh_clone.py:419` and `:435`, `test_saved_data.py:211` and `test_reach.py:195`.
4. **It builds nothing new.** The diff deletes 14 lines and rewraps three docstrings in one existing
   test file. It adds no file, module or package.
5. **It touches no risky ground.** It removes a test's read of the saved tasks. It does not touch
   saved data, its format, timing or credentials.
6. **The product's documents ask nothing more of it.** NFDR § 9, the bullet *The fresh-clone test
   uses the machine's own tools*, governs the file, and the request carries it: the real tools stay,
   and the `data/` read comes out. NFDR QC-62's Ruff gates cover the whole tree, the test file
   included. The suite runs them (`docs/nfdr.md` § 10, rows `ruff format --check .` and
   `ruff check .`, column *suite*), and item 4's suite run passed. The SDD § 3 parts table owns no
   test-harness code. The FDR, ADR records, `DESIGN.md` and `CONTENT.md` have no entry for this
   test.

## What was reviewed

- `products/tracker18/tests/integration/test_fresh_clone.py`, the only product file the change
  edits. The review covered the removal of `_data_state`, the three lines of
  `test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone` that fed it, and the
  whole file's docstrings and comments for any mention of reading `data/`.
- The names the removal could leave unused: `Path`, `PRODUCT_ROOT` and `PRODUCT_DATA_END` are still
  used elsewhere in the file. The file compiles (`python3 -m compileall -q`, exit 0), and Ruff's
  format check and lint both pass on it.
- What replaces the read, which the request says must not be weakened. These four tests are not in
  the diff, and `git diff main...HEAD` over `test_saved_data.py` and `test_reach.py` prints
  nothing:
  `test_the_first_line_check_refuses_a_location_outside_the_clone`,
  `test_the_page_check_refuses_a_page_that_is_not_the_first_run_page`,
  `test_default_location_is_the_product_data_directory` and
  `test_default_location_and_clock_are_reached_only_where_the_clauses_allow`. All four pass when
  run by name (`4 passed`) and in the full suite.

## The intent it was checked against

- `change_request.md`, its **Request** and its four done-when items. On a small change this is the
  whole intent (no `tl_instruction.md`, no `change_spec.md`).
- The station `tracker18 · shukuba · 2026-11-19_drop-the-data-read`, whose four reached-when items
  the request carries word for word, and its guardrail.
- `docs/nfdr.md` § 9, the bullet *The fresh-clone test uses the machine's own tools* (RN-17, RN-18,
  RN-21), for why the read comes out and what replaces it.
- `docs/fdr.md` does not mention the fresh-clone test, so it added no context.

## The tests added or fixed

None. The intent is a removal, and its proof is the request's three greps and the suite run. No
behaviour is added that a new test could hold. The checks that replace the read already exist and
pass. Whether to add a lasting guard against the read coming back is Call 1.

The request's done-when items, checked at this run's tree:

1. `grep -n "_data_state" products/tracker18/tests/integration/test_fresh_clone.py` printed
   nothing (exit 1).
2. `grep -n -E 'PRODUCT_ROOT / "data"'` on the same file printed nothing (exit 1), and
   `grep -n -i -E "saved task|read.*data/|data/.*(before|after)"` printed nothing (exit 1).
3. The four tests named above exist and pass.
4. The card's test command, run through the gate tool, exited 0 (§ *Test evidence*).

## The finding

No issues. No bug was found and nothing was misplaced. Every behaviour in the intent is held by a
check that passes. The one edit this run made is the docstring rewrap (Call 2).

One record the change makes false, left for its owner. NFDR § 9 still says "**The saved-tasks read
is still in it.** … Until it lands, the test reads the files under `data/`. When it lands, this
bullet says the test reads none of them, and drops this sentence." The change has landed that, so
the sentence is now false. The request and the station both leave it to the Principal Architect
once the station is reached, and this run did not edit it. The PM's route refine can raise it
through a companion item on the NFDR.

## Calls made

1. **No lasting guard test was added.** The question: should this run add a test that fails if
   the fresh-clone test ever reads `data/` again (for example, one that greps the file)? One
   reading is that the intent is proven only if something keeps the read out. The other is that
   the request names greps as the proof and states "Every case the change turns green that is red
   when it opens: none". I took the second. The request gives exact checks and asks for no new
   test, and a grep test of a test file is machinery the intent does not ask for. What the read
   used to catch, a run that writes to the operator's `data/`, is already caught by the first-line
   and first-run-page checks and the two `DEFAULT_LOCATION` tests (NFDR § 9). The PM, who wrote
   the request, can confirm or reverse this. If reversed, a later change adds the guard. Nothing
   here changes.
2. **Three older docstrings over 100 columns were rewrapped.** The question: should lines 79, 110
   and 263 of the file (104, 101 and 106 columns), which were there before this change, be wrapped
   to meet `languages/python/conventions.md` § Surface style, "Lines stay within 100 columns"? The
   product's own `pyproject.toml` sets Ruff's `line-length = 100` too. The review of the previous
   change, `tracker18 · tobiishi · 2026-11-19_build-the-repository` (its *Calls made*, item 1),
   left them alone because that change's plan kept every other docstring as it was. It said that
   "a later change wraps the three lines". This change's request sets no such limit. It is a change
   to this test file only, and a module the change edits is held to the packet, not to the file's
   habit (`languages/README.md` § Precedence). So I wrapped each one into a one-line summary and a
   second sentence, keeping its words. The third docstring's second sentence gained "It returns"
   so it reads as a sentence. All three now fit within 100 columns. Ruff's format check and lint
   pass on the file, and the suite is green. This is the Tech Lead's call to confirm, since the
   earlier call was routed to that seat. If reversed, the three docstrings go back to one line each,
   and no behaviour changes.

## Placement

The parts table is `docs/SDD.md` § 3. No part's *Owns* covers test-harness code, and the product's
`tests/` folder sits at the product root, outside every part.

- **No new logic.** The developer's commit only deletes code. This run's edit only rewraps
  docstrings. Nothing was moved, so there is no `… — placement` commit.

## Language resolution

- **Python**: declared on the project card's `Languages:` line (`Python, JavaScript`), chain
  step 1. Packet `languages/python/README.md` was opened, and every concern file it routes was
  read: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `environment.md` and, for Testing, `testing_python.md`. `arch_defaults.md` and
  `testing_doctrine.md` were read beside them. How they bore on the change:
  - `conventions.md` § Surface style: the file now has no line over 100 columns (Call 2). Its
    docstrings are triple-double-quoted.
  - `conventions.md` § Constructs, "A module is given its collaborators": the file still starts
    `git` and `/bin/sh` itself. NFDR § 9 (RN-18) records the owner's ruling that this layer-2 test
    keeps the real tools. `languages/README.md` § *A fix that hands a collaborator in is not a
    topology decision* says "the NFDR … that sets the packet line aside still wins", so the form
    stays, citing that record. Every case in the file is layer 2, so no unit test touches a real
    resource.
  - `testing_doctrine.md` § *A test reads nothing of the machine it runs on*: the change removes
    the file's last read of something neither committed beside the test nor made by it, the saved
    tasks under `data/`. What it still reads of the machine is its tools, under the ruling above.
  - `testing_doctrine.md` § *Below end-to-end, a test's double is the language's checked library
    mock*: the file uses no mock. Its one `monkeypatch.setattr` points the standard library's
    `tempfile.tempdir` at a folder of the case's own (`_scratches_in`). It does not patch the
    module under test.
  - `quality_gates.md`: both gates passed. Compile exited 0 on the file, and the suite exited 0.
  - `toolchain.md`: every suite run used `uv run --locked`, never a bare `pytest`.
  - `environment.md`: the product has no CI, so the gate tool ran the suite on the owner's Mac (the
    `Environment:` line above).
  - `layout.md` and `errors_logging.md` bore on nothing: no file was added and no failure handling
    or output was touched.
- **JavaScript**: declared on the same line, chain step 1. Router `languages/javascript/README.md`
  was opened, and all seven concern files were read (`toolchain.md`, `layout.md`,
  `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md`, `environment.md`). They
  bore on nothing, because the change holds no `.js`, `.mjs` or `.cjs` file. A polyglot product
  applies each packet by the extensions of the files a change touches (`languages/README.md`
  § Conflict and polyglot).

## Test evidence

- An earlier run of the test command exited 0 and printed `Environment: owners-mac — no CI`. It ran
  on the developer's tree, before this run's edit, and reported `3482 passed, 2 skipped in 429.77s`.
- An earlier run of the test command exited 0 and printed `Environment: owners-mac — no CI`. It ran
  after the first rewrap of the three docstrings and reported `3482 passed, 2 skipped in 427.19s`.
- The run the verdict rests on is the last full run, through the gate tool, on the tree this
  report is committed with. Command: the card's `uv run --locked --project products/tracker18 pytest
  products/tracker18/tests/`. It printed the `Environment:` line above, exited 0, and reported
  `3482 passed, 2 skipped in 424.78s`. The error file was empty. The two skips are in
  `tests/integration/test_ready_start.py` and `tests/integration/test_unreadable_start.py`, not in
  the file this change edits. The developer's closing run reported the same counts.
- The four tests the request names, run by name with `uv run --locked --project products/tracker18
  pytest`: `4 passed`.
- On the edited file: `ruff format --check` printed "1 file already formatted", `ruff check` printed
  "All checks passed!", and `python3 -m compileall -q` exited 0.
