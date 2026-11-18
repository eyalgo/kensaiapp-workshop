# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 6
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  test file, the NFDR's § 9 and its Review Notes, the earlier self-answer report 7, the product's
  `.gitignore`, `persistence/saved_data.py`, the two tests that hold `DEFAULT_LOCATION`, and the
  pinned core's `testing_doctrine.md` and `check_test_isolation.py` were all read where they are.
  `check_test_isolation.py --all` was also run over this instance, and it reported no hits.

## Items worked

### 2.2 — The fresh-clone test stops reading the repository's history and the operator's saved tasks

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** This is the half of item 2.1 I could answer, moved out into its own item, 2.2. The other
  half, whether the test may keep using the system's tools, stays in 2.1 and is left for you (below).

  *Why I split it when the last round did not.* The last round kept 2.1 whole. It said turning down
  two reads only fed your decision on the third. I read it differently. Removing a read the house
  rule forbids is not a premise of your call. It is the rule applied, and it lands on its own: the
  test changes, and § 9's bullet changes, whatever you decide about the tools. The prompt's three
  conditions for a split hold. (1) The halves stand apart. Removing the history and `data/` reads
  holds whether you keep the tools read, move the test out of the suite, or delete it. In the last
  case the change is simply not needed. (2) They have different owners. Granting an exception to core
  doctrine is yours alone (`<CORE>/roles/CROSS_ROLE.md` § 3: "role-level override of doctrine is not
  permitted"). Declining one asks nobody for anything. (3) I hold an answer to this half that has
  been through all four checks, below. What would have tipped me back to the last round's view is a
  reason you might want either read kept. I found none. The records already show neither read is
  needed, and you tightened this rule on 2026-10-29.

  *The draft (check 2).* 2.1's draft points 2 and 3 are right, and for the reasons they give, which
  the producing run checked against the test file at NFDR version 6 (RN-15). I confirm them and add
  four things the draft did not cover.
  1. **How to pick the copy's files without reading history.** Use the files that
     `git ls-files --cached --others --exclude-standard` lists, or a walk that skips what `.gitignore`
     ignores. Reading the index is not reading a commit. Which one is the delivery tier's choice.
  2. **The saved-tasks guard has three checks, not one.** The draft names `first_line_findings` only
     (`tests/integration/test_fresh_clone.py:144`). `page_findings` also fails a first-run page that
     lists a project (line 158), which is what a tracker reading your saved tasks would show when
     there are any. And `main` is held to `DEFAULT_LOCATION` by `tests/unit/test_address.py:26` and
     `tests/integration/test_saved_data.py:224`, the product's own `data/` folder. So the case of a
     tracker that prints the right folder and writes elsewhere is covered too.
  3. **What a copy of the product folder misses.** The product reads nothing outside its folder today
     (`persistence/saved_data.py:25`; ADR-0007). If a later change makes it read a file elsewhere in
     the repository, a copy of the product folder alone fails where a stranger's clone works. The copy
     should then take its files from the repository root, which the same listing gives.
  4. **Nothing catches the read coming back.** I ran `check_test_isolation.py --all` over this
     instance and it reported no hits, this test included. It catches a commit hash written into a
     test, and this test reads `HEAD` while it runs. So once the read is removed, § 9's bullet must not
     claim a hook guards against it. This is also a gap in core doctrine.
     `testing_doctrine.md` § *A test reads nothing of the machine it runs on* has a table that says
     the commit-time check covers "a commit of the repository's history". That is true only of a
     hash written into the test. No companion template names core doctrine, so this run opened
     nothing for it and records it here.

  *What it would contradict (check 3).* Nothing settled. The change is to the test, which is the
  delivery tier's. § 9's bullet and a new Review Note follow it. § 10 gains no row, because the test
  verifies no QC (RN-14), and no ADR supersedes. It also contradicts nothing in 2.1's remainder. That
  question is only about the tools read, and this half reads no tool.

  *Failure paths (check 4).* **Absent:** point 3 above. **Stale:** the test checks the edit in hand,
  not the last commit. It still does not check the public repository's branch, and that stays with
  your AC-1 run-through. **Concurrent:** the copy is taken once, at the start, so an edit made during
  the run is not in it. That is the same as a clone taken at that moment. The address check at
  `127.0.0.1:8018` is unchanged. **Empty:** a product folder with no
  files makes a repository with nothing to commit, so the build fails and the test fails, as a clone
  that fails does now. **Refused:** covered under the split, above.

  The slot on 2.2 stays empty. The prompt's rule is that a run which raises an item leaves its slot
  for the next round, so this answer is reasoning, not yet a decision folded into the records.

## Left for the owner

### 2.1 — The fresh-clone test reads three things the house testing rule forbids, and no one has decided which of them it may keep

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** After the split, 2.1 asks one thing. May this test keep using the system's own `git`,
  `/bin/sh` and command folders, as an exception to `testing_doctrine.md` § *A test reads nothing of
  the machine it runs on*? Its other two reads, the repository's history and the saved tasks under
  `data/`, moved to item 2.2 and were answered there (above). 2.1's heading still names all three,
  and I may not edit it, so 2.2's opening note says what 2.1 now asks.

  An exception to core doctrine is yours alone. That is the ground, and it is the same one the last
  round named: "role-level override of doctrine is not permitted" (`<CORE>/roles/CROSS_ROLE.md` § 3).
  You tightened this rule on 2026-10-29. The one exception these records already carry, layer 5's,
  you answered yourself (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). The rule
  gives no way out for this test except faking every process it starts. That would check a stand-in
  for the README's commands, not the commands. So the choice is between an exception and taking the
  test out of `pytest tests/`, and both are yours to make.

  *Check 2.* The draft's point 1 holds, for the reason it gives: the README's commands mean something
  only when a real `git` and a real shell run them. *Check 3.* Keeping it changes no settled fact. The
  suite already needs `git` and a Git repository through QC-47, which fails rather than skips. The
  product supports no Windows (tracker17's ADR-0009, carried by ADR-0001), so `/bin/sh` is there
  wherever it runs. *Check 4.* **Absent:** a missing `git` or `/bin/sh` fails the test rather than
  skipping it. A command folder that is missing is left off `PATH`, and the test fails if the
  README's commands then need it. **Refused:** if you turn this down, the test leaves the suite.
  It becomes an owner-run check beside `python3 tests/timed_run.py`, or it is deleted. Either way, a
  change that edits the README's commands goes unchecked unless someone runs the check by hand.
- **The answer I would have given:** confirm. Accept the test's use of the system's own `git`,
  `/bin/sh` and command folders as this one test's exception, and have it fail, not skip, where one
  is missing. That is the form of layer 5's exception and of tracker17's QC-47. This answer covers the
  tools read only, because the history and `data/` reads are item 2.2's. A "keep all three" or "keep
  the history read too" from you is now an override of 2.2.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
