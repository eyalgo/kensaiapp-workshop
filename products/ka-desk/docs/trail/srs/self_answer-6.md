# Self-answer report — ka-desk's software requirements

This report records the decision on the proposed warning removal and the evidence for the next requirements-writing run.

## Header

- **Companion:** `products/ka-desk/docs/SRS_open_issues.md`
- **Document:** `products/ka-desk/docs/SRS.md` — the software requirements specification.
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None outside this repository underpins this answer. The evidence below compares the current product documents, not claims about a vendor or the running server.
- **Record home:** `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling — it is filed under `trail/`.

## Items worked

### 2.1 — Remove the resolved warning about experience alignment with PRD version 7

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Confirm the proposed removal because the current experience document already states both rules the warning says it lacks (`products/ka-desk/docs/UXD.md:L359-L361,L375,L394`; measured 2026-12-05).

  The Chief Technology Officer owns this correction to the requirements document; it introduces no product decision or new owner commitment (`products/ka-desk/docs/SRS.md:L4,L346`; `products/ka-desk/docs/SRS_open_issues.md:L29-L35`).

  The proposal sits in choices to confirm, but explicitly describes a pending correction rather than text already changed in the requirements (`products/ka-desk/docs/SRS_open_issues.md:L32`). I evaluated that proposed correction as written.

  The running screen and interaction rule name a step's role only when the server supplies it, and prohibit inferring it from the step's name (`products/ka-desk/docs/UXD.md:L361,L375`).

  The resting flow hides the empty waiting part and leads with the next move (`products/ka-desk/docs/UXD.md:L205-L210`). The screen inventory and keyboard rule carry the same exception (`products/ka-desk/docs/UXD.md:L357-L361,L394`).

  These provisions agree with the product requirements and the technical requirements being preserved (`products/ka-desk/docs/PRD.md:L238-L242,L279-L288,L420-L426`; `products/ka-desk/docs/SRS.md:L120-L125,L176`). Removing their obsolete warning therefore repairs a contradiction without changing those requirements.

  Empty and absent information remain distinct: incomplete waiting information cannot hide the waiting part or make the header read as resting (`products/ka-desk/docs/UXD.md:L359,L390,L397`). A missing role stays unnamed (`products/ka-desk/docs/UXD.md:L361,L375`).

  Stale readings remain marked old, with moves withdrawn (`products/ka-desk/docs/UXD.md:L389`). Concurrent changes preserve focus unless its control disappears, and refusals show their reason (`products/ka-desk/docs/UXD.md:L376,L391,L402`). The warning's removal changes none of these provisions.

  Keep the separate question about a run dying before the server reports it; experience alignment does not settle that technical question (`products/ka-desk/docs/SRS.md:L344`). This verdict establishes document agreement, not implementation correctness.

## Left for the owner

None this run.

## Skipped

None this run. Zero previously filled slots were skipped; the companion held one unanswered item at intake (`products/ka-desk/docs/SRS_open_issues.md:L23-L40`, measured 2026-12-05 before answering).

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs ka-desk`
