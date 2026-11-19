# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `2026-11-19_build-the-repository` (project tracker18). **Mode:** workflow.
**Outcome:** clean pass. The code already did what its intent says. Two tests were added where the
intent named a behaviour that no test held, and both passed on the code as it stands.

## Deferrals

None. The newest closing marker, `developer: 2026-11-19_build-the-repository — implementation
complete` (`75f3a1c`), carries no `Deferred:` line and no `Failing:` line.

## What was reviewed

- `products/tracker18/tests/integration/test_fresh_clone.py`, the only product file the change
  edits (`git diff --name-only main...HEAD -- products/` prints that one path). The review covered
  `_clone` as rewritten, the new constants (`PRODUCT_IN_CLONE`, `BUILT_DIRECTORY`, `BUILT_IDENTITY`,
  `STAND_IN_TRACKER`, `GIT_QUIETLY` moved), `_stand_in_repository`, `_stand_in_source` delegating to
  it, `_stand_in_run` handing over the tracker directory, the two helpers `_clone_of` and
  `_repository_state`, the two guard cases and the three new cases (five ids).
- The callers of what moved. `.behave/` names neither `_clone` nor `run_fresh_clone` (a `grep` for
  `test_fresh_clone`, `_clone` and `run_fresh_clone` under the product's `.behave/` printed
  nothing), so the change of what `source` names reaches only this file.

## The intent it was checked against

- `tl_instruction.md`, Tasks 1 to 4, as the primary intent.
- `change_spec.md`, CP-452 to CP-469, as the behavioural spec.
- `change_request.md` **Request**, and `change_design.md` § *Records this change makes false*.
- `docs/nfdr.md` § 9, the bullet *The fresh-clone test uses the machine's own tools* (RN-17, RN-18),
  for the rules the spec cites from it.
- `docs/fdr.md` does not mention the fresh-clone test (as `change_design.md` records), so it
  added no context.

## The tests added or fixed

No test was wrong. Each existing case asserts what the intent says, and the new cases came from the
spec and match it. Two tests were added:

