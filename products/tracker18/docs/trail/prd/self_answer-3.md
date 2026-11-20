# Self-answer report — PRD.md

## Header

- **Companion:** products/tracker18/docs/PRD_open_issues.md
- **Document:** products/tracker18/docs/PRD.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** None. This run gave no answer in a slot. The one change it raised rests on
  the owner's ruling and on ADR-0008, both inside this repository, and both were read at the files
  themselves.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **4.1 — The supported browsers drop Edge: Chrome, Firefox and, on a Mac, Safari** — its
  **Answer** slot was already filled when this run began: "confirm", with the owner's words of
  2026-11-20, "If edge is too complicated to set-up, then we won't use it." A filled slot is an
  answer already given, so this run left it as it stands. It is waiting for `product-prd` to fold it.

## Companions opened

- **system/projects/tracker18/finish_line_open_issues.md** — **opened** — companion to
  `finish_line.md`, landed in commit `0f89c5f7`

  **Why.** Item 4.1's own *Where it shows* says the finish line restates the PRD's four browsers, in
  its paragraph *Where each bar is checked*, and that line still reads "Chrome, Edge, Firefox and
  Safari" (`system/projects/tracker18/finish_line.md`, lines 45 to 47). That is a fact now false: the
  owner dropped Edge on 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1),
  ADR-0008 records the measurement, and the SRS, the SDD and the FDR have each settled on three
  browsers since. `product-prd` folds the PRD and no other file, and the finish line had no companion,
  so nothing would ever have carried the change there. Left alone, the finish line names a check in a
  browser no suite drives, and that bar could never pass.

  **What was raised.** One choice to confirm, 2.1, its slot left at its placeholder for the next
  round. It proposes "three supported browsers: Chrome, Firefox and, where the machine is a Mac,
  Safari", and lets the owner make their own pass/fail calls "in any one of the supported browsers the
  machine has". The second wording covers the case the old "any one of the four" missed: a machine
  that is not a Mac cannot run Safari. The terminus itself does not move.

  The PRD's own fold should run first, since the finish line's paragraph cites the two PRD sections
  that fold narrows. The order of the launchers below follows that.

## Launchers owed

- **products/tracker18/docs/PRD.md** — `<CORE>/launchers/skill/launcher.sh product-prd tracker18`
- **system/projects/tracker18/finish_line.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 finish_line`
