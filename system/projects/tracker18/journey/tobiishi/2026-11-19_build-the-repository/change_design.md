# Change Design — the fresh-clone test builds the repository it clones

**Date:** 2026-11-19
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** no
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, no JavaScript file in the blast radius

---

## 1. Change Summary

`_clone` in `tests/integration/test_fresh_clone.py` (under the product root `project.md`
`Product path:` names) stops cloning the commit the product's checkout is on. It builds a Git
repository inside the run's scratch from the product's files as they stand on disk, with the
product at `products/tracker18/`, and clones that repository. The file list comes from the index of
the repository that holds the product, `git ls-files`, run in the product directory; a listed path
missing on disk is skipped. So an edit not yet committed is what the clone holds, a deleted file is
absent, and an ignored file such as `data/` is absent because it was never in the index. `source`
now names the product directory in every run, so the stand-in runs hand `run_fresh_clone` the
stand-in repository's `products/tracker18/` and not its root. Only this one test file changes. The
README, the NFDR and the product's code are not edited, and the data read (`_data_state` and the
before-and-after comparison of `data/`) stays as it is.

---

## 2. Blast Radius

The change adds test-harness logic only. No part in `docs/SDD.md` § 3 owns it: the parts table
places the product's code, and `tests/` sits in the product root's frame (§ 3, *The units*) with
no part's `Owns` covering it. That is logged as kind (e) under *Architect Review Notes*.

| Module | Status | What changes |
|---|---|---|
| `tests/integration/test_fresh_clone.py` | Modified | `_clone(source, scratch, clone_name) -> Path` keeps its signature. What `source` names changes: it is the **product directory**, the folder whose files go to `products/tracker18/` in the built repository. Before, it was any path inside the repository that holds the product. The new body lists the product's files from the index (`git ls-files` in `source`), copies each listed file that exists on disk into a folder inside `scratch` at `products/tracker18/<path>`, makes that folder a Git repository with one commit of everything copied, and clones it to `scratch / clone_name`. It reads no commit, and it writes nothing into the repository that holds the product. `_git_output` goes if nothing else calls it. `_stand_in_run` hands `run_fresh_clone` the stand-in tracker directory (`_stand_in_source(...) / "products" / "tracker18"`) in place of the stand-in root. A new helper, `_stand_in_repository(tmp_path, files)`, builds a committed stand-in repository from named files under `products/tracker18/`, plus files outside the product where a case asks for them. `_stand_in_source` keeps its signature, its return value (the stand-in root) and its docstring, and may delegate to the new helper. New cases are listed in §5. Docstrings this change makes false are corrected: the module docstring's first line ("a fresh clone of the repository"), and `_clone`'s, which then names no commit. |
| `domain/`, `application/`, `persistence/`, `web/` (`web/surface/` included), `main.py`, `errors.py` | Unchanged | — |
| every other module under `tests/` | Unchanged | — No module imports from `test_fresh_clone.py` (searched under `tests/` and `.behave/`), so the signatures it keeps and the `source` meaning it changes reach no other file. |

**No transitive blast radius.** `test_fresh_clone.py` imports `test_start` and `main` and is
imported by nothing. `docs/nfdr.md` § 1.2's graph is about the product's parts, and this change
alters none of their surfaces.