1. **A third case for `test_a_tracked_file_edited_on_disk_is_in_the_clone_as_it_is_on_disk`, the
   id `staged, then edited again on disk`.** CP-454 says an edited tracked file is in the clone
   "with its bytes as they are on disk", staged or not, and CP-452 says the files are "the
   product's files as they stand on disk". In the two cases the plan named, the disk and the index
   hold the same bytes when the edit is staged, so a `_clone` that copied the index's bytes instead
   of the disk's would pass the staged case. The new case stages one text, then writes another on
   disk, and asserts that the clone holds the disk's text. The parameter now names the text that
   gets staged (`None` for an unstaged edit). The two cases that were there keep their ids and
   their assertions.
   Probe: with `_clone` changed to write `git show :./<path>` (the index's bytes) in place of the
   copy, this case and `not staged` failed and `staged, not committed` passed. The new case is
   the one that catches an index read when the edit is staged.
2. **`test_a_run_that_built_and_cloned_leaves_nothing_it_made_behind`.** CP-464 says the built
   folder and its repository are gone once `run_fresh_clone` returns, "with the built folder
   counted among what the run made". No case checked that on a run that reached the build:
   `_nothing_of_the_run_is_left` checks only the scratch, and the one case that counts scratches
   (`test_a_run_whose_clone_fails_leaves_no_scratch_behind`) fails before anything is built. The new
   case runs a stand-in tracker that prints its line and ends, with every temporary folder the run
   makes sent to a folder of the case's own, as `_scratches_in` already does. It asserts the run's
   finding and that the folder is empty afterwards.
   Probe: with `_clone` building in a temporary folder of its own (`tempfile.mkdtemp()`) instead of
   in the scratch, this case failed and the other 29 cases passed.

Both probes were made in the change's worktree on a copy of the file, and the file was restored
byte for byte afterwards (`cmp` reported no difference).

## The finding

No issues. Nothing was misplaced and nothing was moved. Every behaviour of the intent now has a
correct test, every test passed, and no code changed.

Checked by reading the diff against the intent, beyond the suite:

- CP-459: `grep -n "rev-parse" tests/integration/test_fresh_clone.py`, run from the product root,
  printed nothing (exit 1).
- CP-462: `grep -n -i "skip" tests/integration/test_fresh_clone.py` printed nothing (exit 1). The
  two tests this run added carry no such word.
- CP-461: a plain folder makes `git ls-files` exit 128 inside `run_fresh_clone`'s `try`, and the
  existing case under `GIT_CEILING_DIRECTORIES` holds it. A product inside some other repository
  that does not track it lists no files, and the build's `commit` then fails with nothing to
  commit, so that case raises as well.
- CP-460: `ls-files` reads the index and does not write it, and every write the build makes is
  under `scratch`. The guard case compares status, index entries and refs before and after.
- CP-463: the address check runs before `mkdtemp`, and the build is inside the scratch, so
  nothing is made before the finding.
- CP-468: `_clone`'s docstring names no commit, and the module docstring's first line now says
  the clone is "of the product's files". The other docstrings in the diff belong to new helpers, or
  to `_stand_in_source`, whose docstring is unchanged.
- The executable bit and links: `shutil.copy2(..., follow_symlinks=False)` copies the mode and the
  link as they are, and a missing path is tested with `is_symlink()` before `is_file()`, so a
  dangling link is not left out. Nothing in the suite tests this, as the plan's *Held by review*
  says.
- Compile gate: `python3 -m compileall -q` on the file exited 0.

## Calls made

1. **Three lines over 100 columns, left as they are.** The question is whether lines 79, 110 and
   263 of the file (104, 101 and 106 columns) should be wrapped to meet `conventions.md` § Surface
   style. All three are docstrings that were there before this change and that it does not edit.
   One reading: the boy-scout rule asks for them to be wrapped in the change that edits the module.
   The other: CP-468 and Task 4 leave a docstring this change keeps true as it is, and expect the
   diff to touch no docstring except the module's first line and `_clone`'s. I took the second.
   The line rule is applied by a reader and no gate enforces it.
   `found_while_walking.md` § *A module the change edits is brought up to the standard* covers only
   collaborators and unit tests, so it does not require the wrap, and wrapping would break a check
   the plan states. The call is the Tech Lead's to confirm. If it is reversed, a later change
   wraps the three lines, and no behaviour changes.
2. **The test keeps building its own collaborators.** The question is whether this skill's
   repair applies: under `arch_defaults.md` § *Dependency Graph Rules* and `conventions.md` "A module
   is given its collaborators; it constructs none", code that builds its own collaborators does not
   pass. `_clone`, `_stand_in_repository` and the new cases start `git` and use the filesystem
   directly. `docs/nfdr.md` § 9 records the owner's ruling (RN-18) that this is a layer-2 test that
   keeps the real tools and that mocking `git` is not the answer. `languages/README.md` § *A fix that
   hands a collaborator in is not a topology decision* says "An Accepted ADR, the NFDR or the FDR that
   sets the packet line aside still wins … The stage that meets one keeps the code's form and cites
   that record." I kept the form and cite NFDR § 9, RN-18. No unit test is involved: every case in
   the file is layer 2. The ruling is the Principal Architect's record. If it were reversed, the
   file would need a process port and a fake, and that would be a new change.

## Placement

The parts table is `docs/SDD.md` § 3. Its frame puts `tests/` at the product root, and no part's
*Owns* covers test-harness code.

- `_clone`'s rewrite, the new constants, `_stand_in_repository`, `_clone_of`, `_repository_state`,
  the five case functions the developer added and the two this run added: these sit in
  `tests/integration/test_fresh_clone.py` and have **no owning part**. They stay in the file, where
  the test already lives, as `change_design.md` §2 places them.
- Nothing was moved, so there is no `… — placement` commit, and no suite run was needed before a
  move.

## Language resolution

- **Python** — declared on the project card's `Languages:` line, chain step 1. Packet
  `languages/python/README.md` was opened, and every concern file it routes was read:
  `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `environment.md` and, for Testing, `testing_python.md`. `arch_defaults.md` and
  `testing_doctrine.md` were read beside them. How they bore on the change:
  - `conventions.md` § Surface style: the lines this run added are within 100 columns and use
    double quotes. The three older long lines are Call 1.
  - `conventions.md` § Typing: the new case's parameter is annotated `str | None` (the builtin
    union), as the file's other case parameters are annotated. A test function's return is
    `-> None`, as every case in this file has it.
  - `conventions.md` § Constructs, "A module is given its collaborators": the NFDR sets it aside
    for this file. That is Call 2.
  - `conventions.md` § Comments and docstrings: the one `#` block in `_clone` sits above the
    construct and says why the disk is checked.
  - `errors_logging.md` § The cut: `_clone` lets `CalledProcessError` from `check=True` out and
    catches nothing, which is what keeps CP-461.
  - `testing_python.md` layer 2 (pytest with `tmp_path` and the real adapter): every case is
    layer 2 and writes under `tmp_path`. The new case's `monkeypatch.setattr(tempfile, "tempdir",
    …)` goes through the file's existing `_scratches_in`. It does not patch the module under test.
    It points where the standard library puts the run's scratch, as the two existing cases do.
  - `testing_doctrine.md` § *A test reads nothing of the machine it runs on*: the change removes the
    read of a commit of the repository's history (no `rev-parse`, no `HEAD`). The test still uses
    the machine's own tools and still reads `data/`, under NFDR § 9 (RN-18, and the next station
    for the `data/` read).
  - `quality_gates.md`: both gates passed. Compile exited 0 and the suite exited 0.
  - `environment.md`: the product has no CI, so the gate tool chose the owner's Mac (the
    `Environment:` line above).
- **JavaScript** — declared on the same line, chain step 1. Router `languages/javascript/README.md`
  was opened, and all seven concern files were read (`toolchain.md`, `layout.md`, `quality_gates.md`,
  `conventions.md`, `errors_logging.md`, `testing.md`, `environment.md`). They bore on nothing,
  because the change holds no JavaScript file.

## Test evidence

- The file alone, after the two tests were added: `30 passed in 12.30s` (28 before this run, plus
  the new id and the new case).
- The full suite, run once through the gate tool, is the run the verdict rests on. Command: the
  card's `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`. It printed
  the `Environment:` line above, exited 0, and reported `3482 passed, 2 skipped in 424.10s`. The
  developer's closing run reported 3480 passed and 2 skipped, and this run added 2 test ids. The
  error file was empty.
