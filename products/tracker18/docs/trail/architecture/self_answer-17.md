# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `adr/` and `nfdr.md` (both items land in `nfdr.md` § 9)
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** None. Both answers rest on files in this repository and on the pinned
  core's `testing_doctrine.md`, all read on 2026-11-19. No answer rests on a source outside them.

## Items worked

### 3.1 — § 9 still says the fresh-clone test clones the checkout's commit, and it no longer does

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM's four corrections are right, and I checked each one against the test file. The
  item is a correction to statements that are now false, not a widening, so § *A widening item
  waits until it occurs* does not apply. The edit lands in `nfdr.md` § 9 and binds nothing but this
  record, so it is this seat's to answer. The item carries a proposed rewrite, so I weighed it as a
  draft.
  - `_clone` (`tests/integration/test_fresh_clone.py` lines 185–211) runs `git -C <product>
    ls-files -z`. It copies each listed file that is on disk to `products/tracker18/` inside a
    `built/` folder in the run's scratch, makes that folder a repository, commits it and clones it.
    The file holds no `rev-parse` and no `HEAD` read. So § 9's "It clones the commit the checkout is
    on" (point 1), its "three things of the machine" (point 2) and its "reads `HEAD` while it runs"
    (point 4) are false now.
  - `_data_state` still reads `data/` before and after the main test (lines 459–467, 523, 536). So
    point 3 is right that the two reads did not leave together, and "the test reads neither" holds
    only once the `data/` read goes too.
  - The change is on `main`: the code-integrity pass `7833dba` is an ancestor of it.

  **Additions.** Check 4 found four cases the draft does not state:
  - (a) The **empty** case of the listing. `git ls-files` with no option lists the index only. A
    file new on disk that was never staged is not in it, so the copy skips it. "A run checks the
    edit in hand" holds for tracked files that were edited or deleted. It does not hold for a new
    file until it is staged. The bullet should say so, or a reader will take an unstaged new file
    for one the test checks.
  - (b) The bullet's choice between "a listing less the missing files" and "a walk that skips what
    `.gitignore` ignores" is no longer open. The delivery tier took the first. The fold should
    record which was taken, and "the test is to build" becomes "builds".
  - (c) The **absent** case. `_clone` runs `ls-files` with `check=True`. With no `git`, or in a copy
    with no repository (one unpacked from `git archive`, say), the run still fails and does not
    skip. The bullet's three fail-not-skip clauses therefore stand as written.
  - (d) The **stale** case. The `data/` read is still turned down
    (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2, RN-17). It stays in the test
    until the delivery tier takes it out. "No commit-time check catches it" holds for that read
    alone, and the clause about `HEAD` goes.

  I came close to the plain verdict *confirmed*. Addition (a) tipped it: without (a), the rewritten
  bullet would overclaim what "the edit in hand" covers. This answer and 3.2 were decided together.
  Neither says the rule binds the pytest test alone.

### 3.2 — § 9 turns down the history read for the pytest test only; the Behave README copy still reads it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** **The rule covers the Behave scenarios too.** The Behave README scenarios' copy is held
  to the same rule as the pytest copy: it is built from the files on disk, not cloned from the
  checkout's commit.
  - **Whose call.** The item asks a question and leans neither way, so I answered it from scratch.
    It cites an occurrence: `.behave/features/readme_copy.py` lines 158–164 run
    `rev-parse --show-toplevel` and `rev-parse HEAD`, then clone and check out that commit. So
    *not until it occurs* does not apply. The edit lands in `nfdr.md` § 9, and making it applies a
    rule that already exists. That makes it this seat's, on the same ground RN-16 and RN-17
    record: removing a forbidden read applies the rule and needs no one's permission. Keeping the
    read would be an exception to core doctrine, and only the owner grants one of those
    (`<CORE>/roles/CROSS_ROLE.md` § 3). Nothing asks for that exception, and I found no reason the
    scenario needs the commit.
  - **The rule.** `testing_doctrine.md` § *A test reads nothing of the machine it runs on* says it
    "holds on every layer" and lists "a commit of the repository's history" among the forbidden
    reads. Its one exception covers the end-to-end layer's installed browsers, not layer 7, and
    not history. So § 9 turning the read down for one file only is a gap in the record. It is not a
    distinction the record draws on purpose.
  - **How the copy differs.** Checked against `.behave/features/`, the Behave copy cannot simply
    take the pytest copy's shape. `the_readme_runs_tracker17_beside_tracker18.feature` types the
    README's last part "at the top of the copy" and opens tracker17 at `127.0.0.1:8017`, so the
    copy has to hold `products/tracker17/` as well. The answer is therefore built from the listing
    of the whole repository that holds the tracker, less the listed files missing on disk, with
    each file kept at its own path. Today's clone already carries those same paths. That set is
    then made a repository in the scenario's scratch folder and cloned into the directory the
    README's `git clone` would make, as `clone_as_the_readme_says` does today. A copy of tracker18's
    files alone would fail the tracker17 scenario for a reason that has nothing to do with the
    README.
  - **Check 4.**
    - **Empty:** a file never staged is not copied, as in 3.1 (a).
    - **Same copy at seal:** on a checkout with nothing uncommitted, such as a sealed change's,
      the commit and the files on disk agree, so the two copies hold the same files. They differ
      only when the checkout holds edits, and then the new copy checks the edit in hand.
    - **Absent:** with no `git` or no repository, the copy cannot be built and the scenario
      fails, as it does today.
    - **Stale:** until `readme_copy.py` changes, § 9 should say the scenario still clones the
      commit. The change is the delivery tier's, and layer 7 is QA's (§ 9, *Layers 6 and 7 are
      QA-owned*).
  - **No guard catches this read.** `<CORE>/tools/check_test_isolation.py` reads only files that
    match its `TEST_FILE` pattern (`tests/` or `test/` directories, `test_*` names, `*_test.*`
    names), and `.behave/features/readme_copy.py` matches none of them. The read was also never a
    commit hash written into a file. § 9 should say this so no reader takes the hook for a guard,
    as RN-16 did for the pytest test.
  - **No § 10 row.** No entry is verified by the scenarios (§ 10's preamble).

  **What would have tipped it.** I came close to leaving this for the owner. I would have, if the
  scenario had needed something only a commit holds, such as a file's history or a tag. Nothing in
  `.behave/features/` reads one. This answer and 3.1 were decided together: the rule binds every
  copy the product's checks make, and only what each copy must hold differs.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
