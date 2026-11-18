# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 8
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  companion, the NFDR at version 8 (§ 9 and Review Notes RN-12 to RN-17), the decision log's index,
  self-answer reports 9 and 10, the test file, and the pinned core's `testing_doctrine.md`,
  `CROSS_ROLE.md` and `empty_home.py` were all read where they are.

## Items worked

None this run. The one open item, 2.1, is left for you (below).

## Left for the owner

### 2.1 — May the fresh-clone test keep using the system's own `git`, `/bin/sh` and command folders?

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** Keeping these reads would be an exception to a rule in core doctrine, and only you can
  grant one. The rule is `testing_doctrine.md` § *A test reads nothing of the machine it runs on*.
  It binds "every layer, in every language, in every instance and every product", it names "the
  system's own tools" as something a test may not depend on, and it gives a product no way to opt
  out (pinned core, lines 112-142). Doctrine is yours: "Doctrine is user-owned; role-level override
  of doctrine is not permitted" (`<CORE>/roles/CROSS_ROLE.md` § 3). The one exception these records
  already carry, the end-to-end layer's, you granted yourself
  (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). Granting a second one in your
  seat would do for you the thing you kept for yourself the first time.

  This is the fifth round to leave this item for you, after reports 7 to 10. I checked whether
  anything had moved since report 10. One commit has landed on these records since: the fold that
  made the NFDR version 8. It took the history read and the saved-tasks read out of the question and
  widened the draft to the whole test file, which is what report 10 asked for. Nothing else moved.
  The test file has had no commit since. The core rule in this run's pin still names no exception.
  No instance or project doctrine grants one, because neither has been written. So another round in
  your seat will reach the same place. The item closes when you write in its slot.

  *Check 2, the draft.* It holds, for the reason it gives. The README's commands mean something only
  when a real `git` and a real shell run them. Faking every process the test starts, which is what
  the rule asks instead, would check a stand-in for the commands, not the commands. At version 8 the
  draft covers the case report 10 found missing: the stand-in cases start the same tools.
  `_stand_in_source` builds its repository with `git`, and `_stand_in_run` goes through
  `run_fresh_clone`, which runs `/bin/sh` (`tests/integration/test_fresh_clone.py:452`, `:465`,
  `:293`). Nothing is missing from the draft now.

  *Check 3, what it would contradict.* Nothing settled. The suite already needs `git` and a Git
  repository through QC-47, carried from tracker17 in its fail-not-skip form. The product supports
  no Windows (tracker17's ADR-0009, carried by ADR-0001), so `/bin/sh` is there wherever it runs. It
  agrees with the answer to the last companion's item 2.2, folded at version 8: that answer removes
  two reads and adds no new kind, because building the clone source with `git` is the same tool.
  § 10 gains no row, because the test verifies no QC (RN-14), and no ADR is replaced. One thing you
  may want to weigh. The rule's text gives a product no exception, so an exception you grant lives in
  this product's NFDR and nowhere in the rule, just like the end-to-end layer's. A reader who opens
  only the rule will not see it. If you want it seen there, the rule itself would change, and that
  change is shared core's.

  *Check 4, the failure paths.* **Absent:** the file has no skip. A missing `git` or `/bin/sh` makes
  the process start fail, so the test fails. A command folder that does not exist is left off `PATH`
  (`commands_environment`, line 119), and the test fails if the README's commands then need
  something only that folder held. **Stale:** a tool that behaves differently on the next machine is
  exactly the risk the rule names. If you accept it, a failure there points at the machine, not at
  the README, and that cost is yours as the one granting it. **Concurrent:** this item does not
  change it. The address check at `127.0.0.1:8018` already fails a second run made at the same time.
  **Refused:** if you turn this down, the test leaves `pytest tests/`. It becomes an owner-run check
  beside `python3 tests/timed_run.py`, or it is deleted and FR-4 is left to your AC-1 run-through.
  Either way, nothing checks a change to the README's commands unless someone runs the check by hand.

  What would have tipped me to answer it myself: a line from you, anywhere these records or this
  instance's doctrine can be read, saying that a product may grant itself this kind of exception. I
  found none.
- **The answer I would have given:** confirm. Accept the system's own `git`, `/bin/sh` and command
  folders as an exception for `tests/integration/test_fresh_clone.py` as a whole, its stand-in cases
  included, with the test failing, not skipping, where one is missing. That is the form of the
  end-to-end layer's exception and of tracker17's QC-47, and since version 8 it is exactly what the
  draft says, so no addition is needed. It covers the tools only. The history and `data/` reads are
  already turned down. To give this answer, write `confirm` in item 2.1's slot. To refuse it, write
  `override: move the test out of pytest tests/` or `override: delete the test`.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
