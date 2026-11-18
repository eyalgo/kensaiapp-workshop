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
> this one forward unanswered. The next owner's-seat round left it for you and found the draft wrong
> in three places (`products/tracker18/docs/trail/architecture/self_answer-7.md` § 2.1).
> `product-architecture` checked those against the test file and rewrote the item at NFDR version 6.
> No one had answered it, so nothing of yours was changed.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 The fresh-clone test reads three things the house testing rule forbids, and no one has decided which of them it may keep
- **Lands in:** `nfdr.md` § 9, the bullet on the fresh-clone test, and RN-14 and RN-15
- **Drafted into the records:** the `nfdr.md` § 9 bullet *The fresh-clone test reads the machine too,
  and no one has accepted that*, corrected at version 6. It names the three reads and says none of
  them is decided yet. It does not claim any of them as accepted. The draft answer is to keep one
  read and remove two:
  1. **Keep** the test's use of the system's own tools, `git`, `/bin/sh` and the system's command
     folders, as this one test's exception to the rule. The test fails, rather than skips, where one
     is missing. That is the form you gave layer 5's exception, and the form tracker17's QC-47 carries.
  2. **Remove** its read of a commit of the repository's history. The test builds the copy it clones
     in a folder it makes, from the product's files as they stand beside it, committed in a
     repository it makes. Its own stand-in cases already do this.
  3. **Remove** its read of the operator's saved tasks under `data/`, the before-and-after comparison.
     The check on the tracker's first line already fails a run whose tracker uses a data folder
     outside the clone, which is the case the comparison guards.

  On "confirm", the bullet says you kept the tools read and turned down the other two. Until the test
  changes, it also says the two turned-down reads are still in the test and have to come out, and
  that it still clones the last commit rather than the edit in hand. RN-15 records your answer.
- **Rationale:** `tests/integration/test_fresh_clone.py` checks SRS FR-4 and C-7: that the README's
  commands, typed in a fresh clone, start the tracker with nothing the reader was not told to install.
  `testing_doctrine.md` § *A test reads nothing of the machine it runs on* allows a test to read only
  what is committed beside it or what it makes itself. This test reads three other things. It clones
  the commit the checkout is on (`_clone` reads `rev-parse HEAD`). It runs the README's commands with
  the system's `git`, `/bin/sh` and command folders. It reads every file under `data/`, which Git
  ignores, before and after the run (`_data_state`). The rule names the first two. The third falls
  under its opening sentence, because `data/` is neither committed nor made by the test.

  The three reads are not one decision. The tools are what this test exists to check: the README's
  commands mean something only when a real `git` and a real shell run them, and faking every process
  would check a stand-in. The history and the saved tasks are not needed. The version 5 draft said
  building a repository in a temporary folder "would check a copy the test made, not the one a
  stranger clones". That was wrong: the test never clones what a stranger clones. It clones the local
  repository, not the public address. A copy built from the files beside the test differs from it in
  one way only. It holds the edit in hand, which is better. What a stranger actually clones, the
  public repository's branch, no form of this test reads, and it stays with your AC-1 run-through.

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
  either way. Three overrides are plain:
  - **Keep all three reads.** The bullet says you accepted all three, and the test stays as it is.
  - **Keep the history read too.** As above, without the history change. The bullet keeps its warning
    that a run before a commit checks the last commit's README, not the edit in hand.
  - **Keep none.** The test cannot stay in `pytest tests/`. It becomes an owner-run check beside
    `python3 tests/timed_run.py` (§ 5, QC-48), or it is deleted and FR-4 is left to your AC-1
    run-through. Either way, the README's commands go unchecked on a change that edits them, unless
    someone runs the check by hand. § 9's bullet then names only what remains.

  Any change to the test is the delivery tier's.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write these records

None.
