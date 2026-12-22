# Self-answer report — ka-desk software requirements

This report records the stand-in's decision on the motion requirement, so the owner can review its grounds before the answer is folded into the software requirements specification (SRS).

## Header

- **Companion:** `products/ka-desk/docs/SRS_open_issues.md`
- **Document:** `products/ka-desk/docs/SRS.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None outside this repository on which the product decision rests. The product requirements document (PRD) and the owner's original clarification were checked directly: `products/ka-desk/docs/PRD.md:L191-L196,L323-L346`; `products/ka-desk/docs/trail/prd/cycle-8.md:L42-L48`.

## Items worked

### 2.1 — Carry quieter continuing background motion into requirements and acceptance

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Confirm the proposed requirements and acceptance coverage because they carry an existing product decision into the technical definition (`products/ka-desk/docs/PRD.md:L191-L196,L338-L346`). The CTO, the technical definition owner, owns that translation (`products/ka-desk/docs/SRS.md:L4-L16`). This does not decide the owner's eventual visual sign-off, which remains required by `products/ka-desk/docs/PRD.md:L191-L196`.

  The proposal accurately identifies the gap: the existing prominence rule permits a prominent waiting animation over completely stopped background motion (`products/ka-desk/docs/SRS.md:L169-L173`). The existing motion acceptance check tests stopping, and the design check relies on the owner's judgement (`products/ka-desk/docs/SRS.md:L287-L288`). Neither expressly tests quieter, continuing background animation. That missing case is already required by the PRD (`products/ka-desk/docs/PRD.md:L338-L346`).

  Confirm the proposed alignment of the reference constraint and design acceptance criterion as well. The current constraint requires a recorded acceptance for departures, while the PRD now welcomes improvements preserving its reference baseline, including soft water edges (`products/ka-desk/docs/SRS.md:L271`; `products/ka-desk/docs/PRD.md:L323-L336`). The owner's original clarification supports that reading (`products/ka-desk/docs/trail/prd/cycle-8.md:L42-L48`). No new aesthetic approval or animation value is decided here.

  For acceptance, distinguish enabled motion with attention needed from each stopped-motion case. Observe quieter but continuing background animation in the first case; observe no autonomous motion with either pause or reduced motion enabled (`products/ka-desk/docs/PRD.md:L338-L346`). These are the proposal's existing requirements, not additional product choices.

  The failure cases preserve the existing requirements. With no waiting item, do not invent one to exercise the attention condition (`products/ka-desk/docs/SRS.md:L123-L131`). With an absent server or stale reading, retain the old-state marking and disabled actions (`products/ka-desk/docs/SRS.md:L162-L163`). With several waiting items, preserve their stable order (`products/ka-desk/docs/SRS.md:L138`). If pause or reduced motion coincides with attention, stopping wins; state changes remain marked without movement (`products/ka-desk/docs/SRS.md:L171-L173`). A refused move remains refused and leaves the journey unchanged (`products/ka-desk/docs/SRS.md:L156`). Quiet motion is not evidence that an action succeeded.

## Left for the owner

None this run.

## Skipped

None this run. Zero previously filled answer slots were skipped; the companion presented one unanswered item (`products/ka-desk/docs/SRS_open_issues.md:L24-L40`, at intake).

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs ka-desk`
