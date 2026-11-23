# Self-answer report — CONTENT.md

## Header

- **Companion:** `products/tracker18/docs/CONTENT_open_issues.md`
- **Document:** `products/tracker18/docs/CONTENT.md`
- **Decided by:** `companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-23
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository.

## Items worked

### 3.1 — The UXD now names the end-to-end run's lines as a state, and § Scope still leaves them out

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Widen § Scope and add one message pattern, and leave the line that kills a tracker outside
  both. The item carries no draft, so it is answered from scratch. Four checks, in order:
  1. *Whose it is.* Both edits land in `CONTENT.md`, which is this seat's. Nothing in the answer binds a
     person, an outside party, money or a legal position. The condition that last round sent the change
     to the UXD first now holds: tracker17's RN-25, which `CONTENT.md` § Scope follows, said § Scope
     follows the UXD if the UXD makes a run's output something the reader is told to read, and UXD
     version 4 (Status: Settled) names UX-S12 for exactly these lines. So the item is the Content
     Manager's, in the owner's seat, and no companion is opened on another document.
  2. *Whether the question holds.* The item asks two things in one seat. One is whether to widen the
     scope and add a pattern, and the other is whether the widened scope reaches the "killed" line. They
     resolve to the same seat, so they are answered together in the one slot, and the item does not
     split. The item's facts were checked against the files. UXD line 337 does state UX-S12 with three
     forms. `tests/e2e/failures.py` lines 183 to 187 do print "… so the end-to-end run killed it." The
     occurrence bar is met: the item cites the UXD's state and the two files that print the lines, so
     the answer is not "not until it occurs". One narrowing is named. RN-17 speaks of "two lines", the
     message of a browser that cannot start and the release line. The UXD now names a third form, the run's
     own tracker that cannot start, and `TrackerDidNotStart` prints it. The answer takes the UXD's three.
  3. *Whether the answer contradicts what is settled.* It does not. RN-25's test is who says the words,
     and the end-to-end run is not the tracker speaking, so the clause is a named exception to it, as RN-25
     itself foresaw ("§ Scope follows it"). The pattern therefore says the speaker is the run. The UXD's
     own bounds carry over word for word: those lines only, never the words the runtime, browser, test
     framework or tracker print around them. Two settled facts decide the "killed" half. UX-S12's second
     form is "the run's own tracker that cannot start", and `failures.py` keeps that apart from a tracker
     one test starts: `TrackerDidNotStart` says "The end-to-end run's own tracker", and
     `TrackerDidNotStop` says "A tracker this test started". So the "killed" line is outside UX-S12, and
     the UXD says it covers those lines only. And tracker17's "killed" row, which this document carries,
     is for a tracker the *reader* ended by force, says only the setup instructions use it, and says no
     string the tracker prints says how an earlier tracker ended. A clause that reached a line where the
     *run* kills a tracker would make that row's notes false without anyone deciding it should. Outside
     the clause, no rule here governs the line, "killed" is a true word there (the run did kill it), and
     nothing needs to change.
  4. *Whether it holds on the failure paths.* *Empty:* a browser that did not start gets no release
     line, as the UXD says, and the pattern says so. *Absent:* a run that prints nothing, and a started
     browser whose driver reports no version, have no string, and the pattern does not cover them. *Stale:*
     a run on an image built before a newer release names the older release, so the release line may never
     say "current" or "latest". *Concurrent:* several browsers failing at once print a line each, and the
     pattern never merges them. *Refused:* the harness errors on a browser that cannot start and does not
     skip it (the module's own account of QC-82), so no line says a browser was skipped. Named as outside
     the pattern, because the UXD leaves them out: the words the runtime, the browser or the framework print
     after a line, and the failures of a test's own tracker or step (`TrackerWroteNoFirstLine`,
     `NoPortForTracker`, `TrackerDidNotStop`, `NotOnPage`, `WaitedPastBound`, `NotATrackerAddress`).
  - *A caution carried in the answer.* UX-S12 is itself a stand-in's answer that the owner has not
    confirmed (UXD RN-16, `products/tracker18/docs/trail/uxd/cycle-3.md` § 2.1). If the owner reverses it,
    the clause and the pattern reverse with it. That is why the answer is marked as a stand-in's, and why it
    moves nothing that the UXD does not already hold.
  - *What this run did not do.* It read the existing strings only to check that each of UX-S12's three
    forms exists and that the "killed" line is of another kind. It did not read every string against the
    new pattern. Whether the strings meet it is what a change that publishes text finds out, as RN-15 says
    of the rest.
  - *What would have tipped it.* The close alternative was to reach the "killed" line by naming "a tracker
    that a test started" in the clause. It fails because the UXD would have to name that case first, and
    nothing is false or contradicting without it. If the UXD gains that form, the clause widens by it then.
  - *Consequences the fold owes.* A UX-S12 row in Traceability, RN-17's "two lines" brought to three forms,
    one new review note for the widening, and the Inputs read line brought to the versions the fold reads.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/CONTENT.md** — `<CORE>/launchers/skill/launcher.sh product-content tracker18`
