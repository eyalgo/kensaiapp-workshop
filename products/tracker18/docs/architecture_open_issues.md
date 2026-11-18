# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the SRS, the SDD
> and the FDR.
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

> **Item 2.1 was not raised by a producing run.** `companion-self-answer` raised it on 2026-11-18,
> while answering the PM's item on § 9 in the owner's seat
> (`products/tracker18/docs/trail/architecture/self_answer-6.md`). `product-architecture` folded that
> item at NFDR version 5 (`products/tracker18/docs/trail/architecture/cycle-4.md` § 3.1) and carried
> this one forward unanswered.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 The fresh-clone test reads two things the house testing rule forbids, and no one has accepted them as an exception
- **Lands in:** `nfdr.md` § 9, the bullet on the fresh-clone test, and RN-14
- **Drafted into the records:** the `nfdr.md` § 9 bullet *The fresh-clone test reads the machine too,
  and no one has accepted that*, written at version 5. It names the two reads and says they are not
  yet decided; it does not claim them as accepted. The lean is to accept both reads as this one
  test's exception, in the form the owner gave layer 5's and tracker17's QC-47: the test fails,
  rather than skips, where `git`, a Git repository with a commit, or `/bin/sh` is missing. On
  "confirm", the bullet's sentence becomes that the owner accepted them, and RN-14 says so.
- **Rationale:** `tests/integration/test_fresh_clone.py` checks SRS FR-4 and C-7: that the README's
  commands, typed in a fresh clone, start the tracker with nothing the reader was not told to install.
  It reads a commit of the repository's history (it clones the commit the checkout is on) and the
  system's own tools (`git`, `/bin/sh`, the system's command folders). `testing_doctrine.md`
  § *A test reads nothing of the machine it runs on* forbids both. Its remedies do not reach this
  test. Faking every process would check a stand-in, not the README. Building a repository in a
  temporary folder in place of the clone would still need `git` and `/bin/sh`, and would check a copy
  the test made, not the one a stranger clones. § 9 says that where it and the doctrine disagree,
  § 9 is the copy and is wrong. Doctrine is the owner's (`<CORE>/roles/CROSS_ROLE.md` § 3), and the
  one exception these records carry, layer 5's, was the owner's call
  (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). So whether the product keeps a
  test that breaks the rule is the owner's to settle. No SRS or SDD line decides it: SDD § 6
  `first-board` verifies the setup instructions by its *Artifact* line and the owner's run-through,
  and names no such test.
- **If overridden:** the test changes, not these records. Taking it out of `pytest tests/` and making
  it an owner-run check beside `python3 tests/timed_run.py` (§ 5, QC-48) keeps the README checked
  without the suite reading the machine. Deleting it leaves FR-4 to the owner's AC-1 run-through.
  Either one is a delivery-tier change, and § 9's bullet then names only what remains. No ADR
  supersedes.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write these records

None.
