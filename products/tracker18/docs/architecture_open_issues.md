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

> **Items 2.1 and 2.2 were not raised by a producing run.** `companion-self-answer` raised the
> first on 2026-11-18, while answering the PM's item on § 9 in the owner's seat
> (`products/tracker18/docs/trail/architecture/self_answer-6.md`), and `product-architecture` carried
> it forward unanswered at NFDR versions 5 and 6. The next owner's-seat round found it asked two
> questions with different owners, and split it
> (`products/tracker18/docs/trail/architecture/self_answer-8.md`). Removing the two reads the house
> testing rule forbids only applies that rule, and became item 2.2. Keeping the system's tools is an
> exception only you can grant, and stays item 2.1. At NFDR version 7, `product-architecture`
> rewrote 2.1 to ask only that, and wrote 2.2's draft into § 9. No one had answered either item, so
> nothing of yours was changed. The two can be answered apart.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 May the fresh-clone test keep using the system's own `git`, `/bin/sh` and command folders?
- **Lands in:** `nfdr.md` § 9, the bullet on the fresh-clone test, and RN-14 to RN-16
- **Drafted into the records:** the `nfdr.md` § 9 bullet on the fresh-clone test names the tools read
  and says it is not yet decided. The draft answer is to keep it, as this one test's exception to
  `testing_doctrine.md` § *A test reads nothing of the machine it runs on*, with the test failing,
  rather than skipping, where one of them is missing. That is the form you gave layer 5's exception,
  and the form tracker17's QC-47 carries. On "confirm", the bullet says you accepted the tools read as
  this test's exception, and a Review Note records your answer. This item no longer covers the test's
  read of the repository's history or of the saved tasks under `data/`: those are item 2.2's.
- **Rationale:** `tests/integration/test_fresh_clone.py` checks SRS FR-4 and C-7: that the README's
  commands, typed in a fresh clone, start the tracker with nothing the reader was not told to install.
  It runs those commands as one `/bin/sh` script, with `git`, and with a `PATH` of one `python3` link
  followed by the system's command folders. The rule names the system's own tools as a read a test may
  not make. But the tools are what this test exists to check: the README's commands mean something
  only when a real `git` and a real shell run them, and faking every process the test starts would
  check a stand-in for the commands, not the commands.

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
    unchecked unless someone runs the check by hand. § 9's bullet then names only what remains.
    Item 2.2 still holds for an owner-run check; if the test is deleted, the change 2.2 asks for is
    not needed.
  - **Keep the history read, or all three reads, as well.** That is now an override of item 2.2, not
    of this one.

  Any change to the test is the delivery tier's.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.2 The fresh-clone test stops reading the repository's history and the operator's saved tasks
> **Raised in the owner's seat, not by a producing run.** `companion-self-answer` raised it on
> 2026-11-18, while answering item 2.1 (`products/tracker18/docs/trail/architecture/self_answer-8.md`
> § 2.1 and § 2.2). It is points 2 and 3 of 2.1's earlier draft, moved out because removing a read the
> house rule forbids needs no one's permission, while keeping one does. That round confirmed it, with
> four additions, and left the slot for this round, as a run that raises an item does.
- **Lands in:** `nfdr.md` § 9, the bullet on the fresh-clone test, and RN-16. The test change itself
  is the delivery tier's.
- **Drafted into the records:** the `nfdr.md` § 9 bullet, at version 7. It says neither read is
  accepted, that the drafted answer is that both come out, and that until the test changes both are
  still in it. It also says no commit-time check catches either read. On "confirm", the bullet says
  you turned both down, and a Review Note records your answer. When the test changes, the bullet says
  the test reads neither a commit of the repository's history nor the files under `data/`, and drops
  "It clones the commit the checkout is on, not the working tree" and the warning that a run before a
  commit checks the last commit's README.
- **Rationale:** `testing_doctrine.md` § *A test reads nothing of the machine it runs on* allows a test
  to read only what is committed beside it or what it makes itself. It names "a commit of the
  repository's history" as forbidden. `data/` is ignored by Git (QC-47), so it is neither committed
  nor made by the test. Removing both reads needs no exception, and the test checks what it checks now
  without them:
  1. **History.** `_clone` reads `rev-parse HEAD` and clones the local repository at that commit. It
     never clones what a stranger clones. The test can instead build its clone source the way its
     stand-in cases already do (`_stand_in_source`): a repository it makes in a temporary folder,
     holding the product's files as they stand beside the test under `products/tracker18/`,
     committed there. The files can be the ones `git ls-files --cached --others --exclude-standard`
     lists, or a walk that skips what `.gitignore` ignores. Reading the index is not reading a commit.
     Which way is the delivery tier's choice. The copy holds the edit in hand, which the current
     clone does not.
  2. **Saved tasks.** The before-and-after comparison (`_data_state`) guards against a run that
     touches the operator's `data/`. Three checks already cover that. `first_line_findings` fails a
     tracker whose first line names a data folder outside the clone. `page_findings` fails a
     first-run page that lists a project, which is what a tracker reading the operator's saved tasks
     shows when there are any. And `tests/unit/test_address.py` and
     `tests/integration/test_saved_data.py` hold `main` to `DEFAULT_LOCATION`, the product's own
     `data/` folder.

  Where it fails:
  - **Absent:** the product reads nothing outside its own folder today (`persistence/saved_data.py`
    puts its data under the product, and ADR-0007 imports nothing from tracker17). So a copy of the
    product folder holds everything a stranger's clone gives the README's commands. If a later change
    makes the product read a file elsewhere in the repository, a copy of the product folder alone
    fails where a stranger's clone works. The copy should then take its files from the repository
    root, which the same listing gives.
  - **Stale:** the run checks the edit in hand, not the last commit. It still does not check the
    public repository's branch, and that stays with the owner's AC-1 run-through.
  - **Nothing catches the read coming back.** The commit-time check of the house rule,
    `check_test_isolation.py`, reported no hits when run over this instance on 2026-11-18, this test
    included. It catches a commit hash written into a test, and this test reads `HEAD` while it runs.
    So § 9's bullet must not say a hook guards against the history read.
  - **Refused:** if the owner turns down the tools read under item 2.1 too, this item still holds for
    an owner-run check. If the test is deleted instead, the change this item asks for is not needed.
- **If overridden:** the test keeps one or both reads. Only the owner can allow that, because each is
  an exception to core doctrine, so an override here should come from the owner. § 9's bullet then
  names the kept reads as accepted, and keeps the warning about the last commit when the history read
  stays. § 10 gains no row and no ADR supersedes, either way.
- **Confirm or override:** confirm, with one addition. The copy takes only files that are on disk when the test runs. `git ls-files --cached` still lists a file that was deleted from the working tree and not yet staged, so a copy built from that listing alone fails to copy it, and the test fails for a reason that is not the README's. A walk that skips what `.gitignore` ignores has no such case. Either way, the copy keeps the product at `products/tracker18/` inside the repository it builds, because the README's second command and the first-line check both read that path. The reasoning is in `products/tracker18/docs/trail/architecture/self_answer-9.md` § 2.2.

## 3. Raised from downstream — an item from a seat that did not write these records

None.
