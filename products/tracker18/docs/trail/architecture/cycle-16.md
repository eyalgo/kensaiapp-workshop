# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. A decision none of those inputs states, which
> the run wrote into the decisions document, `architecture_decisions.md`, is still a choice to confirm
> here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

Both items come from your answer to the last round's item 3.1
(`products/tracker18/docs/trail/architecture/cycle-15.md` § 3.1): "no test in the suite asserts a
speed". That item named only QC-48's timed run. Your words reach further, and each item below asks
whether they reach one more thing.

### 2.1 The 1,000-slab board's 1-second load test leaves the suite too
- **Lands in:** `nfdr.md` QC-80, § 5's opening and § 10's QC-80 row
- **Drafted into the records:** yes. QC-80's measurement is now gated like QC-48's: once, at
  `development-implementation`, on the owner's machine, and in no gate the project card's
  `Test command:` runs. The test stays, and only where it runs moves. How the card's end-to-end run
  leaves that test out is `development-design`'s. Written into QC-80, § 5's opening paragraph and
  § 10's QC-80 row (RN-28).
- **Rationale:** QC-80 is a speed bar: a board of 1,000 slabs loads within 1 second in each browser.
  § 10 gated it at the suite. Your reason for (a) was that a loaded machine fails a finished change
  with nothing wrong in its code, and QC-80's two container legs run on that same machine. Nothing
  has halted on it yet, because `tests/e2e/` holds no test and the card leaves that folder out. It
  would halt the first seal on a busy machine once that folder joins the card. SDD § 6 S-1 names the
  test as part of `first-board`'s bar, and a slice meets its bar at implementation, so the draft
  keeps the SDD whole.
- **If overridden:** QC-80 goes back to being gated at the suite, § 10's row reads `suite` again,
  and § 5's opening speaks of QC-48 alone. No record moves either way.
- **Confirm or override:** confirm, with one addition. The answer's words reach QC-80: its test
  fails when a page took longer than a bar, which is a test asserting a speed, and the reason given
  for (a) holds for it more strongly, because its two container legs and its Safari leg all run on
  the machine the seal loads. The addition is the order. The card's end-to-end run joins when
  `tests/e2e/` first holds a test (§ 10's opening), and `first-board` writes the load test in that
  same change. So the way the card's run leaves the load test out lands in the change that writes the
  test, never after it, as QC-48's walk lands with the change that takes the measurement out of the
  suite. QC-80's tail should say so, and `development-design`'s review of that change is where it is
  checked. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-27.md` § 2.1.

### 2.2 The fresh-clone test's wait bounds are not speed bars, and your answer does not reach them
- **Lands in:** `nfdr.md` QC-48, its last sentence, and § 9's fresh-clone bullet, which is unchanged
- **Drafted into the records:** yes. QC-48 says that a bound on how long a test waits for something
  to happen, such as a tracker's first line or a page's answer, is not a speed bar, and that QC-48
  does not reach it (RN-28).
- **Rationale:** the item's evidence names failures in the fresh-clone tests too, on the same
  loaded machine, and your answer says nothing of them. `tests/integration/test_fresh_clone.py`
  bounds its waits: a stand-in tracker's first line within 4 seconds, the README run's within 600, a
  stop within 10, and one test's whole run within 19. Each limits how long the test waits before it
  reports a failure. None is a bar on how fast the tracker answers, and no entry in these records
  sets one. That test verifies no QC (NFDR RN-14). Whether a bound is too tight for a loaded machine
  is the delivery tier's to fix in the test.
- **If overridden:** if you mean that no test in the suite may fail on any time bound, QC-48's last
  sentence is reversed, and § 9's fresh-clone bullet says the test's bounds leave the suite or are
  raised past what load can reach. What the test does then is the delivery tier's. No record moves.
- **Confirm or override:** confirm, with one addition. A wait bound is not a speed bar, and the
  owner's answer did not decide it: the owner's finding of the same day,
  `docs/findings/2026-11-21_a-real-clock-test-in-the-gate-suite-halts-seals-under-machine-load.md`,
  names "a speed bar or a fixed deadline" as two things, and says the fresh-clone check's 4-second
  deadline "is not yet raised". The addition: the draft's "whether a bound is too tight for a loaded
  machine" is not a maybe. The item's own evidence has fresh-clone tests among the failures at the
  three seal halts, so a fresh-clone bound is already measured as too tight for the load the seal
  runs under, and raising it in the test is owed now. RN-28 should say that, naming the 4-second
  stand-in deadline the finding names, and add no constraint: no input states a rule for wait bounds, and the general rule is
  the one that finding leaves to the owner of the machinery. QC-48's last sentence and § 9's bullet
  stay as drafted. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-27.md` § 2.2.

## 3. Raised from downstream — an item from a seat that did not write these records

None.
