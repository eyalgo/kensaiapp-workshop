# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 22
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository.

## Items worked

### 3.1 — QC-48's *verified by* still says the layer-6 walk is to be written and that four tests run the timed run

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM is right, and the draft sentence is right. QC-48's *verified by* ends by saying the
  walk "is written with the change that takes the measurement out of
  `tests/integration/test_timed_run.py`, whose four tests at lines 90, 221, 502 and 803 run it today".
  That change has landed, so both halves are now false. The fold should replace those two sentences
  with the draft. One thing is added: the answer to the question the draft left to the fold.

  *Whose item this is.* The edit lands in `nfdr.md`, the document this companion belongs to. It
  commits nothing to a person or an outside party, and I can name no ground I cannot see. So it is
  the Principal Architect's to answer, in the owner's seat. It is not a widening, because it corrects
  a statement that has gone false. § *A widening item waits until it occurs* does not apply.

  *Check 2, the item's facts.* I checked each one on the product's tree.
  - `tests/architecture/test_harness_timers.py` exists. Its test
    `test_no_test_in_the_suite_calls_the_harness_with_no_timer` (line 828) runs the walk over the
    whole `tests/` folder and asserts it finds nothing.
  - The walk skips the harness file itself. `test_the_harness_file_inside_the_folder_is_not_read`
    (line 484) checks that. This matches QC-48's "every module under `tests/` but
    `tests/timed_run.py`".
  - At lines 90, 221, 502 and 803 of `tests/integration/test_timed_run.py`, each call now reads
    `harness.main(tmp_path, _run_readings())`. A search for `harness.main(tmp_path)` with no timer
    finds nothing.
  - The change reached `main` with its code-integrity report green, in commit `4bd45768`.

  *Check 2, the draft.* The draft is sound, for the reason it gives. It is incomplete in one way: it
  leaves it to the fold to decide whether § 10's QC-48 row should name the module. **Addition:** it
  should not. No row in § 10 names a test module. Each row names a command and a layer. QC-1's row is
  the nearest case. QC-1's clause names `tests/architecture/test_image_definitions.py`, and its § 10
  row still reads only `pytest tests/` · layer 6. Naming the module in the clause and not in the row
  follows the document's own pattern. The draft also drops the four line numbers, which is right.
  They were the part most likely to go stale, and they are not needed once nothing at those lines
  breaks the rule.

  *Check 3, the settled record.* The answer contradicts nothing settled. QC-48's rule, its scope, its
  review sentence and § 10's two QC-48 rows all stand. § 9's *Outside the layers* bullet says "the
  suite's tests of the harness hand it a timer", which is now true and needs no change. Two Review
  Notes describe the state before the change. RN-28 says "the four tests still run it until a change
  takes it out of them", and RN-31 says the walk's module is not named because "No such module exists
  yet". Both were true when they were written. That is different from RN-28's *What the files say*
  bullet, which was wrong when written and was marked corrected at version 22. So these two stay as
  history and need no correction mark. The fold's own new note records what changed. I also checked
  the item's last remark: `STAND_IN_DEADLINE_SECONDS` in `tests/integration/test_fresh_clone.py`
  reads 30 at line 456. RN-28's 2.2 bullet is history, as the item says.

  *Check 4, the failure paths.*
  - **Stale:** if the walk's module is renamed or moved, the sentence names a missing file. Every
    test module this document names carries the same risk, and QC-1 already names one. The danger
    in that case is a misleading pointer, not a lost check, because the walk runs under
    `pytest tests/` wherever the module sits.
  - **Empty:** if no module under `tests/` calls the harness any more, the walk fails instead of
    passing on nothing (`test_a_folder_whose_modules_hold_no_harness_call_fails`, line 537). This
    matches § 9's rule that every walk fails when what it reads holds nothing. The sentence "no test
    the suite runs calls the harness with no timer" stays true either way.
  - **Not covered:** a test that hands in the real clock explicitly still passes the walk. QC-48's
    review sentence at `development-design` already covers it, as RN-31 said, and I add nothing for
    it.

  *What would have changed the verdict.* I would have confirmed the draft as written if it had not
  left the § 10 question open. If any § 10 row named a test module, I would have answered the other
  way.

  *No record moves.* Replacing a pointer to a check that is owed with a pointer to the check that
  exists is cheap to reverse, and no ADR states either.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
