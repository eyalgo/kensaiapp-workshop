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

### 2.2 The fresh-clone test stops reading the repository's history and the operator's saved tasks
> **No producing run wrote this item.** `companion-self-answer` raised it on 2026-11-18, while
> answering item 2.1 in the owner's seat (`products/tracker18/docs/trail/architecture/self_answer-8.md`
> § 2.1 and § 2.2). Item 2.1 asked two questions with different owners. Removing two reads the house
> testing rule already forbids only applies that rule, so that run could answer it, and this item is
> that half, points 2 and 3 of 2.1's draft. Keeping the system's tools is an exception to core
> doctrine, and only the owner can grant one. **Item 2.1 now asks only that:** whether the test may
> keep using `git`, `/bin/sh` and the system's command folders, failing rather than skipping where
> one is missing, or whether the test leaves `pytest tests/`. 2.1's heading still names all three
> reads, and its "keep all three" and "keep the history read too" overrides are now overrides of
> this item.
- **Lands in:** `nfdr.md` § 9, the bullet on the fresh-clone test, and a new Review Note. The test
  change itself is the delivery tier's.
- **Drafted into the records:** nothing yet. The records carry this only as points 2 and 3 of item
  2.1's draft. On "confirm", § 9's bullet says the test reads neither a commit of the repository's
  history nor the files under `data/`. Until the test changes, it says both reads are still in the
  test and have to come out. When the test changes, the bullet drops "It clones the commit the
  checkout is on, not the working tree" and the warning that a run before a commit checks the last
  commit's README.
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
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write these records

None.
