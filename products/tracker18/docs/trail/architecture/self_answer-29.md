# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 21
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository.

## Items worked

### 3.1 — QC-48's *verified by* says every harness function defaults its timer, and five of seventeen do

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM is right, and the draft fix is right in substance. QC-48's layer-6 clause explains
  its walk by saying the harness's `main` and its `measure_` and `timed_` functions "each" default
  `timer` to `time.perf_counter`. Most of them don't. The fold should correct that reason, and two
  things are added to the draft.

  *Whose item this is.* The change lands in `nfdr.md`, which is this companion's own document. It
  commits nothing to a person or an outside party, and I could name no ground I could not see. So it
  is the Principal Architect's to answer, in the owner's seat. It is not a widening: it corrects a
  statement that is false, so § *A widening item waits until it occurs* does not apply.

  *Check 2, the item's facts.* I measured them. I parsed `tests/timed_run.py` and read the `timer`
  parameter of every function named `main` or starting `measure_` or `timed_`. There are seventeen.
  Five default `timer` to `time.perf_counter`: `measure_task_volume` (line 582), `measure_task_edit`
  (643), `measure_label_add` (807), `measure_label_remove` (814) and `main` (1821). The other twelve
  take `timer` as a keyword with no default, `timed_creates` (366) among them. The item's count and
  line numbers are exact.

  *Check 2, the draft.* The draft is right, and it is incomplete in one way. It writes "five of them
  default it … and the rest require it". That count is the same kind of fact that just went false.
  QC-48 says "A change that adds a listed action adds it to the run", so the harness gains
  measurements by its own rule, and each one that comes without a default makes "five of them" wrong
  again. The walk does not depend on which functions have a default: it fails on any call that hands
  in no timer. So the reason should not depend on it either. **Addition 1:** the fold says that some
  of the functions default `timer` to `time.perf_counter` and the rest take it with no default, so a
  call that hands in no timer either reads the machine's clock through the harness or fails. Name no
  count. The draft leaves the fold to decide whether the sentence names the walk's own module. That
  choice stays the fold's.

  *Check 3, the settled record.* The answer contradicts nothing settled. The walk, its scope ("every
  module under `tests/` but `tests/timed_run.py`") and § 10's QC-48 layer-6 row are right for all
  seventeen functions, as the item says, and none of them moves. The clause's other fact still holds:
  `tests/integration/test_timed_run.py` calls `harness.main(tmp_path)` with no timer at lines 90, 221,
  502 and 803. The open station that takes those calls out quotes QC-48's walk as written, and the
  correction leaves the walk's rule unchanged. One more place says the same false thing. RN-28's
  *What the files say* bullet reads "`tests/timed_run.py`'s `main` and each of its measurements
  default their `timer` to `time.perf_counter`". I read the harness at commit `d5017dd6`, the commit
  that wrote version 20. It already had seventeen such functions, and the same five had defaults. So
  the reading was wrong when it was written. It was not true then and later outdated. QC-48's clause
  inherited it. **Addition 2:** RN-28 is a Review Note and stays as history. The fold marks that
  bullet corrected and points at this round, the way RN-28's 2.2 bullet already carries an *Amended at
  version 20* note. Otherwise a reader who checks the clause against RN-28 finds the old reason
  confirmed in the note it cites.

  *Check 4, the failure paths.*
  - **Stale:** a new measurement, with or without a default, keeps the wording without a count true.
    This is why addition 1 is needed.
  - **Absent timer:** for the five, a call with no timer reads the real clock. For the twelve, it
    raises `TypeError` before anything is timed. The walk fails both at layer 6 with one reason, which
    is clearer than a `TypeError` from inside a test.
  - **Not covered:** a test that hands in the clock explicitly, such as `timer=time.perf_counter`,
    passes the walk. QC-48 already covers that case with its review sentence: "That no other test
    fails on a duration is a review at `development-design` for a change that adds a test reading the
    clock". I add nothing for it. I name it so no reader thinks the walk covers it.

  *What would have changed the verdict.* I would have confirmed the draft as written if QC-48 did not
  make the harness grow by rule, or if the walk's rule depended on which functions have a default.
  Neither is the case.

  *No record moves.* The reason a check gives is cheap to correct, and no ADR states it.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
