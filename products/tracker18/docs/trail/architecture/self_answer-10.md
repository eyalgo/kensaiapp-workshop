# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 7
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  companion, the NFDR's § 9 and Review Notes RN-12 to RN-16, the earlier self-answer reports 8 and 9,
  `products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1, the test file, and the pinned core's
  `testing_doctrine.md`, `CROSS_ROLE.md` and `empty_home.py` were all read where they are.

## Items worked

None this run. The one open item, 2.1, is left for you (below).

## Left for the owner

### 2.1 — May the fresh-clone test keep using the system's own `git`, `/bin/sh` and command folders?

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** Keeping these reads would be an exception to a rule in core doctrine, and only you can
  grant one. The rule is `testing_doctrine.md` § *A test reads nothing of the machine it runs on*. It
  binds "every layer, in every language, in every instance and every product", it names "the
  system's own tools" as something a test may not depend on, and it gives a product no way to opt
  out. Doctrine is yours: "Doctrine is user-owned; role-level override of doctrine is not permitted"
  (`<CORE>/roles/CROSS_ROLE.md` § 3). There are two more things I can point to and cannot settle for
  you. You made this rule stricter on 2026-10-29 (the rule's own text says so). And the one exception
  these records already carry, the end-to-end layer's, you granted yourself, writing "A." in that
  slot (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). Granting a second exception
  in your seat would do on your behalf the thing you kept for yourself the first time.

  This is the fourth round to leave this item for you, after reports 7, 8 and 9. I checked whether
  anything had moved since report 9, and nothing had. No commit has touched the test or these
  records since that round. The pinned core's rule still names no exception, and `empty_home.py`
  still carries no Selenium cache. So another round in your seat will reach the same place. The item
  closes when you write in its slot.

  *Check 2, the draft.* It holds, for the reason it gives. The README's commands mean something only
  when a real `git` and a real shell run them. Faking every process the test starts, which is what
  the rule asks instead, would check a stand-in for the commands, not the commands. There is one case
  the draft does not state. The exception has to cover the whole test file, not only its main case.
  The stand-in cases also start the system's tools: `_stand_in_source` builds its repository with
  `git`, and `_stand_in_run` goes through `run_fresh_clone`, which runs `/bin/sh`
  (`tests/integration/test_fresh_clone.py:452-472`, `:293`). Item 2.2's change also builds the
  test's clone source with `git`, in a folder the test makes. That use of `git` is the same tool,
  not a new kind of read.

  *Check 3, what it would contradict.* Nothing settled. The suite already needs `git` and a Git
  repository through QC-47, carried from tracker17 in its fail-not-skip form. The product supports no
  Windows (tracker17's ADR-0009, carried by ADR-0001), so `/bin/sh` is there wherever it runs. It
  agrees with item 2.2's answer: that answer removes two reads and adds no new kind. § 10 gains no
  row, because the test verifies no QC (RN-14), and no ADR is replaced.

  *Check 4, the failure paths.* **Absent:** the file has no skip. A missing `git` or `/bin/sh` makes
  the process start fail, so the test fails. A command folder that does not exist is left off `PATH`
  (`commands_environment`, lines 119-132), and the test fails if the README's commands then need
  something only that folder held. **Stale:** a tool that behaves differently on the next machine is
  exactly the risk the rule names. Accepting it means a failure there points at the machine, not at
  the README. That cost belongs to whoever grants the exception, which is one more reason it is
  yours. **Concurrent:** unchanged by this item. The address check at `127.0.0.1:8018` already fails
  a second run at the same time. **Refused:** if you turn this down, the test leaves `pytest tests/`.
  It becomes an owner-run check beside `python3 tests/timed_run.py`, or it is deleted and FR-4 is
  left to your AC-1 run-through. Either way, a change that edits the README's commands goes unchecked
  unless someone runs the check by hand.

  What would have tipped me to answer it myself: a line from you, anywhere these records or this
  instance's doctrine can be read, saying that a product may grant itself this kind of exception. I
  found none.
- **The answer I would have given:** confirm, with one addition. Accept the system's own `git`,
  `/bin/sh` and command folders as an exception for `tests/integration/test_fresh_clone.py` as a
  whole, its stand-in cases included, with the test failing, not skipping, where one is missing.
  That is the form of the end-to-end layer's exception and of tracker17's QC-47. It covers the tools
  only. The history and `data/` reads are item 2.2's, and the last round confirmed taking them out.
  To give this answer, write `confirm` in item 2.1's slot. To refuse it, write
  `override: move the test out of pytest tests/` or `override: delete the test`.

## Skipped

- **2.2 — The fresh-clone test stops reading the repository's history and the operator's saved tasks** — already answered: its slot was filled by the last round (`products/tracker18/docs/trail/architecture/self_answer-9.md` § 2.2), and `product-architecture` has not folded it yet.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