**One ordering property inside the file.** The stand-in runs can hand over the tracker directory
before `_clone` is rewritten. The opening `_clone` resolves any path inside a repository to its top
level, so the existing cases stay green either way round. The reverse order is not green: a new
`_clone` handed the stand-in root would put the stand-in's `products/tracker18/` at
`products/tracker18/products/tracker18/`, and every stand-in run would fail. So the stand-in runs
hand over the tracker directory **no later than** `_clone` starts reading `source` as the product
directory.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| `_clone` — list the product's files | The listing is `git ls-files -z` with `-C` set to `source`, read as NUL-separated paths. They are relative to `source`, since `ls-files` prints paths relative to its working directory unless asked for `--full-name`, so they map straight onto `products/tracker18/<path>`. The index makes the ignore rule and the staged/unstaged split come out without code. An ignored untracked file is not in the index. A staged deletion is not either. An unstaged deletion is, so it is skipped by a check that the path exists on disk (a file or a link, checked without following the link). A plain folder in no Git repository makes `ls-files` exit 128, which is what keeps CP-461: the run raises `CalledProcessError` from inside `run_fresh_clone`'s `try`, and its `finally` removes the scratch. No separate "is this a repository" check is needed. Use `ls-files` and never `git status`: `ls-files` reads the index without writing it, which keeps CP-460. |
| `_clone` — build and clone | Put the built repository inside `scratch`, at a fixed name of its own beside `home` and `bin` (for example `built`), so the existing `shutil.rmtree(scratch)` in `run_fresh_clone`'s `finally` removes it with everything else (CP-464). The address check has already run by then (CP-463). A clone name equal to the fixed name makes `git clone` refuse a non-empty target, so a collision fails loudly and cannot pass by mistake. Copy with `shutil.copy2(..., follow_symlinks=False)` after making the parent folders, so bytes, the executable bit and links come across as they are on disk. Run every `git` call the build makes, `init`, `add`, `commit` and `clone`, through `GIT_QUIETLY`, because they run under the test process's environment and read the operator's global config, hooks and signing included. Stage with `add --force --all`: the copied `.gitignore`, or a global excludes file, must not drop a file the copy already chose. The one commit carries an identity of the build's own given with `-c` (the `STAND_IN_IDENTITY` form). With no identity, `commit` fails on a machine that has no global one. Clone with `git clone --quiet <built> <scratch/clone_name>`. The clone checks out the built repository's one commit, so `--no-checkout` and the second checkout go. |
| `_stand_in_run` / `_stand_in_repository` / `_stand_in_source` | None |
| Docstrings (module, `_clone`) | None |
| New cases (§5) | The clone's contents can only be seen at `_clone`, because `run_fresh_clone` removes the clone before it returns. So each new case calls `_clone` directly. It hands it the stand-in tracker directory, a scratch folder the case makes under `tmp_path` (`_clone` needs one that exists, as `run_fresh_clone`'s `mkdtemp` gives it), and `CLONE_DIRECTORY`, then reads the returned clone. The opening `_clone` takes the same arguments, so each red case fails on what the clone holds, not on a call error. |

---

## 5. Test Additions

All new cases go in `tests/integration/test_fresh_clone.py`. They are layer 2 and use the real
`git` and the real filesystem under `tmp_path`, which NFDR § 9 allows for this test (RN-18). None
of them skips (CP-462).

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| `_clone` | `tests/integration/test_fresh_clone.py` | 2 — Integration | none — real `git`, a stand-in repository under `tmp_path` | **New, red at opening (CP-454, CP-465 case 1):** a stand-in with `products/tracker18/main.py` committed as `committed`, rewritten on disk as `edited on disk`. Parametrized over *not staged* and *staged, not committed*. The clone's `products/tracker18/main.py` reads `edited on disk`. Covers Examples 1 and 2. |
| `_clone` | same | 2 — Integration | none — as above | **New, red at opening (CP-455, CP-465 case 2):** a stand-in with `products/tracker18/gone.py` committed, then deleted on disk. Parametrized over *not staged* and *staged* (`git rm --cached` or `git rm`), the second being the rule's "whether or not the deletion is staged". `products/tracker18/gone.py` is absent from the clone. Covers Example 3. |
| `_clone` | same | 2 — Integration | none — as above | **New guard, green at opening and after (CP-456, CP-466):** the stand-in product's committed `.gitignore` holds `data/`, and `products/tracker18/data/saved.json` is on disk and untracked. `products/tracker18/data` is absent from the clone. Covers Example 4. |
| `_clone` | same | 2 — Integration | none — as above | **New, red at opening (CP-458):** the stand-in repository also commits a file outside `products/tracker18/` (for example `outside.txt` at its root). The clone's top level holds exactly `.git` and `products`, and `products` holds exactly `tracker18`. Covers the "nothing else besides `.git`" half of Example 7 at a stand-in, since the README case asserts only findings. |
| `_clone` | same | 2 — Integration | none — as above | **New guard, green at opening and after (CP-460):** on a dirty stand-in (an unstaged edit, an unstaged deletion, an ignored file on disk), the stand-in repository's `git status --porcelain`, `git ls-files --stage` and `git show-ref` output is the same after `_clone` as before. Covers Example 9. It may share its arrangement with the rows above. |
| `_stand_in_run` | same | 2 — Integration | none | **Modify nothing in the assertions (CP-467).** The four stand-in cases built on `_stand_in_run` (the tracker that ends after its line, the run that prints nothing, the wrong first line, the tracker still running) keep their assertions. They pass because the run now hands over the tracker directory. Their `_nothing_of_the_run_is_left` check (the scratch is gone) now also covers the built repository, which lives inside the scratch (CP-464, Example 12). |
| `_clone` | same | 2 — Integration | none | **Unchanged, keeps proving CP-461 (Example 10):** `test_a_run_whose_clone_fails_leaves_no_scratch_behind` hands a plain folder under `GIT_CEILING_DIRECTORIES`. `ls-files` now fails there, and the case's "raises or returns a finding" and empty-scratches assertions hold as written. |
| `run_fresh_clone` | same | 2 — Integration | none | **Unchanged, keeps proving CP-463 (Example 11):** `test_a_run_with_something_at_the_address_runs_nothing`. The address check still comes before `mkdtemp` and the build, so its empty-scratches assertion still holds. |
| `run_fresh_clone` | same | 2 — Integration | none | **Unchanged, keeps proving CP-452, CP-453, CP-456 for the real product, CP-467 (Examples 5 and 7):** the README case with `source=PRODUCT_ROOT`. Its first-line check proves the product sits at `products/tracker18/` inside the clone. Its first-run page check proves `data/` did not travel. `__pycache__/` is the same ignore class as `data/`, which row 3 proves. |

