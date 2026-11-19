# Tech Lead instruction — build-the-repository: the fresh-clone test builds the repository it clones

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — packet README.md opened; JavaScript — step 1, `project.md` `Languages:` — packet README.md opened, no JavaScript file in the blast radius
**Product root:** `products/tracker18` — every path below is relative to it.
**Scope:** `tests/integration/test_fresh_clone.py` only. `_clone` builds a Git repository from the product's files as they stand on disk and clones that, instead of cloning the checkout's latest commit. The README, the NFDR and the product's code are not edited, and the data read (`_data_state` and the before-and-after comparison of `data/`) stays.

---

## Project layout

```
products/tracker18/
  tests/
    integration/
      test_fresh_clone.py        ← modified (the only file this change touches)
```

No new directory, no new module, no `__init__.py`. Everything below is edited inside the one file.

No part in `docs/SDD.md` § 3 owns test-harness code: the parts table places the product's code, and `tests/` sits in the product root's frame with no part's `Owns` covering it. Placement follows `change_design.md` §2: the logic stays in `tests/integration/test_fresh_clone.py`, where the test already lives.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task cut:** the design has no sub-jobs (one module, one delta, its Architect Review Notes item (d)). The plan cuts the one file's work into four tasks along its seams so each is independently testable: the stand-in helper and the hand-over (Task 1), the two guards (Task 2), the red cases with the `_clone` rewrite (Task 3), and the docstring and closing checks (Task 4).
- **Reordered — guards before the rewrite:** the design lists the guards after the red cases. The two guards (CP-456, CP-460) are green against the opening `_clone`, so Task 2 lands them first and they then hold the rewrite in Task 3 to those two rules. Placing them after the rewrite would leave the rewrite unguarded while it is made.
- **Ordering property carried:** `change_design.md` §2 requires the stand-in runs to hand over the tracker directory no later than `_clone` reads `source` as the product directory. Task 1 is the hand-over and Task 3 is the rewrite, and Task 3 lists Task 1 as a dependency because it uses the helper Task 1 builds.
- **Already-green shape for the guards:** Task 2's behaviours are real and must be asserted, but the opening `_clone` already satisfies both (an untracked ignored file is not in a clone of a commit, and the opening `_clone` writes nothing in the source repository). The plan writes the task in the already-green shape with its `Reason:` line, and does not route it test-first, because a red commit for it cannot honestly be made (`development-plan` § *Implement section rules*).
- **No-test shape for Task 1:** the helper and the hand-over are test support, and the twelve function checks plus the seven stand-in cases already assert everything they touch, with their assertions unchanged (CP-467). The plan marks the task `No spec tests`, and its gate is the whole file staying green. Inventing a test for the helper would fabricate behaviours.
- **Review-verified shape for Task 4:** the greps (CP-459, CP-462), the docstring reading (CP-468) and "only this file changed" are checks no suite test should hold. "Only this file changed" is true only while this change is built, so it is checked against the branch's merge base (`development-plan` § *A check that holds only for this change is never a suite test*) and never pinned to a commit.
- **`_git_output` is removed:** the design says it goes "if nothing else calls it". `git grep` over `tests/` and `.behave/` finds its only callers at the two `rev-parse` lines in `_clone`, so Task 3 removes it. It would be dead code, and it holds one of the two `rev-parse` strings the CP-459 grep must not find.
- **Word "skip" is barred from the file:** CP-462's grep, `grep -n -i "skip"`, prints nothing today and must still print nothing. The design's §4 hint speaks of a missing path being "skipped". A comment, name or string carrying that word in the file would fail CP-462. Task 3 carries it as a property to hold, and Task 4 checks it.
- **Packet line set aside by a record, kept as the design has it:** the Python packet's `conventions.md` § Constructs line "A module is given its collaborators; it constructs none" binds a unit, and `_clone` and the new cases reach `git` and the filesystem directly. `docs/nfdr.md` § 9, the bullet "The fresh-clone test uses the machine's own tools", records the owner's ruling (RN-18) that this is a layer-2 test that keeps the real tools and that mocking `git` is not the answer. Only an Accepted ADR, the NFDR or the FDR sets a packet line aside, and the NFDR does here, so the design's form is kept and no port or fake module is added.
- **Hints carried as the architect wrote them:** both `_clone` hints and the new-cases hint of `change_design.md` §4 are carried into Task 3 and Task 2 unchanged in substance. Nothing was dropped.
- **Gate command checked:** the card's `Test command:` was run once with `--collect-only` in the change worktree and collected 3475 tests, so it runs the suite. The spec's claims ran the file `tests/integration/test_fresh_clone.py` through the same invocation, a subset of it. No divergence, and every gate below names the card's command.

