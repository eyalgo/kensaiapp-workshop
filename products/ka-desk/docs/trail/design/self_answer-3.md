# Self-answer report — DESIGN.md

This report gives a recommendation for each design question whose decision remains the owner's. It records why neither answer was written into the companion.

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Inputs read:** DESIGN Draft (version 3); UXD Settled (version 4); PRD's approved-look and motion requirements; approved material rules, tokens and reference styles.
- **Sources re-read:** None. Neither recommendation rests on an external source's behaviour or a standards claim.

## Items worked

None this run.

## Left for the owner

### 1.1 — Should the water strokes keep the reference's soft edge or the written no-fade rule?

- **Bucket:** 1. Open issues
- **Verdict:** left for the owner
- **Why:** The owner reserved departures from the approved look, including its three reference screens (`products/ka-desk/docs/PRD.md:L319-L328`). The written rule forbids colour fade, while the reference applies a radial opacity mask (`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md:L33-L34`; `docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html:L30-L30`). The other references repeat that mask (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html:L30-L30`; `docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-resting.html:L30-L30`). Thus neither alternative preserves both approved inputs exactly. Choosing which yields is the reserved visual decision, rather than file housekeeping. The question has no independent half to split. DESIGN already exposes this conflict and calls hard clipping provisional, so the existing text supplies no approval (`products/ka-desk/docs/DESIGN.md:L397-L401`; `products/ka-desk/docs/DESIGN.md:L606-L610`).
- **The answer I would have given:** Keep hard clipping and uniform-opacity water strokes, because the explicit construction rule forbids a spatial colour fade (`products/ka-desk/docs/UXD.md:L422-L428`). Retain the specified stroke colour and travel (`products/ka-desk/docs/DESIGN.md:L235-L236`; `products/ka-desk/docs/DESIGN.md:L492-L492`). This is an unapproved recommendation. Keep the existing provisional treatment and open question until the owner rules. Keep the strokes decorative and all scene words on their opaque plates (`products/ka-desk/docs/DESIGN.md:L286-L301`). Empty or absent readings must invent no path; old readings retain their scene and explicit old mark (`products/ka-desk/docs/UXD.md:L371-L371`; `products/ka-desk/docs/UXD.md:L389-L390`). Pause or reduced motion must show the static resting geometry (`products/ka-desk/docs/DESIGN.md:L515-L521`). Concurrent answers or refused actions must not change this decorative treatment or imply success; outcomes retain their words (`products/ka-desk/docs/DESIGN.md:L448-L462`). Any accepted departure must reach the PRD first (`products/ka-desk/docs/PRD.md:L326-L328`).

### 2.3 — Let waiting reduce other motion, and move its flag while its question stays still

- **Bucket:** 2. Choices to confirm
- **Verdict:** left for the owner
- **Why:** The draft explicitly changes the approved motion amplitudes and asks for the owner's visual approval (`products/ka-desk/docs/DESIGN.md:L508-L513`; `products/ka-desk/docs/DESIGN.md:L586-L598`). The PRD reserves that departure to the owner (`products/ka-desk/docs/PRD.md:L319-L328`). Its aim follows the requirement that the leading waiting item dominate motion, including when it has no stone (`products/ka-desk/docs/UXD.md:L387-L387`). However, a 4px flag beside an 8px running hop and continuing ambience does not establish that result (`products/ka-desk/docs/DESIGN.md:L496-L513`). Distance alone cannot settle visual prominence, so I recommend replacement without claiming a rendered verdict. This is one conditional attention treatment. The live-change mark is already independently confirmed, and this item expressly excludes it (`products/ka-desk/docs/DESIGN.md:L594-L598`; `products/ka-desk/docs/DESIGN_open_issues.md:L30-L35`). No further split is needed.
- **The answer I would have given:** Override the conditional treatment: while a real item waits, hold other recurring scene motion still. Move the leading waiting panel's flag, keeping its question and entered text still. Retain the corresponding waiting stone's pulse, ripples and ball when that leading item has a stone. Restore the approved normal motion when nothing waits. This proposed replacement removes competing recurring motion from a waiting item without a stone, serving UX-I7 (`products/ka-desk/docs/UXD.md:L387-L387`). Keep the independently confirmed live-change marks, which signal state changes rather than recurring scene motion (`products/ka-desk/docs/DESIGN.md:L500-L506`; `products/ka-desk/docs/DESIGN.md:L594-L598`). With several items, apply the flag to the stable leading item; missing-kind notices must receive neither waiting colour nor motion (`products/ka-desk/docs/UXD.md:L387-L392`). With incomplete waiting information and no known waiting item, do not invent one or claim rest (`products/ka-desk/docs/UXD.md:L397-L397`). An old reading must retain its marked-old state, rather than infer that its waiting item disappeared (`products/ka-desk/docs/UXD.md:L371-L371`; `products/ka-desk/docs/UXD.md:L389-L390`). Refused answers and answers given elsewhere must retain their text and outcome; movement must never imply acceptance (`products/ka-desk/docs/UXD.md:L150-L156`; `products/ka-desk/docs/UXD.md:L360-L360`). Pause or reduced motion must stop every effect and keep the words (`products/ka-desk/docs/DESIGN.md:L515-L521`). This is an unapproved alternative; any accepted departure must reach the PRD first (`products/ka-desk/docs/PRD.md:L326-L328`).

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

None this run.
