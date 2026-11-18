# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 5
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  test file, the NFDR, the SRS, the earlier trail rounds, tracker17's NFDR and its trail, and the
  pinned core's `testing_doctrine.md` and `empty_home.py` were all read where they are.

## Items worked

None this run.

## Left for the owner

### 2.1 — The fresh-clone test reads two things the house testing rule forbids, and no one has accepted them as an exception

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** Accepting any of these reads means relaxing a rule in core doctrine for one product's
  test, and only you may do that.

  *Whose it is.* The rule is `testing_doctrine.md` § *A test reads nothing of the machine it runs
  on*. It says of itself that it "holds on every layer, in every language, in every instance and
  every product", and it names no way for a product to opt out. A product record that accepts a
  read the rule forbids is not applying the rule. It is relaxing it. Doctrine is yours, and "role-level
  override of doctrine is not permitted" (`<CORE>/roles/CROSS_ROLE.md` § 3). There are two more
  grounds I can name and cannot settle. First, you made this exact rule stricter on 2026-10-29,
  "after the rule, written down only as a note to the model, was broken again" (the doctrine's own
  words). Granting an exception to it in your seat would undo a stance you took on purpose. Second,
  the one exception these records already carry, layer 5's, was put to you and you answered it
  yourself (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1, answer "A"). Its core half
  is still not in the pinned core: `empty_home.py` is still version 1.1.0, and the doctrine section
  still names no end-to-end exception. So whether a product-level exception belongs in the product's
  records or in core doctrine is still open, and that is your call too. The earlier round that raised
  this item reached the same seat (`products/tracker18/docs/trail/architecture/self_answer-6.md`,
  § *Raised on this document*). The slot stays open.

  *Why it is not split.* I looked at answering part of it myself, because turning down a read just
  applies the rule, and that needs no one's permission. But that part only matters as an input to
  your decision about the third read. It removes options from your choice and does not make the
  choice. The prompt says such a fact belongs in the answer I hand you, not in an item of its own
  (`prompts/rich.md` § *What is not a split*). So it is all below, as plainly as I can put it.

  *What is wrong with the draft (check 2).* Three things.
  1. **One of its reasons does not hold.** It says the rule's remedies "do not reach this test",
     because building a repository in a temporary folder "would check a copy the test made, not the
     one a stranger clones". That is true of the tools and not of the history. The test does not
     clone what a stranger clones either. `_clone` clones the local repository at `rev-parse HEAD`,
     not the public address. The test's own stand-in cases already build and commit a repository in
     `tmp_path` and clone that (`_stand_in_source`). Built from the product's files as they stand
     beside the test, that copy differs from the current one in only one way: it holds the edit in
     hand. That is better, not worse, and it removes the stale case § 9's bullet has to warn about.
  2. **It counts two forbidden reads, and there are three.** The main test reads every file under
     the product's `data/` folder before and after the run (`_data_state(PRODUCT_ROOT / "data")`),
     to check the run left it alone. `data/` is the operator's own saved tasks. It is ignored by Git
     (QC-47), so it is neither committed beside the test nor made by it, and the section's opening
     sentence allows only those two. It is not one of the three reads the section names one by one,
     so I am reading it from the headline rule, and I say so. Neither the item nor § 9's bullet
     names it.
  3. **It treats two different reads as one decision.** The system's own tools, `git`, `/bin/sh` and
     the system's command folders, are what this test exists to check. The README's commands only
     mean something when a real `git` and a real shell run them. The history and the saved data are
     not: the test can stop reading both and check exactly what it checks now.

  *What it would contradict (check 3).* Accepting the tools read contradicts nothing settled.
  tracker18's suite already needs `git` on the path and a Git repository, because tracker17's QC-47
  carries with the owner's-seat "fails rather than skips" (tracker17's NFDR QC-47 and RN-28;
  tracker17's `trail/architecture/cycle-10.md` § 3.2). The product supports no Windows (tracker17's
  ADR-0009, carried by ADR-0001), so `/bin/sh` is on every system it runs on. Turning down the history
  read changes no record. It changes the test, which is the delivery tier's, and § 9's sentence that
  the test "clones the commit the checkout is on, not the working tree" then goes.

  *Failure paths (check 4), on the answer below.* **Absent:** no `git`, no `/bin/sh`, or a copy
  that is not a Git repository makes the test fail, not skip, as QC-47's does. **Stale:** with the
  history read gone, the test checks the edit in hand, so a run before a commit no longer checks the
  last commit's README. One gap stays: what a stranger actually clones is the public repository's
  branch, and no form of this test reads that. That stays the owner's AC-1 run-through.
  **Concurrent:** the fixed address `127.0.0.1:8018` is still checked first, and the test still fails
  when something answers there. Dropping the `data/` comparison loses nothing the test needs, because
  `first_line_findings` already fails a run whose tracker names a data folder outside the clone.
  **Empty:** a README with no clone block, or with two, still fails `part_three_findings`.
  **Refused:** if you turn down the tools read too, the test cannot stay in `pytest tests/`. The
  draft's override then applies: make it an owner-run check beside `python3 tests/timed_run.py`, or
  delete it and leave FR-4 to the AC-1 run-through. I would not take either, because the README's
  commands then go unchecked on every change that edits them.

  I was close to writing the override into the slot myself. What stopped me is that the half I would
  accept is the relaxation, and the halves I would turn down are only worth writing down as part of
  that one call.
- **The answer I would have given:** override: accept one of the three reads, and turn down two.
  (1) Accept the test's dependence on the system's own tools, `git`, `/bin/sh` and the system's
  command folders, as this one test's exception to `testing_doctrine.md` § *A test reads nothing of
  the machine it runs on*. The test fails, and does not skip, where one is missing, in the form you
  gave layer 5's exception and the form tracker17's QC-47 carries. (2) Turn down the read of a commit
  of the repository's history. The test builds its clone source in a folder it makes, from the
  product's files as they stand beside it, committed in a repository it makes, as its own stand-in
  cases already do, and clones that. One way to pick the files is the set `git ls-files --cached
  --others --exclude-standard` lists under the product root. That is the delivery tier's to choose,
  and it needs only the repository QC-47 already requires. (3) Turn down the read of the operator's
  saved data under `data/`. Drop the before-and-after comparison, because the first-line check
  already covers the case it guards. On this answer, § 9's bullet names the one accepted dependence
  and drops "it clones the commit the checkout is on". RN-14 says you accepted the tools read and
  turned down the other two. The test change is a delivery-tier change. § 10 gains no row, and no ADR
  supersedes. Until the test changes, the bullet should say the two turned-down reads are still in
  it and are owed out.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