## Corrections owed while there

- Owed outside this change's reach: `docs/nfdr.md` § 9, the bullet *The fresh-clone test uses the machine's own tools* — the sentence "It clones the commit the checkout is on, not the working tree, so a run before a commit checks the last commit's README and code, not the edit in hand." goes false → it should say the test builds a repository in a folder of its run's own, from the product's files on disk (the index's listing, less the listed files missing on disk), with the product at `products/tracker18/`, and clones that, so a run checks the edit in hand.
- Owed outside this change's reach: `docs/nfdr.md` § 9, the same bullet — "The test reads three things of the machine: a commit of the repository's history; the system's own tools …; and the saved tasks under `data/`" goes false → two things: the system's own tools, and the saved tasks under `data/` until the next station drops that read.
- Owed outside this change's reach: `docs/nfdr.md` § 9, the same bullet — "Until the test changes, both reads are still in it, and what this bullet says above of cloning the commit holds. When it changes, this bullet says the test reads neither …" goes false, because it assumes the two reads leave in one change and this change removes only the history read → the history read is gone, and the `data/` read stays until its own change, after which the bullet says the test reads neither.
- Owed outside this change's reach: `docs/nfdr.md` § 9, the same bullet — "No commit-time check catches either read: … this test reads `HEAD` while it runs." goes false for the history read → the test reads no `HEAD`, and the sentence holds only for the `data/` read until that read goes.
- Owed outside this change's reach: `.behave/features/readme_copy.py` — the Behave scenario's README copy is also "a `git clone` of the repository that holds the tracker's" commit, so it still checks the last commit and not the edit in hand → it builds its copy from the files on disk, as this change does for the pytest test. The request scopes this change to the pytest test, and the design carries the item for the PM.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files | grep -E '(^|/)(\\.github|\\.gitlab-ci\\.yml|\\.circleci|azure-pipelines\\.yml|Jenkinsfile|\\.travis\\.yml|bitbucket-pipelines\\.yml|\\.buildkite|\\.drone\\.yml)' printed nothing (exit 1) in the change worktree"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

### Task 1: The stand-in helper and the hand-over (`tests/integration/test_fresh_clone.py`)

**Dependencies:** None

**What to build:** a new helper `_stand_in_repository(tmp_path, files)` that builds a committed stand-in Git repository from named files under `products/tracker18/`, plus files outside the product where a case asks for them, and the change to `_stand_in_run` so it hands `run_fresh_clone` the stand-in tracker directory (`_stand_in_source(...) / "products" / "tracker18"`) in place of the stand-in root. `_stand_in_source` keeps its signature, its return value (the stand-in root) and its docstring, and may delegate to the new helper. `_clone` is not touched in this task: the opening `_clone` resolves any path inside a repository to its top level, so every existing case stays green with the tracker directory handed over, and that is the point of doing this first.

The helper takes the stand-in's file contents by relative path, so Tasks 2 and 3 can ask for a committed `main.py`, a committed `gone.py`, a committed `.gitignore`, and a file outside the product, without repeating the build. It uses `GIT_QUIETLY` and `STAND_IN_IDENTITY` as `_stand_in_source` does today.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run, from the change worktree's root, the card's command:
`uv run --locked --project products/tracker18 pytest products/tracker18/tests/`

Pass criteria: exit 0; the twelve function checks, the README case and the seven stand-in cases of `tests/integration/test_fresh_clone.py` pass with their assertions unchanged; no new failures elsewhere. For the loop, the file alone is `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_fresh_clone.py -q -p no:cacheprovider`.

### Task 2: The two guards (`tests/integration/test_fresh_clone.py`)

**Dependencies:** Task 1 (it uses `_stand_in_repository`)

**What to build:** two layer-2 guard cases in the file, each calling `_clone` directly, because `run_fresh_clone` removes the clone before it returns and the clone's contents are only visible at `_clone`. Each hands `_clone` the stand-in tracker directory, a scratch folder the case makes under `tmp_path` (`_clone` needs one that exists, as `run_fresh_clone`'s `mkdtemp` gives it) and `CLONE_DIRECTORY`, then reads the returned clone. These two are green against the opening `_clone` and must stay green after Task 3.

#### Behaviours to verify (developer adds tests to `tests/integration/test_fresh_clone.py`)

