# Self-answer report — PRD.md

## Header

- **Companion:** products/tracker18/docs/PRD_open_issues.md
- **Document:** products/tracker18/docs/PRD.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.4.0
- **Date:** 2026-11-23
- **Sources re-read:** None. This run gave no answer in a slot. The one change it raised rests on
  the owner's ruling as item 4.1 quotes it, and on the finish line's own text, both inside this
  repository and both read at the files themselves.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **4.1 — The automated checks run in Safari's engine, headless WebKit, not in the released Safari** —
  its **Answer** slot was already filled when this run began, with the owner's own words of
  2026-11-23: "Use WebKit." A filled slot is an answer already given, so this run left it as it
  stands. It is waiting for `product-prd` to fold it.

## Companions opened

- **system/projects/tracker18/finish_line_open_issues.md** — **opened** — companion to
  `finish_line.md`, landed in commit `075ecb7f`

  **Why.** The finish line's paragraph *Where each bar is checked* restates the PRD's browser bar:
  every automated check passes in Chrome, Firefox and, on a Mac, Safari, "at the release of each that
  is current on the day of the check" (`system/projects/tracker18/finish_line.md`, lines 45 to 48).
  The owner ruled on 2026-11-23 that the Safari leg runs in headless WebKit instead, and item 4.1
  carries that ruling to the PRD. The PM raised it on the PRD, SRS, SDD, FDR and architecture
  companions, but not on the finish line, and item 4.1 does not name the finish line either.
  `product-prd` folds the PRD and no other file, and the finish line had no companion, so nothing
  would have carried the change there. Left alone, once the PRD folds, the finish line would ask for
  a check in the released Safari that no suite drives, and that bar could not pass. This is the
  prompt's case of something upstream having moved that the document has not seen.

  **What was raised.** One choice to confirm, 2.1, its slot left at its placeholder for the next
  round. It proposes that every automated check passes in the current release of Chrome and of
  Firefox and in headless WebKit, in place of the released Safari. Safari stays a supported browser
  on a Mac, and the owner may still make their own calls in it. The item asks that the finish line's
  wording follow whatever the PRD's fold settles on. It names one case the ruling does not settle:
  headless WebKit's version comes from the browser-engine library, so "current on the day of the
  check" does not read the same way for it. That is the PRD's to state. The terminus itself does not
  move.

  **Why no item was raised on the PRD itself.** Item 4.1 already carries the whole change to the
  PRD, the version line and § Success Metrics both, and its draft leaves § UX Notes as it stands.
  The version question above is one the PRD's fold of 4.1 will meet in writing that sentence, so it
  needs no second item.

  The PRD's own fold should run first, since the finish line's paragraph restates the PRD section
  that fold changes. The order of the launchers below follows that.

## Launchers owed

- **products/tracker18/docs/PRD.md** — `<CORE>/launchers/skill/launcher.sh product-prd tracker18`
- **system/projects/tracker18/finish_line.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 finish_line`
