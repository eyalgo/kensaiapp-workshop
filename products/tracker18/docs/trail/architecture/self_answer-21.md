# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** None. This run gave no answer, so no answer rests on a source outside this
  repository.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **3.1 — The end-to-end browsers come from an image, not from the machine's own installs** — the
  owner already filled the **Answer** slot on 2026-11-20 with their ruling, so this run left it as it
  stands. The ruling has three parts. Chrome, Edge and Firefox come from a container image that
  carries the released browsers and their drivers. Safari stays the Mac's own. Edge is kept only if
  its image sets up without trouble, Apple-silicon Macs included, and whether it does is for the
  records to measure and state. That measurement, and the rewriting of ADR-0005 and the records
  under it, is `product-architecture`'s work on its fold, not a slot this run writes.

  I read the companion whole, ADR-0005 whole, the NFDR's header and SRS NFR-11 and NFR-13. I found
  nothing the records are owed beyond what this item already asks, so I raised no item. Two points
  for the fold, which belong to the ruling and are not new items. First, NFR-11 asks for the
  browser release current on the day the suite runs, and for a pass with the network off. An image
  has to meet both: it must be refreshed to stay current, and it must already be on the machine
  before the offline run. Second, if Edge is dropped, the item already says the PRD's and the SRS's
  browser lists narrow on their own companions. That depends on a measurement nobody has made yet,
  so no companion is opened on them now.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