- `test_an_ignored_file_on_disk_is_absent_from_the_clone` — layer 2 Integration — fakes: none, real `git` and the real filesystem under `tmp_path` — the stand-in product's committed `.gitignore` holds `data/`, and `products/tracker18/data/saved.json` is on disk and untracked; the clone holds no `products/tracker18/data` (CP-456, CP-466).
- `test_a_clone_changes_nothing_in_the_repository_that_holds_the_product` — layer 2 Integration — fakes: none, real `git` and the real filesystem under `tmp_path` — on a dirty stand-in (an unstaged edit, an unstaged deletion and an ignored file on disk), the stand-in repository's `git status --porcelain`, `git ls-files --stage` and `git show-ref` output is the same after `_clone` as before (CP-460). It may share its arrangement with the case above.

#### Implement

Tests cannot go red.

Reason: the opening `_clone` already satisfies both. A clone of a commit holds no untracked file, so the ignored `data/` is absent today, and the opening `_clone` writes nothing into the repository that holds the product. The design marks both "green at opening and after" (`change_design.md` §5). They are written first so they guard Task 3's rewrite.

#### Verification gate

Run, from the change worktree's root, the card's command:
`uv run --locked --project products/tracker18 pytest products/tracker18/tests/`

Pass criteria: exit 0; both new cases pass, and no case of the file fails; no new failures elsewhere. Neither new case skips (CP-462).

### Task 3: The red cases and the `_clone` rewrite (`tests/integration/test_fresh_clone.py`)

**Dependencies:** Task 1 (it uses `_stand_in_repository`)

**What to build:** the three new cases that are red against the opening `_clone`, and the rewrite of `_clone(source, scratch, clone_name) -> Path` that turns them green. The signature is unchanged. What `source` names changes: it is the **product directory**, the folder whose files go to `products/tracker18/` in the built repository. The new `_clone` lists the product's files from the index of the repository that holds it, copies each listed file that exists on disk into a folder of the run's own inside `scratch` at `products/tracker18/<path>`, makes that folder a Git repository with one commit of everything copied, and clones it to `scratch / clone_name`. It reads no commit and writes nothing into the repository that holds the product. `_git_output` goes, because nothing else calls it. `_clone`'s docstring is rewritten to say what it now does and names no commit.

Two cases of the three are parametrized, so five test ids result.

#### Behaviours to verify (developer adds tests to `tests/integration/test_fresh_clone.py`)

- `test_a_tracked_file_edited_on_disk_is_in_the_clone_as_it_is_on_disk` — layer 2 Integration — fakes: none, real `git` and the real filesystem under `tmp_path` — parametrized over *not staged* and *staged, not committed*; a stand-in with `products/tracker18/main.py` committed as `committed` and rewritten on disk as `edited on disk`; the clone's `products/tracker18/main.py` reads `edited on disk` (CP-454, CP-465 case 1).
- `test_a_tracked_file_deleted_on_disk_is_absent_from_the_clone` — layer 2 Integration — fakes: none, real `git` and the real filesystem under `tmp_path` — parametrized over *not staged* and *staged* (`git rm --cached` or `git rm`); a stand-in with `products/tracker18/gone.py` committed and then deleted on disk; `products/tracker18/gone.py` is absent from the clone (CP-455, CP-465 case 2).
- `test_the_clone_holds_only_the_product_and_its_own_git_folder` — layer 2 Integration — fakes: none, real `git` and the real filesystem under `tmp_path` — the stand-in repository also commits a file outside `products/tracker18/` (for example `outside.txt` at its root); the clone's top level holds exactly `.git` and `products`, and `products` holds exactly `tracker18` (CP-458).

#### Held by review (omit when every rule of this task reaches a test)

