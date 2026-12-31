# Self-answer report — ka-desk's functional design requirements

This run found nothing to decide. The owner had already answered every item in the companion, so the
next step is for the producing run to fold those answers into the functional design requirements
(FDR).

## Header

- **Companion:** `products/ka-desk/docs/fdr_open_issues.md`
- **Document:** `products/ka-desk/docs/fdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-31
- **Sources re-read:** None. No answer was given this run, so nothing rested on a source outside this repository.
- **Inputs read:** FDR Settled (14) · PRD Settled (11) · SRS Settled · SDD Settled · FDR companion no Status line
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

Five filled slots were skipped. Each holds the owner's ruling of 2026-12-30, marked "(owner's answer)",
written when the companion was opened in the commit `0c194ca2`. Sections 1 and 2 read "None", so they
held nothing to skip.

- **3.1 — A view of one instance is now in scope** — the **Answer** slot is already filled with the owner's answer.
- **3.2 — *Running now* is no longer a part** — the **Answer** slot is already filled with the owner's answer.
- **3.3 — Only the change's own walk is followed and stopped** — the **Answer** slot is already filled with the owner's answer.
- **3.4 — The header says both states** — the **Answer** slot is already filled with the owner's answer.
- **3.5 — A stone's state is drawn by colour and ball only** — the **Answer** slot is already filled with the owner's answer.

**This run raised nothing on the FDR, and that was a decision.** The run compared the PRD's change
from version 8 to version 11 (commits `259f8475` to `c353abc6`) against the five items. Each change
lands on one of them, with one exception. The PRD's gate now names a further gap: the journey server
gives only the steps a walk is on now, not the whole chain of a running change. That gap bears on
R-105 and on the example of a change on its fourth of seven steps. It falls under rules the FDR
already has: R-68 says a part needing what the server does not give is not offered, and R-21 says a
part keeps its place and says it cannot be shown yet. Item 3.2 already names R-105 among the places
the fold must change. The companion's own note asks the producing run to look for clashes beyond the
five items. A sixth item would ask the same thing with a narrower scope, and its unanswered slot would
keep the FDR open for one more round. One fact would have tipped it: an FDR rule that asked for the
whole chain with no gate in front of it. R-68 is that gate.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr ka-desk`
