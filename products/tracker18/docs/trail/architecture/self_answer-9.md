# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 7
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  test file, the NFDR's § 9 and Review Notes RN-14 to RN-16, the product's README, the earlier
  self-answer reports 7 and 8, and the pinned core's `testing_doctrine.md` and `empty_home.py` were
  all read where they are. One behaviour of `git ls-files` was checked by running it in a throwaway
  repository, removed afterwards.

## Items worked

### 2.2 — The fresh-clone test stops reading the repository's history and the operator's saved tasks

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The test should stop making both reads, as the draft says. I add one failure case the draft
  does not cover.

  *Whose it is (check 1).* Mine, in the owner's seat. The change lands in `nfdr.md` § 9's bullet,
  which is this document, and in the test, which the delivery tier changes afterwards. Taking out a
  read that `testing_doctrine.md` § *A test reads nothing of the machine it runs on* forbids applies
  the rule. It commits no one to anything and asks no one for an exception. The other half of the
  original question, whether the test may keep using the system's tools, is item 2.1, and it stays
  yours (below). Self-answer report 7 kept the two halves together, and report 8 split them. I agree
  with the split for the reason report 8 gives: this half holds whatever you decide on 2.1. If you
  keep the tools, the test changes as drafted. If you move the test out of the suite, the owner-run
  check changes the same way. If you delete it, this change is not needed.

  *The draft (check 2).* It holds, for the reasons it gives. I checked each against the files.
  `_clone` reads `rev-parse HEAD` and clones the local repository at that commit, not what a stranger
  clones (`tests/integration/test_fresh_clone.py:182-193`). `_stand_in_source` already builds and
  commits a repository in a folder the test makes (lines 452-462). The main test reads every file
  under `data/` before and after its run (lines 491-505). `first_line_findings` fails a tracker whose
  saved data is outside the clone (line 135), and `page_findings` fails a first-run page that lists a
  project (line 153). So the test checks what it checks now without either read.

  *The addition (check 4, absent case).* The copy must take only files that are on disk when the test
  runs. The draft offers `git ls-files --cached --others --exclude-standard` as one way to list the
  files. That listing still names a file that was deleted from the working tree and not yet staged. I
  checked this in a throwaway repository: after `rm b`, the listing still printed `b`. A copy built
  from that listing alone would try to copy a missing file, and the test would fail for a reason that
  has nothing to do with the README. So the copy skips listed files that are not on disk, or it uses
  the other way the draft names, a walk that skips what `.gitignore` ignores, which has no such case.
  The choice between the two stays the delivery tier's. The copy also has to keep the product at
  `products/tracker18/` inside the repository it builds. The README's second command,
  `cd kensaiapp-workshop/products/tracker18`, and the first-line check's expected path ending,
  `products/tracker18/data`, both read that path. The stand-in cases already build it that way.

  *What it would contradict (check 3).* Nothing settled. § 10 gains no row, because the test verifies
  no QC (RN-14), and no ADR supersedes. The README still says a full test run needs a Git repository
  and `git` on the path (`README.md:157`), and that stays true after the change, because the copy is
  still built and cloned with `git`. That use of `git` is a tools read, which is 2.1's question. This
  answer adds no new one. It also does not contradict report 8's four additions. They are in the item
  as written, and this answer adds to them.

  *Other failure paths (check 4).* **Stale:** the run checks the edit in hand, not the last commit. It
  still does not check the public repository's branch, and that stays with your AC-1 run-through.
  **Concurrent:** the copy is taken once, at the start, like a clone taken at that moment. The address
  check at `127.0.0.1:8018` is unchanged. **Empty:** a product folder that lists no files gives a
  repository with nothing to commit, so the build fails and the test fails. **Refused:** covered
  under *whose it is*, above.

  What would have tipped me to leave this for you: a reason you might want either read kept. I found
  none in the records, and you made this rule stricter on 2026-10-29. Keeping either read would be an
  override here, and only you can make it.

## Left for the owner

### 2.1 — May the fresh-clone test keep using the system's own `git`, `/bin/sh` and command folders?

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** Keeping these reads is an exception to a rule in core doctrine, and only you may grant one.
  The rule is `testing_doctrine.md` § *A test reads nothing of the machine it runs on*. It names "the
  system's own tools" as something a test may not depend on, and it gives a product no way to opt
  out. Doctrine is yours, and "role-level override of doctrine is not permitted"
  (`<CORE>/roles/CROSS_ROLE.md` § 3). Two more grounds are ones I can name and cannot settle. You
  made this rule stricter on 2026-10-29, and granting an exception to it in your seat would undo that
  on your behalf. And the one exception these records already carry, layer 5's, you answered
  yourself (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). Reports 7 and 8 reached
  the same seat for the same reasons. Nothing in the pinned core has moved since: the doctrine section
  still names no exception, and `empty_home.py` still carries no Selenium cache.

  *Check 2.* The draft holds, for the reason it gives. The README's commands mean something only when
  a real `git` and a real shell run them. Faking every process the test starts, which is what the rule
  asks, would check a stand-in for the commands. *Check 3.* Keeping the reads changes no settled
  fact. The suite already needs `git` and a Git repository through QC-47, which fails rather than
  skips, and the README already tells the reader so (`README.md:157`). The product supports no
  Windows (tracker17's ADR-0009, carried by ADR-0001), so `/bin/sh` is there wherever it runs. It
  also does not contradict my answer on 2.2. That answer removes two reads and adds none. *Check 4.*
  **Absent:** a missing `git` or `/bin/sh` fails the test rather than skipping it. A command folder
  that does not exist is left off `PATH` (`commands_environment`, line 131), and the test fails if the
  README's commands then need it. **Refused:** if you turn this down, the test leaves `pytest tests/`.
  It becomes an owner-run check beside `python3 tests/timed_run.py`, or it is deleted and FR-4 is
  left to your AC-1 run-through. Either way, a change that edits the README's commands goes unchecked
  unless someone runs the check by hand.
- **The answer I would have given:** confirm. Accept the test's use of the system's own `git`,
  `/bin/sh` and command folders as this one test's exception, with the test failing, not skipping,
  where one is missing. That is the form of layer 5's exception and of tracker17's QC-47. It covers
  the tools only. The history and `data/` reads are item 2.2's, and this round confirmed taking them
  out.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
