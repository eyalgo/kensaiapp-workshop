# Self-answer report — DESIGN.md

This report records the stand-in's decisions on the design language's open questions and the recommendations that still need the owner's ruling.

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None. These decisions rest on repository inputs, not external behaviour or standards claims.

## Items worked

### 2.1 — Keep the poster columns wide and reflow before text has to shrink

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** Confirm the fit values because they implement the required reflow without replacing the approved visual construction (`products/ka-desk/docs/UXD.md:L416-L416`; `products/ka-desk/docs/DESIGN.md:L334-L367`). The reference gives flexible columns capped at 372px (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html:L49-L50`). The draft adds a 960px breakpoint and allows earlier reflow when reading or focus requires it (`products/ka-desk/docs/DESIGN.md:L343-L355`). Thus the breakpoint is not the sole protection against fallback fonts or enlarged text. The compact list reserves its opener first and can show zero rows, while full lists remain uncapped (`products/ka-desk/docs/DESIGN.md:L358-L364`). That covers both empty and crowded lists without hiding the next move. Long setup errors grow vertically, and incomplete waiting information retains its place (`products/ka-desk/docs/DESIGN.md:L356-L367`). Live readings retain list order and focus (`products/ka-desk/docs/DESIGN.md:L464-L469`). This confirms a specification; rendered fit remains to be checked during implementation.

### 2.2 — Use the same hard-edged controls for answers, find fields, setup and layers

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** Confirm the shared controls because they extend the existing panel and button construction to the required fields and layers (`products/ka-desk/docs/DESIGN.md:L569-L576`; `products/ka-desk/docs/UXD.md:L103-L106`). The draft preserves minimum targets, wrapping labels and an unclipped, immediate focus ring (`products/ka-desk/docs/DESIGN.md:L429-L446`). The paper separator keeps the ink ring distinct from filled controls without adding a colour role. Press feedback stays inside the layout box, so choosing the pressed geometry need not move the target (`products/ka-desk/docs/DESIGN.md:L433-L435`). Empty fields, refused answers and lost-server states retain their existing behaviour and text (`products/ka-desk/docs/UXD.md:L360-L360`; `products/ka-desk/docs/DESIGN.md:L448-L462`). A new reading cannot clear text or move focus except when its control disappears (`products/ka-desk/docs/UXD.md:L391-L391`). The layer order keeps the header and focus above scene depth (`products/ka-desk/docs/DESIGN.md:L388-L395`). This settles the visual values, without claiming a rendered accessibility verdict.

### 2.4 — Keep live changed marks brief and retain their state word

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** Confirm the live-state-change half of original item 2.3, moved to new item 2.4. The draft already specifies a short changed mark, a persistent word and no motion for counting clocks (`products/ka-desk/docs/DESIGN.md:L500-L506`). This realizes UX-I8 without replaying the opening entrance on every reading (`products/ka-desk/docs/UXD.md:L388-L388`; `products/ka-desk/docs/DESIGN.md:L584-L591`). Later readings cannot extend the current effect indefinitely, and paused or reduced motion shows the word immediately (`products/ka-desk/docs/DESIGN.md:L503-L521`). Empty or absent readings invent no state change; old readings retain their explicit state (`products/ka-desk/docs/DESIGN.md:L448-L453`). These values remain meaningful whether waiting's amplitudes are accepted or replaced, so this half is independent. Original item 2.3 retains the reserved waiting-attention call under Left for the owner. The appended item's slot remains open for the next round, as the split mechanism requires.

## Left for the owner

### 1.1 — Should the water strokes keep the reference's soft edge or the written no-fade rule?

- **Bucket:** 1. Open issues
- **Verdict:** left for the owner
- **Why:** The owner reserved departures from the approved look, including its reference screens (`products/ka-desk/docs/PRD.md:L319-L328`). The waiting reference has a radial opacity mask (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html:L30-L30`). The written direction forbids colour fade (`products/ka-desk/docs/UXD.md:L422-L428`). Choosing which approved input yields is that reserved visual call. The question is sound, and its two alternatives depend on the same ruling; neither half can be settled separately.
- **The answer I would have given:** Keep hard clipping and uniform-opacity water strokes, because that follows the explicit construction rule (`products/ka-desk/docs/UXD.md:L422-L428`). Retain the stroke colour and travel from `products/ka-desk/docs/DESIGN.md:L235-L236` and `products/ka-desk/docs/DESIGN.md:L487-L492`. This is a recommendation, not permission to replace the approved mask. Keep the existing provisional treatment and open question until the owner rules (`products/ka-desk/docs/DESIGN.md:L397-L401`). With no journey, retain water and horizon only; with an old reading, keep its existing scene (`products/ka-desk/docs/UXD.md:L371-L371`). Pause keeps a static readable pose (`products/ka-desk/docs/DESIGN.md:L515-L521`).

### 2.3 — Let waiting reduce other motion, and move its flag while its question stays still

- **Bucket:** 2. Choices to confirm
- **Verdict:** left for the owner
- **Why:** The remaining question changes approved motion amplitudes, a departure the owner reserved (`products/ka-desk/docs/PRD.md:L319-L328`; `products/ka-desk/docs/DESIGN.md:L508-L513`). DESIGN explicitly asks for the owner's eye on this attention treatment (`products/ka-desk/docs/DESIGN.md:L584-L593`). Its separate live-state-change half is confirmed under new item 2.4; no decision on that half presupposes this ruling. The proposed waiting flag rises 4px while the reduced running hop is 8px (`products/ka-desk/docs/DESIGN.md:L496-L501`; `products/ka-desk/docs/DESIGN.md:L508-L513`). Those values alone do not prove that the leading waiting item dominates, especially when it has no scene stone. UX-I7 requires that prominence for every waiting kind (`products/ka-desk/docs/UXD.md:L387-L387`). This is a question about the owner's approved visual result, not a technical housekeeping choice.
- **The answer I would have given:** Override the conditional treatment: while any real item waits, hold other recurring scene motion still and keep the leading waiting panel's flag moving. Keep its question and entered text still. Retain the waiting stone's pulse and ripples when that leading item has a corresponding stone. Preserve the approved periods for resuming normal scene motion when waiting ends. This proposed replacement makes a waiting item without a stone the only recurring attention motion, addressing UX-I7 (`products/ka-desk/docs/UXD.md:L387-L387`). Keep the independently confirmed live-change marks from item 2.4. With several waiting items, apply the flag to the stable leading item; unavailable-kind notices receive neither waiting colour nor motion (`products/ka-desk/docs/UXD.md:L392-L392`; `products/ka-desk/docs/DESIGN.md:L291-L294`). An old reading remains explicitly old; do not infer that its waiting item disappeared (`products/ka-desk/docs/UXD.md:L371-L371`; `products/ka-desk/docs/UXD.md:L389-L390`). Pause or reduced motion stops all of it immediately (`products/ka-desk/docs/DESIGN.md:L515-L521`). This is an unapproved alternative, not a decision written into the slot. An accepted departure must reach the PRD first (`products/ka-desk/docs/PRD.md:L326-L328`).

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
