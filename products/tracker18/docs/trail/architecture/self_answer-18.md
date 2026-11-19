# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `adr/` and `nfdr.md` (the one item lands in `nfdr.md` § 9)
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** None. The answer rests on files in this repository, all read on 2026-11-19.
  It rests on no source outside the repository.

## Items worked

### 3.1 — § 9 still says the fresh-clone test reads the saved tasks under `data/`, and it no longer does

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM's five corrections are right. I checked each one against the test file and found
  nothing else in the constraint set that the change makes false.
  - **Whose call.** The edit lands in `nfdr.md` § 9 and keeps this record true. It commits no one
    to anything. So it is this seat's, and I answered it in the owner's seat. It corrects a
    statement that is now false, which is not widening the document, so § *A widening item waits
    until it occurs* does not apply. The item carries its own rewrite, so I weighed it as a draft.
  - **The test reads no saved tasks.** In `tests/integration/test_fresh_clone.py`, the item's three
    greps print nothing: no `_data_state`, no `PRODUCT_ROOT / "data"`, and no saved-task read. The
    main test (lines 514–531) runs the README's commands and checks the run's findings, what the
    run left behind, and the address. It reads nothing under `data/`. The test's other `data`
    lines build stand-in repositories of its own, or check the tracker's first line. None of them
    reads the operator's folder. The change is on `main`. Its developer commit `76543e59` and its
    code-integrity pass `5e60fdd5` are in `main`'s history, and its station is closed
    (`69250239`).
  - **The checks that replace the comparison exist.** They are at the lines the item gives:
    `test_fresh_clone.py` lines 428 and 444, `tests/integration/test_saved_data.py` line 211, and
    `tests/architecture/test_reach.py` line 195.
  - **So the bullet's own instruction applies.** § 9 lines 545–549 say that once the read is out,
    the bullet says the test reads none of the files under `data/` and drops the sentence. Points 1
    to 4 follow from that. Point 5 is right as well: version 12's line is history and stays, and
    version 13's line says the read is out.

  **Additions.**
  - (a) **The draft misses one sentence.** Lines 539–541 open with "The history read and the
    saved-tasks read are turned down … and neither needs an exception to come out". The draft's
    point 3 fixes the sentence that follows, not this one. With both reads gone, the opening
    should say both reads are out, as one sentence, and the "history read is out" / "saved-tasks
    read is still in it" pair after it goes. The bullet cites the change by what it did. It does
    not cite the item's `Tracked by` seed, because the definition set names nothing under the
    journey (`<CORE>/doctrine/setup/setting_up_a_project.md` § *The definition set never names the
    journey*).
  - (b) **Check 4, the stale case.** The draft drops the instruction that lists what makes the
    comparison redundant. The bullet should keep those four tests as the reason the comparison
    could go, because they are now what fails when a run writes into the operator's saved tasks.
    Without them, a reader of § 9 learns that the guard left and not what replaced it. Name the
    tests by name and not by line number, because line numbers drift.
  - (c) **The append-only part.** RN-15 to RN-18 and RN-21 (lines 883, 903, 912, 947 and
    1022–1028) still say the test reads `data/`, or that its read is turned down. They record earlier versions, so they stay exactly as they are,
    and version 13 gets its own note. A fold that "fixes" them would erase what those versions
    said.
  - **Clauses that go with the sentence.** The "Git ignores that folder (QC-47)" clause leaves
    with the sentence it sits in. QC-47 itself, in § 10's row, is unchanged.
  - **The other check 4 cases.**
    - **Empty:** the clone copies no ignored file
      (`test_an_ignored_file_on_disk_is_absent_from_the_clone`, line 677), so a fresh clone starts
      with no saved data. The page check holds it to the first-run page.
    - **Concurrent:** an operator's tracker left running is still caught by the address check.
      That check does not depend on `data/`.
  - **The neighbouring bullet still holds.** I checked the Behave README copy bullet against
    `.behave/features/readme_copy.py`. `clone_repository` (line 158) still clones the commit, as
    § 9 says, so that bullet owes nothing yet.
  - **Nothing is left open.** The document returns to Settled, § 10 gains no row, and no record
    moves.

  I came close to the plain verdict *confirmed*. Addition (a) tipped it: without it, the rewritten
  bullet would keep a sentence that frames the saved-tasks read as only turned down, not removed.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
