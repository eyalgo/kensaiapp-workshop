# Code integrity report

Integrity: pass
Environment: owners-mac — no CI
Lane check: small

**Change:** `2026-11-19_build-the-copy-from-disk` (project tracker18). **Mode:** workflow, small lane.
**Outcome:** clean pass. The code already did what its request says, and every test this run added
passed against it on the first run. This run added one Behave scenario for two lines of the
request's *What must not be weakened* that had no test. It formatted the developer's new step file,
which failed the NFDR's formatting gate (QC-62). It also rewrapped three lines of `readme_copy.py`,
all from `main`, that ran past 100 columns. Neither of those two fixes changes behaviour.

## Deferrals

None. The newest closing marker, `developer: 2026-11-19_build-the-copy-from-disk — implementation
complete` (`2773e11e`), carries no `Deferred:` line and no `Failing:` line. This is a small change,
so the four deferral checks are not run (no plan, no tasks).

## Lane check

All six clauses of `development_flow.md` § *The small lane* hold of the request and the branch's
diff:

1. **The result is settled.** The request gives the construction (the index's listing, less the
   files missing on disk, copied into a repository of its own and cloned), the two cases the new
   check must prove, the two greps and the Behave run that show the result.
2. **Nothing about what is built is left open.** The request hands on one how: how the check reaches
   its two cases without touching the checkout it runs from. That is allowed because every place the
   diff changes is a Behave check or its helper. `git diff --name-only main...HEAD -- products/`
   prints only `.behave/features/readme_copy.py`, `.behave/features/steps/readme_copy_steps.py` and
   `.behave/features/the_readme_copy_is_built_from_the_files_on_disk.feature`, and this run's edits
   are to the same three files. The developer settled that how with a throwaway repository and a
   patched `TRACKER_FOLDER` (Call 1). It settled one more how the request did not name: Git's
   background upkeep is turned off for the copy's own Git (Call 3). Both stay inside the test helper
   and fit the request.
3. **Its premises hold on `main`.** `git show main:products/tracker18/.behave/features/readme_copy.py`
   holds `rev-parse` at lines 161 and 162. It also holds "at the commit that folder's checkout is
   on" in the module docstring (line 5) and "at the commit its checkout is on" in
   `clone_repository`'s docstring (line 159). `_clone` in `tests/integration/test_fresh_clone.py`
   on `main` runs from line 191 to its `return clone` at line 217. The request cites 191–214, which
   is the body without the clone step. That difference does not change the premise.
4. **It builds nothing new.** It adds one feature file and one step file, both Behave test files,
   and three helper functions inside the existing `readme_copy.py`. It adds no module or package to
   the product.
5. **It touches no risky ground.** It does not touch saved data, its format, credentials or sign-in.
   The upkeep switch (Call 3) avoids a race inside the test's own throwaway Git. That race is not
   concurrency in the product.
6. **The product's documents ask nothing more of it.** NFDR § 9, the bullet *The Behave README
   scenarios' copy is held to the same rule*, governs `readme_copy.py`, and the request carries all
   of it: copy from disk, skip listed files missing on disk, the whole repository at its own paths,
   never-staged files not copied, built in the scratch folder, and failing with no `git` or no
   repository. NFDR QC-62's Ruff gates cover the whole tree, `.behave/` included. They now pass
   (§ *The finding*). The SDD § 3 parts table owns no test-harness code. The FDR, the ADR records,
   `DESIGN.md` and `CONTENT.md` have no entry for the Behave folder.

## What was reviewed

The branch's product diff against `main`: `products/tracker18/.behave/features/readme_copy.py`
(the rewritten `clone_repository`, the new `_repository_root`, `_files_on_disk` and `_git_output`,
`GIT_QUIETLY` and `BUILT_IDENTITY`, and both docstrings),
`products/tracker18/.behave/features/steps/readme_copy_steps.py` (new) and
`products/tracker18/.behave/features/the_readme_copy_is_built_from_the_files_on_disk.feature` (new).

## The intent it was checked against

`change_request.md` of this change, its **Request** with its four *Done when* items and its *What
must not be weakened* paragraph (small lane, so the request is the intent). NFDR § 9's bullet on the
README scenarios' copy, as context for clause 6. There is no `tl_instruction.md` or `change_spec.md`
for a small change.

## Tests added or fixed

