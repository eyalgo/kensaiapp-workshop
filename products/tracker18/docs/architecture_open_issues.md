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
> (`products/tracker18/docs/trail/architecture/self_answer-6.md`), and a later owner's-seat round split
> it in two (`products/tracker18/docs/trail/architecture/self_answer-8.md`). The other half, taking
> the test's history read and saved-tasks read out, was answered in the owner's seat and is folded into
> `nfdr.md` at version 8 (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2). Four
> owner's-seat rounds have left this item for you, because only you can grant an exception to core
> doctrine. At version 8 its draft is widened to the whole test file, as the last of them found it
> should be (`products/tracker18/docs/trail/architecture/self_answer-10.md` § 2.1). No one had answered
> it, so nothing of yours was changed.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 May the fresh-clone test keep using the system's own `git`, `/bin/sh` and command folders?
- **Lands in:** `nfdr.md` § 9, the bullet on the fresh-clone test, and RN-14 to RN-17
- **Drafted into the records:** the `nfdr.md` § 9 bullet on the fresh-clone test names the tools read
  and says it is not yet decided. The draft answer is to keep it, as an exception to
  `testing_doctrine.md` § *A test reads nothing of the machine it runs on* for
  `tests/integration/test_fresh_clone.py` as a whole, its stand-in cases included, with the test
  failing, rather than skipping, where one of the tools is missing. That is the form you gave layer
  5's exception, and the form tracker17's QC-47 carries. On "confirm", the bullet says you accepted
  the tools read as this test's exception, and a Review Note records your answer. This item does not
  cover the test's read of the repository's history or of the saved tasks under `data/`. Both come
  out, as the last companion's item 2.2 answered (`products/tracker18/docs/trail/architecture/cycle-5.md`
  § 2.2).
- **Rationale:** `tests/integration/test_fresh_clone.py` checks SRS FR-4 and C-7: that the README's
  commands, typed in a fresh clone, start the tracker with nothing the reader was not told to install.
  It runs those commands as one `/bin/sh` script, with `git`, and with a `PATH` of one `python3` link
  followed by the system's command folders. The rule names the system's own tools as a read a test may
  not make. But the tools are what this test exists to check: the README's commands mean something
  only when a real `git` and a real shell run them, and faking every process the test starts would
  check a stand-in for the commands, not the commands.

  The exception has to cover the whole file, not only its main case. The stand-in cases start the same
  tools: `_stand_in_source` builds its repository with `git`, and `_stand_in_run` goes through
  `run_fresh_clone`, which runs `/bin/sh`. The change item 2.2 asked for also builds the test's clone
  source with `git`, in a folder the test makes. That is the same tool, not a new kind of read.

  Keeping the tools read changes no settled fact. The suite already needs `git` and a Git repository
  through QC-47, carried from tracker17 with its fail-not-skip form, and the product supports no
  Windows (tracker17's ADR-0009, carried by ADR-0001), so `/bin/sh` is there wherever it runs. It is
  still a product-level exception to a core rule, and only you decide that: doctrine is yours
  (`<CORE>/roles/CROSS_ROLE.md` § 3), you made this rule stricter on 2026-10-29, and the one exception
  these records already carry, layer 5's, was your call
  (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). No SRS or SDD line decides it:
  SDD § 6 `first-board` verifies the setup instructions by its *Artifact* line and your run-through,
  and names no such test.
- **If overridden:** the test changes, not these records. No ADR supersedes, and § 10 gains no row
  either way.
  - **Keep none of the test's machine reads.** The test cannot stay in `pytest tests/`. It becomes an
    owner-run check beside `python3 tests/timed_run.py` (§ 5, QC-48), or it is deleted and FR-4 is
    left to your AC-1 run-through. Either way, a change that edits the README's commands goes
    unchecked unless someone runs the check by hand. § 9's bullet then names only what remains. The
    answer to item 2.2 still holds for an owner-run check; if the test is deleted, the change it asks
    for is not needed.
  - **Keep the history read or the saved-tasks read as well.** That would reverse the answer to the
    last companion's item 2.2 (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2), and
    needs your own answer saying so.

  Any change to the test is the delivery tier's. To take the draft, write `confirm` below. To refuse
  it, write `override: move the test out of pytest tests/` or `override: delete the test`.
- **Confirm or override:** confirm. The owner, 2026-11-18: "this is not a unit test. a test that
  needs an external resource cannot be a unit test. it can be *integration* or higher level in the
  pyramid, but a test that must use an external resource is not a unit test. mocking git isn't the
  solution." The test uses the real `git`, `/bin/sh` and command folders because it is not a unit
  test: real resources belong to layers 2 and 5 (`testing_doctrine.md` § *A unit test hands its unit
  fakes and touches nothing real*). It fails, never skips, where one is missing. Record it in § 9 as a
  test above layer 1, not as an exception to a unit rule.

## 3. Raised from downstream — an item from a seat that did not write these records

None.
