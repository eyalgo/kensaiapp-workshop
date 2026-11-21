# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 18
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:** None. This run gave no answer, so no answer rests on an outside source.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **3.1 — The suite runs QC-48's timed run, which § 10 gates once, at implementation** — The owner
  has already answered it. Its **Answer** slot reads "(a). The owner, 2026-11-21", and it landed in
  commit `c2973e87`, the commit that opened this companion. A filled slot is an answer already given,
  so it stays exactly as written. The answer: the timed run leaves the suite and runs where NFDR § 10
  says, once, at `development-implementation` on the owner's machine. The suite keeps the tests of
  the harness's own logic that do not depend on the machine's speed, and no test in the suite
  asserts a speed. How the records say it is left to `product-architecture`.

  The fold has not run on it yet. No commit has touched the NFDR since `c2973e87`, and NFDR
  version 18's § 10 row for QC-48 (`docs/nfdr.md:770`) still reads as it did when the item was
  raised. So `product-architecture` has a real answer to fold.

  The item sits under § 3, *Raised from downstream*, and the header's slot labels are
  **Answer** / **Confirm-or-override**. Its **Answer** slot is the owner's, already filled. Filled
  slots skipped: 1. Open slots left for another seat: 0. Sections 1 and 2 hold no items.

  **Not raised on the records.** With no open item to decide, this run did not walk the records for
  changes no item raised, and it raises nothing on them. One note for the fold: the owner's answer
  changes what the suite holds, not only the records. `tests/integration/test_timed_run.py` will still
  run the timed measurement at every gate until a change removes those tests. The records can say
  where the measurement runs, but the test file changes only through the delivery tier.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