- **Added: scenario "The copy is made in the scratch folder, and the repository it was built from is
  left as it was"**, with two new steps:
  - *the copy is cloned from a folder of its own inside the scenario's scratch folder, not from the
    repository it was built from.* It comes from the request's second construction bullet ("make that
    folder a Git repository with one commit, and clone it") and from *What must not be weakened*
    ("the copy is still made in the scenario's scratch folder and fetches nothing over the network").
    It reads the copy's `remote.origin.url` and asserts it is a local folder inside the scratch
    folder and not the repository the copy was built from. Against `main`'s `readme_copy.py` it
    fails: "The copy was cloned from the repository it was built from".
  - *the repository the copy was built from holds exactly what it held before.* It comes from *What
    must not be weakened* ("no scenario reads from or writes to the checkout it was started from")
    and from `clone_repository`'s own docstring ("nothing is written to the repository that holds
    the tracker"). The When step now records every file of the throwaway repository, its `.git`
    folder included, by its bytes, before the copy is built. This step then compares them after the
    build. It passes on `main` and on the branch, because neither writes there. To prove it can fail,
    a version of `clone_repository` that runs `git add --all` in the source repository was run
    against it. It failed and named `.git/index` and two new objects.
- **Fixed: none.** The developer's three scenarios were checked against the request. The first two
  are the request's two cases, and against `main`'s `readme_copy.py` they fail with "The copy's
  README is not the one on disk" and "The copy holds …/deleted.txt, which the disk no longer held".
  The third covers the whole repository and the never-staged file, and passes on `main` by design,
  as the developer recorded. Each one asserts what the request says, not what the code does.

## The finding

No behaviour bug. Two code-standard defects, each fixed in place (`found_while_walking.md`
clause 1):

- **The new step file failed the NFDR's formatting gate.** QC-62, `ruff format --check .` over the
  tree (`docs/nfdr.md` § 10), reported `.behave/features/steps/readme_copy_steps.py:49`: a
  `@given(...)` decorator split over three lines that fits on one. `ruff format` fixed it (Ruff
  0.16.10, the product's pin). Afterwards `ruff format --check .` reports 198 files already
  formatted, and `ruff check .` reports all checks passed. **For the PM:** the suite did not catch
  this. NFDR § 10 puts QC-62's three rows in the *suite* column, but no test under `tests/` runs
  Ruff: `grep -rn ruff products/tracker18/tests` finds only the dev-group pin check in
  `tests/architecture/test_pins.py`. A green suite therefore says nothing about QC-62. That gap is
  the NFDR's and the suite's, not this change's, and this run does not close it.
- **Three lines of `readme_copy.py` ran past the packet's 100-column rule** (`conventions.md:17`),
  all from `main`: a line of the module docstring's second paragraph, `last_section_commands`'s
  docstring, and the `clone_as_the_readme_says` assertion message. All three are rewrapped with
  their words kept, and the docstring paragraph is reflowed around the change. The module docstring's first paragraph had
  a line broken mid-sentence ("copied into a" / "Git repository"), and it is reflowed too.

## Calls made

1. **The check points `readme_copy.TRACKER_FOLDER` at its throwaway repository with
   `mock.patch.object`, rather than handing the folder in through a parameter.** *Readings weighed:*
   (a) replace the module constant, as the developer did; (b) add a `tracker_folder` parameter to
   `clone_repository` and have the check pass it. *Taken:* (a). Done-when item 1 asks that the check
   "run against `readme_copy.py` as it is on `main`" fails "on both cases". Under (b), `main`'s
   function has no such parameter, so the check would fail with a `TypeError` before either case was
   tested, and item 1 would prove nothing. The patched name is an input value, not a collaborator,
   and the code path it drives is the one the README scenarios run. `testing_doctrine.md` binds its
   checked-mock rule to layers 1 to 4 only, and this is a layer-7 Behave check. *Whose:* the request
   is the PM's, and the testing rule is core doctrine's. *If reversed:* `clone_repository` gains a
   folder parameter with `TRACKER_FOLDER` as its default, the step passes it, and item 1's red proof
   against `main` turns into a signature failure.
2. **`readme_copy.py` runs `git` and copies files directly, and is not given a port for either.**
   *Readings weighed:* (a) the collaborator rule (`arch_defaults.md` § *Dependency Graph Rules*;
   `conventions.md:92`) reaches this module, so it should be repaired here; (b) the module is the
   layer-7 harness itself, whose job is to drive real `git` and a real shell the way a reader does,
   so it is a test and not a unit under test. *Taken:* (b). `testing_doctrine.md` puts real
   resources above layer 1 and binds the double rules to layers 1 to 4. NFDR § 9 records the README
   scenarios as using the real `git` ("With no `git` or no repository, the copy cannot be built and
   the scenario fails"). The request fixes `clone_repository`'s call shape for its two callers.
   *Whose:* the Principal Architect's (NFDR § 9). *If reversed:* a process port and a file-copy port
   would be handed to `clone_repository`, and its callers in `readme_steps.py` would pass the real
   ones.
3. **The copy's own Git runs with `gc.auto=0` and `maintenance.auto=false`, which the request's
   model (`_clone`) does not set.** The developer recorded clones failing two times out of three
   under load. Its explanation is that background upkeep packs the new repository's loose objects
   while the clone reads them. *Readings weighed:* (a) the request says to build the copy "the way
   `_clone` … does", so these extra settings depart from it; (b) the request fixes what the copy
   holds and where it is made, and these settings change neither. *Taken:* (b). The copy holds
   exactly what the request lists, and the settings only stop Git work that runs in the background
   inside the scratch folder. *Whose:* the PM's (the request). *If reversed:* the two settings come
   out of `GIT_QUIETLY`, and the README scenarios may fail now and then for a reason that is not the
   README's. `_clone` in `test_fresh_clone.py` has the same shape and is left alone, as the request
   says it must be.
4. **The module docstring now says a scenario "never runs in, writes to or changes the checkout";
   `main` said "runs in, reads from or writes to".** *Readings weighed:* (a) the request's *What must
   not be weakened* includes "no scenario reads from … the checkout", so "reads from" should stay;
   (b) the request's own construction reads the checkout's index and files, so "reads from" would
   now be false. *Taken:* (b). The README's commands are typed in the copy and never read the
   checkout. Building the copy reads it, which is the point of the change. The new scenario proves
   the half that still holds: nothing is written. *Whose:* the PM's (the request). *If reversed:*
   the docstring would claim something the request's own construction breaks.

## Placement

The parts table (`docs/SDD.md` § 3) was read. Every piece of logic this change added is Behave
layer-7 support under `.behave/features/`: `_repository_root`, `_files_on_disk`, `_git_output` and
the rewritten `clone_repository` in `readme_copy.py`, and the steps in `readme_copy_steps.py`. **No
owning part.** The table's six parts (`domain`, `application`, `persistence`, `web`, `surface`,
`main`) own product code only, and none owns test-harness logic, so nothing was moved and no
`… — placement` commit was made. The three helpers sit beside `_git` and `clone_repository`, which
use them.

## Language resolution

- **Python.** Declared in `project.md` (`Languages: Python, JavaScript`), so chain step 1 answered.
  Packet opened: `languages/python/README.md`, with its concern files `toolchain.md`, `layout.md`,
  `quality_gates.md`, `conventions.md`, `errors_logging.md` and `environment.md`, and Testing routed
  to `testing_python.md`. `arch_defaults.md` and `testing_doctrine.md` were read beside it. What bore
  on this change: `conventions.md:17` (100 columns, applied, see the finding), `conventions.md:92`
  (collaborators, Call 2), `testing_python.md` § Rules on the checked mock and § Layer 7 (Call 1),
  and `quality_gates.md`'s Compile gate (`python3 -m compileall -q` over both files, exit 0). The
  product's own QC-62 Ruff gates outrank the packet (§ Precedence) and were run (the finding).
- **JavaScript.** Declared in `project.md`, chain step 1. Packet `languages/javascript/README.md`
  resolved. It bears on nothing here: no JavaScript file was written, changed or run.

## Test evidence

- **The card's test command, through the gate tool** (`gate_suite.py run --gate code-integrity`, with
  evidence recording no CI found in an inventory of the tracked files), **on the final tree**: exit
  0, `3482 passed, 2 skipped in 852.16s`. Its one `Environment:` line is the bare line at the top of
  this report. The suite does not run the Behave folder, so the two skips do not depend on this
  change.
