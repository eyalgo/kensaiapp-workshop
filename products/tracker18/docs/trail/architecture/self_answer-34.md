# Self-answer report — adr/ and nfdr.md

## Header

- **Companion:** products/tracker18/docs/architecture_open_issues.md
- **Document:** products/tracker18/docs/adr/ (ADR-0009, Accepted) and products/tracker18/docs/nfdr.md, version 26
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-23
- **Sources re-read:** PyPI's release history for `playwright`, read 2026-11-23. It lists 1.65.2
  (2026-11-14) as the newest release, after 1.65.1 (2026-11-11), 1.65.0 (2026-11-09), 1.64.1
  (2026-10-22) and 1.64.0 (2026-10-13). A search of Playwright's issue tracker found WebKit click
  misses from scrolling and from animation, and none that matches a window at `-10000` with presses
  landing off the page. No answer rests on that search beyond "no known fix is published".

## Items worked

### 3.1 — The pinned WebKit build's mouse presses miss their target on some runs, and ADR-0009 says nothing of it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** The item gives three options and leans toward none, so I answered it from scratch. The
  answer: ADR-0009's decision stands. The fold adds one constraint, widens QC-82, and names one
  dependence.

  *The seat.* The change lands in the constraint set, and in the next record that supersedes
  ADR-0009. It binds no person and no outside party, and it carries no risk the owner holds. It is a
  technical choice about how the end-to-end layer meets a bar the SRS already sets. So it is not the
  owner's alone, and I answered it in the Principal Architect's seat. I was close to raising it on the
  SDD's companion for the CTO. Two things kept it here. The SDD's four calls on this leg (the
  library, the fetch, the release line and ADR-0003's dependence, SDD RN-33) do not reach how a press
  is made or what counts as a started browser. And the SDD gives harness mechanisms to the change
  design ("How the harness carries the way across is the change design's", § 4 TS-1), and this
  constraint set binds the change design. A fold that finds TS-1 has to say any of this would raise it
  on the SDD's companion instead.

  *Check 2, the question.* It is the right question, and it holds three questions, which I answered
  one by one. A fourth sits under them. The item asks what ADR-0009 "says", and the lens question
  under that is dependence: the leg rests on a platform fact the record never named, and that fact
  is now measured false on some runs.

  1. **The pin stays.** PyPI, read today, shows 1.65.2 as the newest release, so "move the pin to a
     build that delivers them" has nowhere to go forward. Going back to 1.64.x would carry an older
     WebKit that nobody has measured to be free of the fault. ADR-0009 § Decision already says the
     build moves when a change moves the pin, so a later release, measured to deliver the press,
     needs no new record to be taken up.
  2. **No click that bypasses the pointer.** A keyboard Enter and a dispatched click both reach the
     button, so either would turn the leg green. Both would also make the WebKit leg check a different
     act from Chrome and Firefox, whose WebDriver element click hit-tests the element's centre. SRS
     § 8's first rule has a test that drives a browser pass in each of the three legs, and one test
     checking a different act in one leg breaks that while still reading green. ADR-0009 also notes
     that Playwright's WebKit is known to draw `preserve-3d` differently from Safari, and hit-testing
     through transformed, deep elements is where this showcase is most exposed. Last, the
     departing-mark test records whether the button held focus on a click (ADR-0009 § Consequences;
     SDD § Open Questions), and a dispatched click gives that reading nothing to show. The constraint
     traces to SRS § 8, QC-74 and those two places. Its verifier is a layer-6 walk of `tests/e2e/`
     that fails on a dispatched event, a forced click or a scripted `.click()` standing in for a
     press. `pages.py`'s dispatched `input` and `change` events set a field's value, stand in for no
     press, and are not what it catches.
  3. **A missed press is a browser that has not started.** In the measured runs the fault was
     present or absent for a whole run: every clicking case failed at its first click, or none did.
     That points to the launched browser, not to any one test. QC-82 already says a leg whose browser
     cannot start fails and does not skip. Counting a build whose press misses as not started turns
     today's scatter of fifteen-second timeouts into one failure that names its cause. The check runs
     in every leg, through the port, so the harness does not single out WebKit. The item reads QC-82
     as stopping the harness from handling the fault itself, but QC-82 forbids a skip or xfail keyed
     to a leg, and this is neither. A launch-again before the leg fails is allowed with a fixed limit,
     printed on the leg's line, and with no test ever run again, because it starts the browser again
     and not a test. I did not fix the limit. Each measured run was one launch, so nothing yet shows
     that a second launch in the same run clears the fault. Measuring that and setting the limit are
     the change design's.
  4. **The dependence.** ADR-0009's *Dependence* names what it takes from Playwright: one bundled
     build, a public source, a support list and `browser.version`. It does not name that the build
     delivers a pointer press to the page headless. That fact is the one now failing. ADR-0009 is
     Accepted and may not be edited. A new record for this alone fails the significance test,
     because no decision moves. So the NFDR carries the fact, and the next superseding record states
     it.

  *Check 3, the settled record.* SRS NFR-11 and AC-2 still need all three legs to pass. While the
  fault is present on every launch, the WebKit leg fails, and that is the bar working, not a defect
  in the answer. SDD § 4 TS-1's "A leg whose browser cannot start fails and does not skip" is
  applied, not changed. QC-82's walk for skips keyed to a leg still holds, and the start check is a
  failure, not a skip. QC-74's one port holds, because the check goes through it. No settled
  document says how the WebKit adapter makes a click, so rule 2 contradicts nothing.

  *Check 4, the failure paths.* Empty: a run with no clicking test still pays for the one bare-page
  press, which takes about a second. Absent: when the build is not in the folder, QC-82's existing
  failure fires first and the check never runs. Stale: if the fault appears after a clean start
  check, part-way through a run, the clicking cases fail as they do today. This answer does not
  cover that case. Nothing measured so far shows it happening. Concurrent: one session per leg, so one
  check per leg. Refused: a machine where every launch misses fails the WebKit leg on every run, with
  the cause named. Its way out is a pin move measured to deliver the press, or a fix from Playwright.

  *Errors in the item's own text, reported and not corrected:* it cites "SRS CP-810". The SRS has no
  such entry, and no product document does. The nearest are SRS § 8's first rule and AC-2, which are
  what I read. It also reads QC-82 as stopping the harness from branching on the leg or the machine,
  which overstates QC-82, as point 3 says.

### 3.2 — ADR-0009 says every end-to-end test runs once in each leg, and a test that opens no page runs once

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** overridden
- **Why:** The draft's wording is kept, but not where it was going. The draft was a new line 37 for
  ADR-0009: "every test that opens a page runs once in Chrome, once in Firefox and once in WebKit; a
  test that opens no page runs once". It is replaced by the same distinction, in the SRS's words,
  written into the NFDR. ADR-0009 is left as it stands.

  *The seat.* The sentence is in a decision record, and the constraint set is the live statement of
  what the suite does. Both are this seat's. The item binds no person and no risk, so I answered it
  here.

  *Why the record is not edited.* ADR-0009 is Accepted. `product-architecture`'s own rule is that an
  Accepted record is never rewritten, and that a change of mind is a new record. Line 37 was also
  true when the record was accepted. At the commit that recorded it, `tests/e2e/` held one test,
  `test_smoke.py`'s `test_the_first_page_opens`, and it drives a browser. The two tests that drive no
  browser landed that evening: `test_first_project.py` at 20:54 and `test_start_command.py` at 21:08
  (`git log --diff-filter=A`). The sentence became false later; it did not start out wrong. A
  superseding record for this alone fails the significance test, because nothing is hard to reverse
  and no trade-off was made. So the record stays as the statement of what was decided then. ADR-0009
  itself treats ADR-0004's line on Edge the same way. The next record that supersedes ADR-0009 for a
  real decision carries the corrected sentence. Item 3.1's answer already owes that record a
  dependence, and the two were decided together for that reason.

  *Where the corrected count lives.* The NFDR does not carry the count today. I searched it for
  "once in each", "every test", "runs once" and "drives no", and none of them is about the legs. So
  nothing in it is false, and the fold adds the sentence to § 9's layer-5 notes, beside QC-82, which
  a reader of the end-to-end layer meets first. It traces to SRS § 8's first rule and SDD § 4 TS-1.

  *The one word moved, check 3.* The draft says "opens a page". SRS § 8's first rule says "a test
  that drives no browser runs once", and SDD version 9's § 4 TS-1, settled today on the same
  correction, uses the SRS's words and names the session-scoped `browser` fixture in
  `tests/e2e/conftest.py` as the mechanism. Three documents saying it three ways is the drift
  single-source forbids, so the NFDR takes the SRS's words. Today the two sets are the same, because
  every test that drives a browser opens a page. The mechanism, though, is the fixture, not the page.

  *The item's facts.* The collection count (50 ids: 16 per leg and 2 with no browser id) was measured
  today by the SDD's own answering run (`products/tracker18/docs/trail/sdd/self_answer-8.md` § 5.1).
  The two browser-free tests are on disk where it says. Neither asks for the `browser` fixture.

  *Check 4.* Empty: with no browser-free test, the sentence stays true and simply has no case to
  cover. Absent: when a leg cannot start, its tests fail and the browser-free tests still run, which
  the sentence keeps true (FDR PD-8). Stale: a later test that drives no browser falls under the
  sentence as written. Concurrent and refused do not reach a sentence about how tests are collected.

  I was close to "confirmed with addition". What tipped it to "overridden" is that the draft's whole
  action was an edit to an Accepted record, which this log does not allow. The content survives, and
  the act is replaced.

  *Seen while reading the record, for the owner and not for this fold:* ADR-0009's *Consequences*
  bullet on the harness was rewritten in place after the record was accepted. A
  `development-implementation` run made the edit, in commit `a4e6a253`, at 13:36 that day. The new
  text keeps the dated reading and is true. But it is the delivery tier patching an accepted record,
  which this log's rules say never happens. I did not raise it on the document, because nothing in
  the record is now false and no change would repair it. A second edit would only repeat the breach.
  The next record that supersedes ADR-0009 is where it can be noted.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/adr/ and products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