- CP-459 — no test asserts that `_clone` reads no history. It is held by `grep -n "rev-parse" tests/integration/test_fresh_clone.py`, run from the product root, which prints nothing at the close (Task 4's gate).
- CP-462 — no case skips and the file holds no skip of any kind. The file must hold no occurrence of the word "skip" in any case, in a comment, a name or a string, because `grep -n -i "skip" tests/integration/test_fresh_clone.py` prints nothing today and must still print nothing (Task 4's gate). A listed path that is missing on disk is "left out", never described with that word.
- CP-457 — an untracked file the product's `.gitignore` does not ignore. The spec fixes no outcome, so no case could fail on a wrong answer, and none is written. Under this design those files are absent.
- The clone keeps the product's executable bit and links as they are on disk — no test reads either, so reading the diff holds it.

#### Implement

Infer from failing tests.

# Hint: the listing is `git ls-files -z` run with `-C` set to `source`, read as NUL-separated paths. They are relative to `source`, so they map straight onto `products/tracker18/<path>`. The index carries the ignore rule and the staged/unstaged split without code: an ignored untracked file is not in it, a staged deletion is not in it, and an unstaged deletion is, so it is left out by a check that the path exists on disk, made without following links. A plain folder in no Git repository makes `ls-files` exit 128, and that is what keeps CP-461: the run raises `CalledProcessError` from inside `run_fresh_clone`'s `try`, whose `finally` removes the scratch, so no separate "is this a repository" check is needed. Use `ls-files` and never `git status`, because `ls-files` reads the index without writing it, which keeps CP-460.

# Hint: put the built repository inside `scratch` at a fixed name of its own beside `home` and `bin`, so the existing `shutil.rmtree(scratch)` in `run_fresh_clone`'s `finally` removes it with everything else (CP-464); the address check has already run by then (CP-463). A clone name equal to the fixed name makes `git clone` refuse a non-empty target, so a collision fails loudly. Copy with `shutil.copy2` and `follow_symlinks=False` after making the parent folders, so bytes, the executable bit and links come across as they are on disk. Run every `git` call the build makes, `init`, `add`, `commit` and `clone`, through `GIT_QUIETLY`, because they run under the test process's environment and read the operator's global config, hooks and signing. Stage with `add --force --all`, so the copied `.gitignore` or a global excludes file cannot drop a file the copy already chose. The one commit carries an identity of the build's own given with `-c`, in the `STAND_IN_IDENTITY` form, since `commit` fails with none on a machine with no global one. Clone with `git clone --quiet <built> <scratch/clone_name>`; the clone checks out the built repository's one commit, so `--no-checkout` and the second `checkout` go.

# Hint: the new cases call `_clone` directly, with the stand-in tracker directory, a scratch folder the case makes under `tmp_path` and `CLONE_DIRECTORY`. The opening `_clone` takes the same arguments, so each red case fails on what the clone holds and not on a call error.

#### Verification gate

Run, from the change worktree's root, the card's command:
`uv run --locked --project products/tracker18 pytest products/tracker18/tests/`

Pass criteria: exit 0; the five new test ids pass, Task 2's two guards still pass, and the twelve function checks, the README case and the seven stand-in cases pass with their assertions unchanged (CP-467); no new failures elsewhere.

### Task 4: The docstrings and the closing checks (`tests/integration/test_fresh_clone.py`)

**Dependencies:** Task 3 (its checks read the file Task 3 leaves)

**What to build:** correct the module docstring's first line, which says the README's commands are typed "in a fresh clone of the repository", so it states what the clone now is. Then check, against the finished file, the rules no suite test holds. Every docstring this change makes false is corrected here or in Task 3 (`_clone`'s), and a docstring this change leaves true is left as it is (CP-468). The docstrings of `run_fresh_clone`, `FreshCloneRun` and `_stand_in_source` stay true and stay as they are.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `tests/integration/test_fresh_clone.py` module docstring, first line — no longer says the commands are typed in a fresh clone of "the repository"; it says the clone is of a repository built from the product's files — the criterion is reading the line against what `_clone` now builds (CP-468).
- `tests/integration/test_fresh_clone.py` `_clone` docstring — names no commit and says what the function builds and clones — the criterion is reading it for the word "commit" and for what the body does (CP-468).
- `tests/integration/test_fresh_clone.py` — no docstring this change left true was rewritten — the criterion is that the diff touches only the module docstring's first line and `_clone`'s docstring among the docstrings (CP-468).
- `tests/integration/test_fresh_clone.py` holds no `rev-parse` — the criterion is that `grep -n "rev-parse" tests/integration/test_fresh_clone.py`, run from the product root, prints nothing (CP-459).
- `tests/integration/test_fresh_clone.py` holds no skip — the criterion is that `grep -n -i "skip" tests/integration/test_fresh_clone.py`, run from the product root, prints nothing (CP-462).
- Only the one file changed — the criterion is that `git diff --name-only "$(git merge-base main HEAD)" -- products/` run in the change worktree prints exactly `products/tracker18/tests/integration/test_fresh_clone.py`, and `git status --short -- products/` shows no untracked file (Scope; Out of Scope of the spec: the README, the NFDR, the product's code and `_data_state` are not edited).
- `_data_state` and the README case's before-and-after comparison of `data/` — unchanged — the criterion is that the diff holds no change to either (the next station's, `drop-the-data-read`).

#### Implement

Verified by review — no test.

#### Verification gate

Run, from the change worktree's root, the card's command:
`uv run --locked --project products/tracker18 pytest products/tracker18/tests/`

Pass criteria: every criterion above is met on reading the diff and the two greps; the full suite exits 0 (CP-469) with no new failures.
