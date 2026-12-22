# Self-answer report — ka-desk UX Design Specification

This report records the stand-in's decision on the experience companion and the reasoning the next document-writing run must preserve.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None outside this repository underpins the product decision. The owner's answer was re-read at `products/ka-desk/docs/trail/prd/cycle-8.md:L47` and checked against `products/ka-desk/docs/PRD.md:L323-L346`.

## Items worked

### 2.1 — Align the visual baseline and attention motion with PRD version 8

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Confirm the proposed correction. The owner already settled both the reference baseline and quieter continuing background motion (`products/ka-desk/docs/trail/prd/cycle-8.md:L47`). This is alignment within the Chief Design Officer's experience document, not another visual preference decision.
  The product requirements carry that answer into the expected reference baseline, soft water edges, permitted improvements and attention motion (`products/ka-desk/docs/PRD.md:L191-L196,L323-L346`).
  The experience document instead forbids soft glow, blur and colour fade, and demands another owner decision for departures (`products/ka-desk/docs/UXD.md:L421-L431`). Its attention rule states relative prominence without requiring other animations to become quieter while continuing (`products/ka-desk/docs/UXD.md:L387`).
  Therefore the proposed correction has both the right conclusion and the right reason. Its propagation includes the direction's repeated approval wording and review note, as well as the interaction rule (`products/ka-desk/docs/UXD.md:L50-L52,L421-L431,L576-L579`).
  The technical requirements already carry the same motion and baseline requirements (`products/ka-desk/docs/SRS.md:L171-L174,L272`). The architecture leaves visual values to the design run while applying those requirements (`products/ka-desk/docs/SDD.md:L209-L215`). No animation value or rendering choice is decided here.
- **Failure paths checked:** With no waiting item, or only an unavailable-kind notice, do not manufacture attention; the existing empty and partial-information rules distinguish those cases (`products/ka-desk/docs/UXD.md:L359,L387`). With several waiting items, the existing stable order chooses the leading item (`products/ka-desk/docs/UXD.md:L392`).
  When the server is absent or a reading is stale, preserve the old-reading words and withdrawn actions; quieter motion does not imply fresh data (`products/ka-desk/docs/UXD.md:L333-L348,L389`). A refused move remains a refusal (`products/ka-desk/docs/UXD.md:L376`).
  Pause and live reduced motion retain precedence, including when attention arrives or remains present; words still carry state (`products/ka-desk/docs/UXD.md:L388,L396,L412`). This confirms the proposal's explicit exception rather than adding a new motion policy.
- **Scope of confirmation:** The correction is proposed in the companion, not already folded into the experience document (`products/ka-desk/docs/UXD_open_issues.md:L37-L42`). The owner still judges the running app; this confirmation grants no visual sign-off (`products/ka-desk/docs/PRD.md:L191-L196`).

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot or item assigned to another actor was present in the companion (`products/ka-desk/docs/UXD_open_issues.md:L29-L46`, read 2026-12-05).

## Companions opened

- **products/ka-desk/docs/SRS_open_issues.md** — **opened** — companion to `products/ka-desk/docs/SRS.md`, landed in commit `7b05240708e0d506c1db015889f553abb6102252`

The technical requirements' final question claims the experience still lacks role gating and the resting exception (`products/ka-desk/docs/SRS.md:L346`). Both are present in the current experience rules (`products/ka-desk/docs/UXD.md:L359-L361,L375,L394`).
This meets the prompt's ground, "A fact in it is now false": keeping the warning would direct another run to reconcile a contradiction that the cited text no longer contains. The new choice asks the Chief Technology Officer to remove that warning, leaving the independent run-discovery question intact (`products/ka-desk/docs/SRS.md:L344`). Its answer slot remains open for the next answer run (`products/ka-desk/docs/SRS_open_issues.md:L29-L35`).

The companion's single-file commit was checked with `git show --stat 7b052407`: it reports only `products/ka-desk/docs/SRS_open_issues.md`, with 39 insertions. This finding came from reading a sibling document, not from routing the experience item's answer elsewhere.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk SRS`
