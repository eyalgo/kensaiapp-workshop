# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  one judgment it made, that the UXD is owed a change, rests on the owner's answer in item 3.1, the
  design language (version 10) and the UXD (version 7).

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **3.1 — The owner sees the right panel as not straight, and the design language turns both
  columns** — its **Answer** slot is already filled with the owner's own answer, given through
  `companion-answer` on 2026-12-25: "Straight. The left panel column stands straight too, so both
  columns match." A filled slot is an answer already given, so this run left it exactly as it is.
  It is not yet folded, so `product-design` is owed a run to fold it.

## Companions opened

- **products/ka-desk/docs/UXD_open_issues.md** — **opened** — companion to `UXD.md`, landed in commit `6a65ea43`

  Why: once `product-design` folds the owner's answer to 3.1, the design language says no panel
  column turns at any window width. The UXD would then contradict it in three places, and the UXD is
  a document the design language must agree with. These are its VARIANCE dial reasoning (line 57,
  "two columns of panels that turn toward the centre … the depth and the turned panels take it well
  past a flat grid"), UX-A11 (line 475, "The turned columns flatten") and UX-A5 (line 469, "or turned
  column"). A change spec read cold could build a turn just to satisfy UX-A11. The last round's
  report said both the VARIANCE row and UX-A11 would be owed a change if the owner straightened the
  left column (`self_answer-13.md`), and the owner now has. I checked whether the UXD also records the
  departure itself in § 9 or RN-29. It does not, and it should not need to: the clouds left out at the
  owner's request (RN-14) are recorded only in the design language, so this departure goes there in
  the same way. The item sits under *choices to confirm*, with its slot left open for the next round.
  I nearly did not raise it, since the PM's item said no other document has to be written. What
  tipped me is that the UXD's lines state a requirement about turned columns, not just a description
  of the reference, and a stale requirement costs every reader after it.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk UXD`
