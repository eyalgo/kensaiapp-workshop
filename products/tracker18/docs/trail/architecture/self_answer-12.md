# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 8
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** None. This run decided nothing, so no answer rests on a source outside this
  repository.

## Items worked

None this run. The companion's one item, 2.1, was already answered by you when this run reached it.

## Left for the owner

None this run.

## Skipped

- **2.1 — May the fresh-clone test keep using the system's own `git`, `/bin/sh` and command folders?** —
  its Confirm-or-override slot is already filled, by you, in commit `587d5c0`: "confirm", with your
  words quoted and the instruction to record the test in `nfdr.md` § 9 as a test above layer 1, not as
  an exception to a unit rule. A filled slot is an answer already given, so this run left it exactly as
  it stands. That answer confirms the draft's outcome (the test keeps the real tools and fails, never
  skips, where one is missing) but changes its framing: the draft called it an exception to
  `testing_doctrine.md` § *A test reads nothing of the machine it runs on*, and your answer says it is
  no exception at all, because real resources belong to the layers above layer 1. Carrying that framing
  into § 9 and its Review Note is the fold's work, on the `product-architecture` run owed below. One
  slot skipped as already filled; no item addressed to another actor; no open item outside this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
