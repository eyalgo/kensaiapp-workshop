# Self-answer report — ka-desk architecture

## Header

- **Companion:** `products/ka-desk/docs/architecture_open_issues.md`
- **Document:** `products/ka-desk/docs/adr/` and `products/ka-desk/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-31
- **Sources re-read:** None. No answer was given this run, so none rested on a source outside this
  repository.

The companion was opened on 2026-12-31 by a CPO session, not by a producing run, after the PRD moved
from version 8 to version 11. Both of its items sit under § 3, raised from downstream, and both
**Answer** slots already hold the owner's rulings of 2026-12-30, each marked "(owner's answer)". So
this run had nothing to decide. Both answers are waiting for `product-architecture` to fold them into
the NFDR and, where needed, the decision log.

The run checked the citations the two answers rest on, and every one exists. `trail/prd/cycle-11.md`
§ 2.1 holds the owner's choice that *Running now*'s content moves beside the change in flight.
`trail/prd/cycle-9.md` § 4.1 and § 4.2 hold the instance screen and the exclusion of on-calls.
`trail/prd/cycle-10.md` § 2.2 and § 2.3 hold what a stone on the instance screen shows and the screen's
own success bar. `PRD.md` reads version 11, and its § Core Features carries both *Every journey move
from the screen* and *The instance screen*. The places item 3.1 names exist in the NFDR: QC-1, QC-3 and
QC-37, at § 1.1 and § 7. The NFDR still lists PRD Settled (8) among its inputs, which is the lag this
companion was opened to close.

No change was raised on this companion. The only lag the run found is the move from PRD version 8 to
version 11, and items 3.1 and 3.2 already carry it. Both items also tell the producing run to look for
other clashes, so a third item asking the same thing would make the owner answer the same question twice.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **3.1 — ka-desk stops only the change's own walk** — the **Answer** slot was already filled with the
  owner's ruling of 2026-12-30 (`trail/prd/cycle-11.md` § 2.1). A filled slot is an answer already
  given, and this run leaves it as written.
- **3.2 — A screen for one instance reads several projects** — the **Answer** slot was already filled
  with the owner's rulings of 2026-12-30 (`trail/prd/cycle-9.md` § 4.1–4.2, `trail/prd/cycle-10.md`
  § 2.2–2.3). A filled slot is an answer already given, and this run leaves it as written.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
