# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 19
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:** None. Neither answer rests on a source outside this repository.

## Items worked

### 2.1 — The 1,000-slab board's 1-second load test leaves the suite too

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right, and the answer's words reach QC-80. The owner wrote "no test in the
  suite asserts a speed" (`products/tracker18/docs/trail/architecture/cycle-15.md` § 3.1). QC-80's
  test fails when a board's load event comes later than 1 second after the navigation starts
  (NFDR § 5 QC-80; SDD § 6 S-1). That is a test asserting a speed, so the plain reading of the
  answer covers it. The answer's reason, that a loaded machine fails a finished change with nothing
  wrong in its code, holds for QC-80 more strongly than for QC-48. Its Chrome and Firefox legs run
  in containers on the same machine the seal runs on (ADR-0008), and its Safari leg runs on that
  machine directly.

  The draft also holds against the SDD. S-1's bar names the load test, and it names
  `python3 tests/timed_run.py` in the same list. The owner already moved that second measurement to
  implementation without reopening the SDD, so moving the first one the same way keeps the SDD whole,
  as the draft says. The bar is still checked once per change, at `development-implementation` on
  the owner's machine. A change that makes the board slower is still caught there, and § 11 R-3's
  response still applies when it is.

  **The addition is the order.** The card's end-to-end run joins once `tests/e2e/` holds a test
  (NFDR § 10's opening paragraph). Today that folder holds only `fetch_drivers.py`, which is not a
  test. `first-board` writes the load test in the same change as the layer's first tests (SDD § 6
  S-1). So if the way the card's run leaves the load test out came later, the first seal after that
  change would run the measurement and could halt on load, which is exactly what the answer was
  meant to stop. The exclusion therefore lands in the change that writes the load test, never after
  it. That matches how QC-48's walk lands with the change that takes the measurement out of
  `tests/integration/test_timed_run.py` (NFDR § 5 QC-48's tail). QC-80's tail should say this, and
  the check is `development-design`'s review of that change, which § 10's closing paragraph already
  names as the review for durations.

  The draft's other cases hold. If the measurement fails at implementation on a loaded machine, the
  owner is there to run it again, which is the place the owner chose for QC-48. Nothing has halted on
  QC-80 yet. I was not close to overriding: the only reading that keeps QC-80 in the suite treats
  "no test in the suite asserts a speed" as meaning only QC-48, and the answer gave a reason that
  does not depend on which test it is.

### 2.2 — The fresh-clone test's wait bounds are not speed bars, and your answer does not reach them

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right that the answer does not reach the fresh-clone test's bounds, and for
  the reason it gives. Each bound limits how long the test waits before it reports a failure: a
  stand-in tracker's first line within 4 seconds (`STAND_IN_DEADLINE_SECONDS`), the README run's
  within 600, a stop within 10, and one test's whole run under 4 + 10 + 5 seconds
  (`tests/integration/test_fresh_clone.py`, lines 39, 455, 456 and 545). The tracker the 4-second
  bound waits on is a stand-in, so none of them measures how fast tracker18 answers, and no entry
  in the records sets a speed for them. The fresh-clone test verifies no QC (NFDR RN-14).

  The owner's own words back this reading. The finding the owner wrote 21 seconds after answering
  (`docs/findings/2026-11-21_a-real-clock-test-in-the-gate-suite-halts-seals-under-machine-load.md`,
  commit `c4b70e0d`) names "a speed bar or a fixed deadline" as two separate things, and ends:
  "The fresh-clone check's 4-second deadline is not yet raised." So answer (a) settled the speed
  bar and left the deadline undecided. Reading it as covering the deadline would decide something
  the owner said was still to be raised.

  **The addition: the bound being too tight is a measured fact, not a maybe.** The draft says
  "Whether a bound is too tight for a loaded machine is the delivery tier's to fix in the test", as
  if it might not be. The item's evidence lists the three seal halts' failures as "all in that file
  or the fresh-clone tests" (`products/tracker18/docs/trail/architecture/cycle-15.md` § 3.1), and the
  owner's finding counts all of them as timing tests. Neither says which fresh-clone bound failed,
  and I did not find a record that does. The finding names the 4-second stand-in deadline as the one
  still to raise, and it is the tightest of the four: it covers a clone and a Python start under a
  load average of 40 to 115. Once the timed run leaves the suite, the fresh-clone bounds are what is
  left to halt a seal on load, so raising the one that failed is owed now. RN-28 should say that and name the bound, so a
  reader does not take "§ 9's bullet is unchanged" to mean the bounds are fine as they stand.

  **The addition writes no constraint.** A rule such as "no wait bound in the suite may be tight
  enough for load to reach it" is a quality floor that no input states, and the Principal Architect
  writes none from expertise. It would also have no check, because a scanner cannot tell a bound
  that load reaches from one it does not. The owner's finding puts the general rule, and the
  machinery fixes (a testing rule, a code-review flag, a seal that reads load first), with the owner
  of the machinery. Raising one bound in one test needs no record and is the delivery tier's.

  I was close to splitting this item. The override branch carries a second question: should the
  records require the suite's time bounds to leave it or clear load? I did not split, because that
  question's product half is the constraint above, which this seat may not write, and its general
  half is already in the owner's finding. Neither is a second question this item asks with a seat
  of its own.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