- An earlier run of the test command exited 0 and printed `Environment: owners-mac — no CI`. It ran
  after the new scenario and the line wraps, before the Ruff format fix: `3482 passed, 2 skipped in
  1365.45s`. The run above is on the final tree because `tests/architecture/test_behave_imports.py`
  reads the step files.
- **Done-when 1**, in a throwaway clone of the branch with this run's edits laid over it: the new
  feature passed, 4 scenarios and 26 steps. With `main`'s `readme_copy.py` put back, it failed 3
  scenarios and passed 1, failing on the uncommitted README edit, on the unstaged deletion, and on
  the copy's origin. After the Ruff format fix, the feature passed again in the change worktree: 4
  scenarios, 26 steps.
- **Done-when 2:** `grep -n "rev-parse" products/tracker18/.behave/features/readme_copy.py` prints
  nothing.
- **Done-when 3:** `grep -n "commit" …/readme_copy.py` prints line 45 (the comment on background
  upkeep after "the one commit"), line 50 (`commit.gpgsign=false`) and line 216 (the built
  repository's `commit`). None of them says the copy is made at a commit the checkout is on.
- **Done-when 4**, in a throwaway clone of the branch with this run's edits laid over it, from
  `products/tracker18/.behave`: `uv run --locked behave` exited 0, with 11 features, 17 scenarios
  and 92 steps passed, the tracker17 scenario included. The README scenarios in that run built their
  copy from the clone's files on disk, this run's uncommitted edits included.
- **QC-62:** `ruff format --check .` (198 files already formatted) and `ruff check .` (all checks
  passed), from `products/tracker18`, after the fix.

## Left for others

- NFDR § 9's sentence "The scenario still clones the commit." is now false. It is the Principal
  Architect's to drop, as the request says.
- QC-62 is listed as checked by the suite, but the suite runs no Ruff (§ *The finding*). It is the
  PM's to route.