**Rules and checks with no test row, each covered elsewhere:**

- CP-457 (untracked, not ignored) has no row. The spec fixes no outcome for it, so no case could
  fail on a wrong answer. Under this design those files are absent.
- CP-459 is covered by `grep -n "rev-parse" tests/integration/test_fresh_clone.py`, which prints
  nothing at the close (Example 8). CP-462 is covered by `grep -n -i "skip"` on the same file, which
  prints nothing (Example 13). CP-468 is covered by reading the two docstrings (Example 14). CP-469
  is covered by the card's `Test command:` exiting 0 (Example 15).
- A source repository with no commit is out of scope by the spec. This design needs none, because
  the index is read and not `HEAD`.

**What the change stops proving.** No assertion is removed. The opening `_clone` proved, by its
own construction and by no assertion, that the clone was the checkout's commit. That clause is gone
by intent (CP-452). No test row asserted it.

---

## Testing the change from outside the code

- The fresh-clone test now builds the repository it clones from the files on disk — reached through
  the browser way in that NFDR § 9 records (`**Behave way in:** browser`): **no scenario reaches
  it.** The behaviour belongs to the product's pytest harness, and no page the tracker serves shows
  any of it. QA's record for this change says the same under *No reach*. The behaviour is proved at
  layer 2 by the cases in §5. The existing scenario that runs the README's fresh-copy path
  (`.behave/features/the_readme_takes_a_fresh_copy_to_the_tracker.feature`) is unaffected, because
  this change edits neither the README nor the tracker.

---

## Records this change makes false

Read: `docs/nfdr.md` (§ 1.2, § 1.3, § 1.4, § 9 and every `verified by:` entry naming
`development-design`), `docs/SDD.md` § 3, `docs/fdr.md`, `docs/adr/` (0001–0007 and the index).
`docs/SDD.md`, `docs/fdr.md` and `docs/adr/` do not mention the fresh-clone test. Every false
sentence is in one bullet, NFDR § 9 *The fresh-clone test uses the machine's own tools*:

- `docs/nfdr.md` § 9, that bullet — "It clones the commit the checkout is on, not the working tree,
  so a run before a commit checks the last commit's README and code, not the edit in hand." goes
  false → it should say the test builds a repository in a folder of its run's own, from the
  product's files on disk (the index's listing, less the listed files missing on disk), with the
  product at `products/tracker18/`, and clones that, so a run checks the edit in hand.
- Same bullet — "The test reads three things of the machine: a commit of the repository's history;
  the system's own tools …; and the saved tasks under `data/`" goes false → two things: the
  system's own tools, and the saved tasks under `data/` until the next station drops that read.
- Same bullet — "Until the test changes, both reads are still in it, and what this bullet says above
  of cloning the commit holds. When it changes, this bullet says the test reads neither …" goes
  false. It assumes the two reads leave in one change, and this change removes only the history
  read → the history read is gone. The `data/` read stays until its own change, after which the
  bullet says the test reads neither.
- Same bullet — "No commit-time check catches either read: … this test reads `HEAD` while it runs."
  goes false for the history read → the test reads no `HEAD`. The sentence holds only for the
  `data/` read until that read goes.

The change spec's *Out of Scope* leaves the rewrite to the Principal Architect, once both of the
seed's stations are reached. These entries are what that rewrite has to cover.

---

## Architect Review Notes

