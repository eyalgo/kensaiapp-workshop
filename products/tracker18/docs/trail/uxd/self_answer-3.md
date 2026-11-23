# Self-answer report — UXD.md

## Header

- **Companion:** `products/tracker18/docs/UXD_open_issues.md`
- **Document:** `products/tracker18/docs/UXD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-23
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository.

## Items worked

### 2.1 — Whether the UXD names the lines the end-to-end run prints as a state, so the verbal language can govern them

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The UXD names the lines as a state, UX-S12, beside UX-S2. The draft's conclusion holds, but
  two of its reasons do not, and the state needs three additions. Four checks, in order:
  1. *Whose it is.* The edit lands in the UXD's § 6 and § 10, which are this seat's. Whether the
     run's output is part of the experience is a design call, and the item says so. Nothing in it
     binds a person, money or a risk, and no ground I cannot see is named, so it is not the owner's
     alone. I answered it in the owner's seat.
  2. *Whether the draft holds.* The conclusion is right. The lines are words the product says to a
     person, the reader of UX-U2, at a moment when they are stuck and have one step to take, and that
     is a failure state with recovery, which is experience design. The UXD already reaches the tests'
     setup: UX-S1's prerequisites name "what the tests need in each browser". So the setup
     instructions, a UXD screen, already tell the reader about the run they will make. Two of the
     draft's reasons do not carry the weight put on them:
     - It says the reader meets the failure lines "at the moment they are stuck in setup, which is
       what UX-F1 is for". UX-F1 and Key Use Case 1 end at the tracker open in the browser (PRD § Key
       Use Cases 1; § Success Metrics, Simple to set up), and the suite is not run on that path. The
       run belongs to the Works bar ("The full automated suite passes", PRD § Success Metrics). So
       the state traces to Works, to the three-browser paragraph and to § Core Features, "Tested
       throughout", and not to UX-F1.
     - It cites "they are part of what the reader comes to read" (PRD § Core Features, "Tested
       throughout"). That sentence is about reading the tests' code, Key Use Case 2, not their
       output. It supports the state only alongside the Works bar.
     The FDR rules (R-203, R-204, R-208) and NFDR QC-82 are where the lines occur and what they must
     say. They sit downstream of the UXD, so they are the occurrence and not the source. I checked
     each: R-203 has the instructions say each run names what it drove, R-204 that a run reaching no
     socket fails naming `DOCKER_HOST` and the step, R-208 that a missing WebKit build fails naming
     the step, the folder and the setting, and QC-82 requires both kinds of line. The item does not
     hide a second question. Its alternative, saying the output is outside the experience, is the
     other answer to the same question.
  3. *Whether it contradicts anything settled.* § 10 says the tests are outside the interface and
     "no screen shows" them. A state that is not a screen leaves that true, and one sentence in § 10
     says so. UX-F1 does not change. `CONTENT.md` version 3, RN-17, already says what follows if the
     UXD names this state: § Scope widens by one clause for these lines and gains one message pattern.
     tracker17's RN-25, an owner answer, says § Scope follows the UXD if the UXD makes a run's output
     something the reader is told to read, and this state is that. The release line's WebKit form
     reads right only against PRD version 5, which the UXD has not folded yet. So this run raised
     § 2.2 on the same companion, and the two were reasoned together. § 2.2's slot stays for the next
     round.
  4. *Whether it holds on the failure paths.*
     - *Absent:* the run's own tracker can fail to start too. `tests/e2e/failures.py` has a
       `TrackerDidNotStart` failure beside the browser ones, and the reader meets it at the same
       moment. Leaving it out would leave one failure line with no state, so the state has three
       forms: a browser that cannot start, the run's own tracker that cannot start, and the release
       line. This is the first addition.
     - *Stale:* a run on an image built before a vendor's release names the older release. So the
       release line states what the run drove and never claims it is current (FDR R-203 gives the
       rebuild step). WebKit's line names the build and the library, because headless WebKit stands
       in for the released Safari (PRD § Success Metrics). This is the second addition.
     - *Empty and concurrent:* a browser that did not start gets no release line
       (`tests/e2e/releases.py`, its opening note), and its failure line stands in its place. When
       several fail, each has its own line.
     - *Not covered, and named:* the words the container runtime, the browser, the test framework or
       the tracker print around these lines are not this state's. This is the third addition, and it
       matches what `CONTENT.md` RN-17 expects of the scope clause.
  - *What would have tipped it.* The override, that the run's output is the repository's business,
    was the close alternative. It fails because the PRD's Works bar has the owner run the suite and
    read whether it passed in each browser, and the lines are how they read it. If the owner holds
    that the reader of a test run is a developer at work and not a user of the product, the override
    is the answer to give, and `CONTENT.md` § Scope then says so in the same sentence.
  - *Downstream.* Once the UXD folds this, `CONTENT.md` owes the change RN-17 names. Its companion is
    closed, so nothing on disk carries that change yet. It rides down on the fold, and the next
    reader of the UXD change has to route it.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.2 — Whether the UXD folds PRD version 5, where the automated checks run in headless WebKit and not in the released Safari

- **What the document is owed:** RN-11 takes the PRD's version 5 reason for UX-I13's rule, UX-S1 says
  what the tests need for each browser they drive, and the Inputs read line names PRD version 5 and
  SRS version 5.
- **Why it is worth a cycle:** two grounds from § *The items are not the whole of what a document is
  owed*. Something upstream moved and the UXD has not seen it: the PRD is at version 5 (its Version
  line) and the UXD's Inputs read line names version 4, as it does for the SRS, now also at version 5.
  And a fact in it is now false: RN-11 says every automated check must pass in all three supported
  browsers, while PRD version 5 runs none in the released Safari (§ Success Metrics; § Out of Scope,
  "Automated checks in the released Safari"). The fold § 2.1 already owes carries it, so it costs no
  extra round.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd tracker18`
