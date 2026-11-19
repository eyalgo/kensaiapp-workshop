# Change Spec — the fresh-clone test builds the repository it clones

**Date:** 2026-11-19
**Category:** nfdr
**Behaviour:** changing
**Request:** Make the fresh-clone test build the repository it clones, from the product's files as they stand on disk, instead of cloning the checkout's latest commit. (The request's full text, verbatim, is the **Request** field of `change_request.md` in this folder: the `_clone` it replaces, the two stand-in cases and the guard case, the grep, docstring and suite bars, and what must not be weakened.)
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## Change Summary

The fresh-clone test (`tests/integration/test_fresh_clone.py`, under the product root that
`project.md` `Product path:` names) clones the checkout's latest commit today, so a run on a dirty
tree checks the last commit's README and code, not the edit in hand. After this change it makes a
folder, puts the product's files into it as they stand on disk at `products/tracker18/`, makes a
Git repository of that folder and clones that repository, so the clone holds the tree in hand and
the test reads no history.

---

## Rules

In these rules, **the product** is the tracker directory a run is handed: for the README case, the
product root `project.md` `Product path:` names; for a stand-in case, the stand-in repository's
`products/tracker18/`. How a run is handed it — what `run_fresh_clone`'s `source` argument names,
and whether `_stand_in_source` or its callers change to suit — is development-design's. **The
clone** is the directory the README's remaining commands run against (today `<scratch>/<clone
name>`). **Tracked** means listed in the index of the Git repository that holds the product.

### What the clone holds

- **CP-452:** The clone is a Git clone of a repository the run builds in a folder of its own, and
  that repository's files are the product's files as they stand on disk when the run starts —
  never a commit of the repository that holds the product (fixed by NFDR § 9, the bullet "The
  fresh-clone test uses the machine's own tools": "The test is to build the repository it clones
  in a folder it makes, from the product's files as they stand beside it").
- **CP-453:** Inside the clone, the product sits at `products/tracker18/`, so the README's second
  command, `cd kensaiapp-workshop/products/tracker18`, and the first-line check (the saved-data
  location ends in `products/tracker18/data`, inside the clone) both find it (NFDR § 9, same bullet:
  "The copy keeps the product at `products/tracker18/` inside the repository it builds").
- **CP-454:** A tracked file whose bytes on disk differ from the latest commit — edited and not
  committed, staged or not — is in the clone, at the same path under `products/tracker18/`, with
  its bytes as they are on disk.
- **CP-455:** A tracked file deleted from disk is absent from the clone, whether or not the deletion
  is staged (NFDR § 9,
  same bullet: "The copy takes only files that are on disk when the test runs").
- **CP-456:** An untracked file the product's own `.gitignore` ignores, present on disk under the
  product, is absent from the clone. For the real product this keeps its `data/` folder, the
  operator's saved tasks, and its `__pycache__/` folders out of the clone.
- **CP-457:** Untracked files that the product's `.gitignore` does not ignore — a new file not yet
  added, or one only another ignore source covers — are a class this spec does not fix. NFDR § 9
  leaves the choice between a copy built from the index's listing (which holds none of them) and a
  walk that skips what `.gitignore` ignores (which holds them) to the delivery tier ("Which of the
  two is the delivery tier's"), so either is a correct clone for this class. The same holds for a
  tracked file the product's `.gitignore` matches; the product holds none today.
- **CP-458:** The clone holds nothing from outside the product other than the clone's own `.git`:
  no file of the repository that holds the product, beyond the product's own files, is in it.

### What the run reads and leaves

- **CP-459:** The run reads no history of the repository that holds the product.
  `grep -n "rev-parse" tests/integration/test_fresh_clone.py`, run from the product root, prints
  nothing; it prints two lines today, `_clone`'s `rev-parse --show-toplevel` and
  `rev-parse HEAD` (lines 188 and 189).
- **CP-460:** The run changes nothing in the repository that holds the product: its working tree's
  files, its index's entries (`git ls-files --stage`) and its refs (`git show-ref`) are the same
  after a run, whatever its outcome, as before it.
- **CP-461:** When the product is in no Git repository — a copy unpacked from `git archive` among
  them — the run fails, by raising or by returning at least one finding, and does not skip; it
  leaves no scratch behind (NFDR § 9, same bullet: "Without `git` or a Git repository … it fails,
  because those are QC-47's carried prerequisite"). The existing case
  `test_a_run_whose_clone_fails_leaves_no_scratch_behind` keeps asserting this.
- **CP-462:** No case in `tests/integration/test_fresh_clone.py`, nor in a test file beside it that
  this change adds, skips: a missing `git`, `/bin/sh` or Git repository fails the case (NFDR § 9,
  same bullet: "The test fails, and does not skip, in three cases").
- **CP-463:** When something already answers at the run's address, the run makes nothing — no
  scratch, no built folder, no repository, no clone — before it returns its finding (NFDR § 9, same
  bullet: "It checks the address before it makes anything"). The existing case
  `test_a_run_with_something_at_the_address_runs_nothing` keeps asserting this, its empty
  scratches directory included.
- **CP-464:** Whatever the run's outcome, nothing it made is left once `run_fresh_clone` returns or
  raises: the built folder and its repository go with the clone and the scratch. The existing
  cases' `_nothing_of_the_run_is_left` and `_scratches_in` checks keep holding, with the built
  folder counted among what the run made.

### The new cases

- **CP-465:** Two new stand-in cases sit in `tests/integration/test_fresh_clone.py` or a test file
  beside it, each red against the test as it stands at this change's opening commit and green
  after it: (1) a tracked file edited on disk and not committed is, in the clone, the edited bytes
  (CP-454); (2) a tracked file deleted on disk and not staged is absent from the clone (CP-455).
- **CP-466:** A guard case sits beside them, green at the opening commit and after: an untracked
  file the stand-in product's `.gitignore` ignores, present on disk, is absent from the clone
  (CP-456).

### What stays

- **CP-467:** The existing cases of `tests/integration/test_fresh_clone.py` keep passing on the new
  clone: the twelve function checks, the README case that calls `run_fresh_clone` with
  `source=PRODUCT_ROOT`, and every stand-in case built on `_stand_in_source` (the tracker that ends
  after its line, the run that prints nothing, the wrong first line, the tracker still running,
  something at the address, the failed clone, the page that never answers). Their assertions are
  unchanged.
- **CP-468:** `_clone`'s docstring names no commit, and every docstring in the file that this change
  makes false is corrected in the same change; a docstring this change leaves true is left as it is.
- **CP-469:** `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` — the
  card's `Test command:` — exits 0 at the change's closing commit.

---

## Examples

| Scenario | Expected behavior |
|---|---|
| Stand-in repository; `products/tracker18/main.py` committed as `committed`, then rewritten on disk as `edited on disk`, not staged (CP-454, CP-465 case 1) | The clone's `products/tracker18/main.py` reads `edited on disk`. Today it reads `committed`. |
| Same edit, but staged and not committed (CP-454) | The clone's file reads `edited on disk`. |
| Stand-in repository; `products/tracker18/gone.py` committed, then deleted on disk, not staged (CP-455, CP-465 case 2) | `products/tracker18/gone.py` is absent from the clone. Today it is present. |
| Stand-in product's `.gitignore` holds `data/`; `data/saved.json` present on disk, untracked (CP-456, CP-466) | `products/tracker18/data/` is absent from the clone, at the opening commit and after. |
| The real product, with its `data/` folder and `__pycache__/` folders on disk (CP-456) | Neither is in the clone; the README case's first-run page check still finds no project. |
| A new untracked file under the product that its `.gitignore` does not ignore (CP-457) | Either present or absent: this spec does not fix it. |
| The real product, README case (CP-452, CP-453, CP-458, CP-467) | The clone holds `products/tracker18/` with the product's files and nothing else besides `.git`; `cd kensaiapp-workshop/products/tracker18` then `python3 main.py` start the tracker, and the run's findings are empty. |
| `grep -n "rev-parse" tests/integration/test_fresh_clone.py` from the product root (CP-459) | Prints nothing. Today it prints lines 188 and 189. |
| `git status --porcelain`, `git ls-files --stage` and `git show-ref` in the repository holding the product, before and after a run of the file (CP-460) | Identical output before and after. |
| The product directory is a plain folder in no Git repository (CP-461) | The run raises or returns a finding; no scratch is left; the case does not skip. |
| Something already listens at the run's port (CP-463) | The run returns the "already answers" finding and the scratches directory stays empty. |
| A stand-in tracker that prints its line and ends (CP-464, CP-467) | The run finds "not still running", and nothing it made is left. |
| `grep -n -i "skip" tests/integration/test_fresh_clone.py` (CP-462) | Prints nothing, as today. |
| `_clone`'s docstring (CP-468) | Names no commit. |
| The card's `Test command:` at the closing commit (CP-469) | Exits 0. |

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| CP-459: the file prints two `rev-parse` lines today | `grep -n "rev-parse" products/tracker18/tests/integration/test_fresh_clone.py` in the change's worktree | lines 188 (`rev-parse --show-toplevel`) and 189 (`rev-parse HEAD`), both in `_clone` |
| CP-467: the existing cases pass on today's clone (the behaviour kept as it is), CP-461's and CP-463's existing cases among them | `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_fresh_clone.py -q -p no:cacheprovider` in the change's worktree, real `git` and `/bin/sh` | base `61905c8`: 21 passed in 95.78 s |
| CP-465: case 1 and case 2 are red against the opening commit's `_clone`; CP-466: the guard is green there | A probe that imports the file's own `_clone`, `GIT_QUIETLY` and `STAND_IN_IDENTITY`, builds a stand-in repository (a committed `main.py` and `gone.py` and a `.gitignore` of `data/`), then edits `main.py`, deletes `gone.py` and writes `data/saved.json`, all unstaged, and clones it with real `git` | base `61905c8`: the clone's `main.py` reads `committed` (case 1 red); `gone.py` is present (case 2 red); `data/` is absent (guard green). The source's status read ` D gone.py`, ` M main.py`. |
| CP-456: the product's `.gitignore` ignores `data/` and `__pycache__/` | `git check-ignore -v products/tracker18/data products/tracker18/__pycache__` | `products/tracker18/.gitignore:26:data/` and `products/tracker18/.gitignore:3:__pycache__/` |
| CP-457: the product holds no tracked file its ignore rules match | `git ls-files -ci --exclude-standard .` from the product root | no output |
| CP-453, CP-458: a repository holding only the product's files at `products/tracker18/` passes the README case | A probe that copies every tracked file of the product into a fresh folder at `products/tracker18/`, commits it with real `git`, and calls the file's own `run_fresh_clone` with the README's block, the real address and the README deadline | base `61905c8`: 213 files copied; the built repository's top level held `.git` and `products` only; findings `[]` |
| CP-462: the file holds no skip | `grep -n "skip" products/tracker18/tests/integration/test_fresh_clone.py` | no output |

---

## Out of Scope

- The data read: `_data_state` and the README case's before-and-after comparison of `data/` stay as
  they are. They are the next station's, `drop-the-data-read`.
- The NFDR is not edited. Its § 9 bullet still says the test "clones the commit the checkout is on"
  and anticipates this change ("Until the test changes, both reads are still in it … When it
  changes, this bullet says the test reads neither …"); rewriting it is the Principal Architect's,
  once both of the seed's stations are reached.
- The README's text and the product's code (everything outside `tests/`) are not edited.
- The test keeps the real `git`, `/bin/sh` and the system's command folders, and
  `commands_environment` is unchanged: the owner ruled them allowed for this layer-2 test (NFDR
  version 9, RN-18). Faking `git` is not part of this change.
- A source repository with no commit at all is not a case this change adds. It is neither required
  to pass nor ruled out.
- Which untracked, non-ignored files the clone holds (CP-457), how the files are listed or walked,
  how the ignore rule is applied, and the identity the built repository's commit carries are
  development-design's.
- The shared core's machine rule and the finding about it are not touched.

---

## Locked Answers (the divergence record — self-review 2026-11-19)

- **Gap 1 — untracked, non-ignored files (b):** left unfixed by domain (CP-457) rather than picked —
  NFDR § 9 hands the choice between the index's listing and a walk to the delivery tier, and the two
  differ on exactly this class, so fixing it here would remove a freedom a record above the change
  grants.
- **Gap 2 — the clone holds only the product (b):** locked in CP-458 — the request says the run
  "copies in the product's files", and a probe showed the README's commands start the tracker from
  a repository holding only the product. It is reversible.
- **Gap 3 — the run leaves the product's repository as it found it (b):** locked in CP-460 — the
  request says the test reads no history and builds from files on disk. A build that staged, added
  or committed in the product's own repository would change the operator's tree, which the request
  does not allow and `<CORE>/roles/CROSS_ROLE.md` § *Every seat* calls a defect. It is the
  conservative pick.
- **Gap 4 — nothing the run made is left, the built folder included (b):** locked in CP-464 — the
  existing cases already require it of the scratch and the clone, and the built folder is something
  new this change makes, so the same rule is extended to it.
- **Gap 5 — the run fails in no Git repository (e):** stated as CP-461 — NFDR § 9 requires it of
  this test, and the new clone is what now decides it. The request is silent on it. A walk that
  needs no repository would otherwise pass a `git archive` copy.
- **Gap 6 — no skip (e):** stated as CP-462 — NFDR § 9 requires that the test fail, never skip,
  where `git`, `/bin/sh` or a Git repository is missing, and the request is silent on it.
- **Gap 7 — the address check comes before the build (e):** stated as CP-463 — NFDR § 9 requires the
  address check "before it makes anything", and the built folder and repository are things the run
  now makes. The request is silent on it.
- **Gap 8 — staged edits (b):** CP-454 covers a tracked file edited and staged as well as edited and
  unstaged — the request says "as they are on disk", which decides both the same way.
