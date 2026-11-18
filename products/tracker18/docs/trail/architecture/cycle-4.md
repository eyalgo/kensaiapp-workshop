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

> **No producing run wrote this file.** The PM opened it on 2026-11-18, from
> `architecture_open_issues_template.md`, to raise item 3.1 below. The NFDR was Settled with no
> companion, and a settled record has no other way to reach `product-architecture`. Sections 1 and 2
> are empty because no authoring run raised anything.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

> **No producing run wrote item 2.1.** `companion-self-answer` raised it on 2026-11-18, while
> answering item 3.1 in the owner's seat. Checking the fresh-clone test against
> `testing_doctrine.md` § *A test reads nothing of the machine it runs on* showed that two of its
> reads are ones that section forbids, and that the owner's only accepted exception, layer 5's,
> does not reach them. Item 3.1 asks § 9 to record what the test reads. This item asks whether those
> reads are accepted, which is a different question with a different seat.

### 2.1 The fresh-clone test reads two things the house testing rule forbids, and no one has accepted them as an exception
- **Lands in:** `nfdr.md` § 9, the bullet item 3.1 adds
- **Drafted into the records:** nothing yet. This run raised the item and wrote no record. Its lean:
  accept both reads as this one test's exception, in the form the owner gave layer 5's and tracker17's
  QC-47. The test fails, rather than skips, where `git`, a Git repository with a commit, or `/bin/sh`
  is missing, and § 9's bullet says the owner accepted it.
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

### 3.1 § 9 names layer 5 as the only test that reads the machine, and the fresh-clone test reads it too
- **Raised by:** PM — 2026-11-18
- **Which record:** `nfdr.md` § 9, *Test strategy*, the bullet *Layer 5 reads two things of the machine*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`
- **What it blocks:** nothing runs wrong; the record is out of date. § 9 names layer 5's two reads, the
  installed browsers and the driver cache, as the product's exception to `testing_doctrine.md`
  § *A test reads nothing of the machine it runs on* (`nfdr.md` L500-507). The product now holds a
  layer-2 test, `tests/integration/test_fresh_clone.py`, that makes a `git clone` of the repository at
  the commit the checkout is on, runs the README's commands through `/bin/sh` with a `PATH` holding
  `python3`'s directory and the system's command directories, and reads the fixed address
  `127.0.0.1:8018`. § 9 does not name it, so a reader of § 9 takes layer 5 as the only such test.
- **Where it shows:** `grep -n "fresh-clone\|fresh clone" products/tracker18/docs/nfdr.md` prints
  nothing. The test is at `tests/integration/test_fresh_clone.py`.
- **If a document has to be written:** none. What is owed is a § 9 line that names the fresh-clone test
  beside layer 5 and says what it reads: `git` and the commit the checkout is on, `/bin/sh`, the
  system's command directories and `127.0.0.1:8018`. It should also say that `git` and a Git
  repository are QC-47's carried prerequisite, so the test fails rather than skips without them, and
  that the address is checked first and the test fails rather than skips when something already
  answers there.
- **Answer:** Yes: § 9 is owed a bullet for the fresh-clone test, beside layer 5's, with three
  corrections to the line drafted above. (1) The commands' `PATH` is a folder the test makes, holding
  one `python3` link, followed by the system's command folders. It is not `python3`'s own folder, so
  uv is out of reach, and `HOME` is an empty folder the test makes. (2) The test clones the commit the
  checkout is on, not the working tree, so an edit not yet committed is not what it checks. (3) Two of
  its reads are ones `testing_doctrine.md` § *A test reads nothing of the machine it runs on* forbids:
  a commit of the repository's history, and the system's own tools (`git`, `/bin/sh` and the system's
  command folders). The owner's acceptance of layer 5's two reads covers the end-to-end layer only
  (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). So the bullet names these reads as
  what they are and does not put them under that acceptance, and item 2.1 below asks the owner
  whether to accept them. Keep the two fail-not-skip clauses: `git` and a Git repository are QC-47's
  carried prerequisite, so the test fails without them. The address `127.0.0.1:8018` is checked
  first, so the test fails, rather than skips, when anything already answers there, the operator's own
  tracker18 or a second suite run included. § 10 gains no row: the test checks SRS FR-4 and C-7,
  which are behaviour, and no QC. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-6.md` § 3.1.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