- **(b) The listing is the index's, not a walk.** CP-457 leaves the choice to this stage. The index
  listing (`git ls-files`, less the paths missing on disk) is chosen because three stated contracts
  then hold by construction, not by added code. CP-456: an ignored file is never in the index. CP-455:
  a staged deletion is not listed, and an unstaged one is skipped by the on-disk check. CP-461: a
  folder in no repository makes the listing fail. A walk would have to re-implement `.gitignore`
  matching, or call `git check-ignore`, and would need its own repository check to keep CP-461.
  NFDR § 9 names both as allowed. Result for CP-457's class: an untracked file that is not ignored
  is absent from the clone. A tracked file the `.gitignore` matches is present, and the product
  holds none (the spec's Verified Claims).
- **(b) `source` names the product directory; the stand-in runs change to suit.** The spec hands
  this choice to design. One meaning for every run keeps the README case's `source=PRODUCT_ROOT`
  as it is. `_stand_in_run` hands over the tracker directory, and `_stand_in_source` keeps its
  signature, return value and docstring, so its callers' cases and its own docstring stay true. The
  readings not taken: keeping `source` as "any path in the repository" and finding the product from
  it would need a second way to name the product. Changing `_stand_in_source` to return the tracker
  directory would change a shared helper's contract with no need.
- **(b) The built repository lives inside the scratch.** This realizes CP-464 (nothing the run made
  is left) and CP-463 (nothing is made before the address check) by construction. The existing
  `rmtree(scratch)` in `finally`, and the existing `_scratches_in` and `_nothing_of_the_run_is_left`
  checks, then cover it with no new cleanup path. The clone's deadline now also covers the build.
  For a stand-in that is one small file, and for the README case it is the product's tracked files,
  both well inside their deadlines (the spec's probe built the real product's repository and passed).
- **(b) The built commit's git config.** The spec hands over the identity. The design also locks
  `GIT_QUIETLY` for every build call, an identity given with `-c`, and `add --force --all`. The
  build runs in the test process's environment, so the operator's global hooks, signing,
  excludes file or a missing identity would otherwise change or break the clone.
- **(b) The new cases call `_clone` directly.** `run_fresh_clone` removes the clone before it
  returns, so the clone's contents are only observable at `_clone`. `_clone`'s signature is the
  same at the opening commit and after, which keeps the red cases red for what the clone holds
  (the spec's probe did the same).
- **(b) Cases beyond the request's three.** The request names two red cases and a guard. The spec
  locks CP-454's staged edit, CP-455's staged deletion, CP-458 and CP-460, and each Example needs a
  row. So case 1 and case 2 are parametrized over staged and not staged, and two more cases cover
  CP-458 (red at opening) and CP-460 (a guard). No behaviour outside the spec is added.
- **(d) No sub-jobs; one delta, with an ordering property.** One module is affected. Its seams
  (`_clone`, the stand-in helpers, the new cases) are in one file, so Step 3's cut below module
  level does not apply. The one ordering edge is stated as a property in §2.
- **(e) No part owns the logic.** It is test-harness code in `tests/integration/`. SDD § 3's parts
  own the product's code, and `tests/` sits in the product root's frame with no part's `Owns`
  covering it, so it goes where the test already lives.
- **The packet, and the record that sets a line aside.** The Python packet's *A module is given its
  collaborators; it constructs none* (`conventions.md` § Constructs) binds a unit. `_clone` and the
  new cases reach `git` and the filesystem directly. NFDR § 9, the bullet *The fresh-clone test
  uses the machine's own tools*, records the owner's ruling (RN-18) that this test is layer 2 and
  keeps the real tools, and that mocking `git` is not the answer. That product decision file is what
  sets the line aside for this file. The design follows the packet otherwise: `pathlib` only, as
  the file already does, and no new module.
- **Review sweep: delegated `development-design` reviews.** The NFDR entries that name this stage
  are QC-23's no-rule half, QC-27, QC-39's `.behave` lock check, QC-40, QC-73, QC-74, and the review
  for a new saved field. Each fires on `web/`, `web/surface/`, `motion.js`, `tests/e2e/`'s harness,
  `.behave/`'s manifest or lock, a dependency, or a saved field. This change touches none of them
  and adds no dependency, so none applies. QC-72 still holds: the new code edits no `sys.path`, loads
  no module from a path, and no string in it names the old product as a path segment.
- **For the PM, not this change's (carried from QA's record, note 4).** `.behave/features/readme_copy.py`
  also clones the checkout's commit. The request scopes this change to the pytest test, so it is
  left as it is.
