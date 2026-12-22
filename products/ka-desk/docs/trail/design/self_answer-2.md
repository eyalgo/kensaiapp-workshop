# Self-answer report — DESIGN.md

This report records the stand-in's decisions on the design language's open questions and gives the owner a recommendation for each reserved visual choice.

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Inputs read:** DESIGN Draft (version 2) · UXD Settled (version 4) · PRD Settled (version 7) · approved material README, tokens and reference styles no Status line.
- **Sources re-read:** None. No answer rests on an external source's behaviour or standards claim.

## Items worked

### 2.4 — Keep live changed marks brief and retain their state word

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** Confirm the 240ms, 8px changed mark because it gives each live state change a brief movement while its word remains (`products/ka-desk/docs/DESIGN.md:L500-L506`). This implements UX-I8 without replaying the opening entrance on every reading (`products/ka-desk/docs/UXD.md:L388-L388`; `products/ka-desk/docs/DESIGN.md:L503-L506`). The choice adds a value for live changes; it does not replace the approved entrance or decide waiting's amplitudes (`products/ka-desk/docs/DESIGN.md:L499-L501`; `products/ka-desk/docs/DESIGN_open_issues.md:L34-L41`). Later readings cannot prolong an effect indefinitely, counting clocks remain still, and pause or reduced motion shows the persistent word immediately (`products/ka-desk/docs/DESIGN.md:L503-L506`; `products/ka-desk/docs/DESIGN.md:L515-L521`). Empty or absent readings invent no result; stale and refused results retain their explicit words (`products/ka-desk/docs/DESIGN.md:L448-L453`; `products/ka-desk/docs/UXD.md:L389-L390`). The mark moves without moving a reading paragraph or changing focus (`products/ka-desk/docs/DESIGN.md:L500-L500`; `products/ka-desk/docs/UXD.md:L391-L391`). This confirmation settles the specified values, without claiming a rendered visual check.

## Left for the owner

### 1.1 — Should the water strokes keep the reference's soft edge or the written no-fade rule?

- **Bucket:** 1. Open issues
- **Verdict:** left for the owner
- **Why:** The approved input contains both the no-fade construction rule and a soft reference mask (`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md:L33-L34`; `docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html:L30-L30`). Choosing which yields changes the approved look, and the PRD reserves departures for the owner (`products/ka-desk/docs/PRD.md:L319-L328`). This is one visual choice, without an independent half to split. The existing hard clipping is explicitly provisional, so it supplies no permission to settle the conflict (`products/ka-desk/docs/DESIGN.md:L397-L401`).
- **The answer I would have given:** Keep hard clipping and uniform-opacity water strokes, because the written construction rule expressly forbids colour fade (`products/ka-desk/docs/UXD.md:L422-L428`). Retain the stroke colour and travel already specified, rather than inventing another treatment (`products/ka-desk/docs/DESIGN.md:L235-L236`; `products/ka-desk/docs/DESIGN.md:L492-L492`). Keep the question open until the owner rules. This recommendation changes no reading surface: the strokes are decorative and scene words have opaque plates (`products/ka-desk/docs/DESIGN.md:L286-L301`). With empty or absent data, do not invent state-bearing scene objects; keep old readings marked old (`products/ka-desk/docs/UXD.md:L371-L371`; `products/ka-desk/docs/UXD.md:L389-L390`). Pause or reduced motion keeps the scene static (`products/ka-desk/docs/DESIGN.md:L515-L521`).

### 2.3 — Let waiting reduce other motion, and move its flag while its question stays still

- **Bucket:** 2. Choices to confirm
- **Verdict:** left for the owner
- **Why:** This item now asks only about the waiting flag and conditional amplitudes; its provenance explicitly separates live changes into item 2.4 (`products/ka-desk/docs/DESIGN_open_issues.md:L34-L41`). The proposal changes the reference's amplitudes and requests the owner's visual approval (`products/ka-desk/docs/DESIGN.md:L508-L513`; `products/ka-desk/docs/DESIGN.md:L584-L593`). The PRD reserves that departure for the owner (`products/ka-desk/docs/PRD.md:L319-L328`). Its purpose is sound, but a 4px flag beside an 8px running hop does not establish waiting's required prominence, especially without a waiting stone (`products/ka-desk/docs/DESIGN.md:L496-L501`; `products/ka-desk/docs/UXD.md:L387-L387`). I therefore recommend replacement, while leaving its slot open. No new split is needed: the independent half already has its own item (`products/ka-desk/docs/DESIGN_open_issues.md:L34-L49`).
- **The answer I would have given:** Override the conditional treatment: while a real item waits, hold other recurring scene motion still and move only the leading waiting panel's flag and its corresponding waiting stone's effects. Keep the question and entered text still. Restore the approved normal motion when nothing waits. This proposed replacement makes a waiting item without a stone the only recurring attention motion, addressing the requirement for every waiting kind (`products/ka-desk/docs/UXD.md:L387-L387`). Retain the independent live-change mark from item 2.4; a state change is distinct from recurring scene motion (`products/ka-desk/docs/UXD.md:L388-L388`). With several items, apply the flag to the stable leading item; missing-kind notices receive neither waiting colour nor motion (`products/ka-desk/docs/UXD.md:L392-L392`; `products/ka-desk/docs/DESIGN.md:L291-L294`). With an old reading, keep its waiting state explicitly old rather than infer that it disappeared (`products/ka-desk/docs/UXD.md:L389-L390`). Pause or reduced motion stops all of these effects (`products/ka-desk/docs/DESIGN.md:L515-L521`). This remains a recommendation: any accepted departure reaches the PRD first (`products/ka-desk/docs/PRD.md:L326-L328`).

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
