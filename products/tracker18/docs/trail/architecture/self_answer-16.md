# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** None. This run decided no item, so no answer it gave rests on an outside source.

## Items worked

None this run. The companion has one item, 3.1, and its Answer slot was already filled by the owner
before this run started. Nothing was left open for this run to decide.

## Left for the owner

None this run. The one call that was the owner's, item 3.1, has been answered by the owner.

## Skipped

- **3.1 — The `.behave/` browser build is past two Critical Chrome sets, and no Playwright release
  fixes both: which QC-40 path does the owner take, by 2026-12-11?** — the Answer slot is already
  filled. The owner answered it: (a), a dated exception for Chromium 158.0.8127.18 against the
  Critical sets in Chrome's Stable posts of 2026-11-11 and 2026-11-17. It holds until the pin moves to
  a build that carries both sets, and no later than 2027-01-15. The owner's words are quoted in the
  slot (commit `47dce4b`). This run did not touch the slot. `product-architecture` has not folded the
  answer into `nfdr.md` yet, so the decision log and constraint set are owed that run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
