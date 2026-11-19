# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `adr/` and `nfdr.md` (the one open item lands in `nfdr.md` § 9)
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** None. The answer rests only on files in this repository, all read on
  2026-11-19: `nfdr.md` (its header, § 9 and § 10 in full, and every line in it or in `adr/` that
  names `rev-parse`, `readme_copy` or the cloned commit), `.behave/features/readme_copy.py` (its
  docstring and its copy builder, `_repository_root`, `_files_on_disk` and `clone_repository`), its
  history up to commit `0cfa7074` on `main`, and the pinned core's `tools/check_test_isolation.py`
  (its `TEST_FILE` pattern).

## Items worked

### 3.2 — § 9 says the Behave README scenarios still clone the commit, and they no longer do

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM is right that the bullet is now false. The fix it proposes, dropping the sentences
  the bullet said it would drop, is the right one. I add two things it did not name.
  - **Whose call.** The edit lands in `nfdr.md` § 9 and keeps that record true. It commits no
    person, money or risk, so it is this record's to fix, in the owner's seat. The item also carries
    a lean ("the bullet drops the sentences above"), so I weighed it as a draft.
  - **It is a correction, not a widening.** The item asks the record to stop saying something false.
    It does not ask it to state a new case. So § *A widening item waits until it occurs* does not
    apply.
  - **Checked against the code.** `.behave/features/readme_copy.py` holds no `rev-parse` and no
    `HEAD` read. `_repository_root` finds the top of the repository by walking up to the nearest
    `.git`. `_files_on_disk` takes `git ls-files -z` and keeps only the listed paths the disk holds.
    `clone_repository` copies each one to its own path in a scratch folder, makes that folder a
    repository, commits it there and clones it. This is exactly the copy § 9's bullet requires, so
    the rule is met. The change landed on `main` in `45b46cef`, with the code-integrity pass in
    `0cfa7074`. I did not run the Behave suite. The PM's measurement (11 features, 17 scenarios
    passed) stands as theirs, and the claim the record makes rests on the code, which I read.
  - **What drops.** Four sentences, from "**The scenario still clones the commit.**" to "When that
    change lands, this bullet drops this sentence." That includes "Changing `readme_copy.py` is the
    delivery tier's, and layer 7 is QA's". It only said who would make a change that has now been
    made, and the bullet *Layers 6 and 7 are QA-owned* already says layer 7 is QA's.
  - **Addition 1, the tense.** "So the copy is to be built from the files on disk" becomes "So the
    copy is built from the files on disk". Left as it is, the sentence still reads as a pending
    change after the sentence that says so is gone.
  - **Addition 2, what stays.** The rest of the bullet is still true, and I checked each part. The
    copy holds every file of the repository at its own path, which is how it differs from the
    fresh-clone test's copy. With no `git` or no repository the scenario fails: `_repository_root`
    raises when no `.git` is found, and `git ls-files` fails outside a repository. "As it does now"
    is still true after the change. No commit-time check catches a read here, because
    `.behave/features/readme_copy.py` matches none of the parts of `check_test_isolation.py`'s
    `TEST_FILE` pattern (no `tests/`, `test/` or `spec/` folder, no `test_` file name, no
    `_test.`, `.test.` or `.spec.` suffix, no `conftest.py`, no `test_support`). No entry is verified
    by the scenarios, so § 10 still gives them no row. The Review Notes that record the old read
    (around lines 1030–1039), and the version 12 and 13 header lines that say the scenario still
    cloned the commit, are history and stay as they are.
  - **Failure paths.** *Absent*: a checkout with no repository fails, as above, and the bullet keeps
    saying so. *Stale*: the only stale text is the four sentences and the tense, both covered above.
    A grep of `nfdr.md` and `adr/` finds no other live sentence that says the scenario clones the
    commit. *Empty*, *concurrent* and *refused* change nothing in what the record states. An edit
    made while a copy is being built is a property of the test, not of this record.
  - **What would have tipped it.** Had the code still read `HEAD` anywhere, or had the copy left out
    files outside tracker18, the bullet's rule would not be met and the right answer would have been
    to keep the sentence. Neither is so.
  - **What I did not read whole.** I read § 9, § 10 and the header of `nfdr.md` in full, and grepped
    the rest of it and every ADR for the copy and for `rev-parse`. I did not read §§ 1–8 line by line,
    because nothing in them is about the README scenarios' copy.

## Left for the owner

None this run.

## Skipped

- **3.1 — QC-62's three rows are gated at "suite", and the suite runs none of their commands** —
  its slot is already filled. The owner answered it on 2026-11-19 ("point the records"). It is left
  exactly as it stands, for `product-architecture` to fold.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
