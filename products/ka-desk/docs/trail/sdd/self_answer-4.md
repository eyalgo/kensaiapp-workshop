# Self-answer report — ka-desk software design document

This report recommends a first workflow, preserves the owner's decision about its value, and records the document corrections raised during review.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None outside this repository supported the proposed workflow choice. The recommendation rests on the product requirements and the owner's recorded direction, rather than external platform claims.
- **Inputs read:** SDD Draft (3) · SDD companion no Status line · PRD Settled (8) · SRS Settled (4) · UXD Settled (4) · Project card no Status line · Finish line no Status line · Writing bar Settled (1.2.1) · SDD cycle-2 and self_answer-3 no Status lines · PRD cycle-8 no Status line
- **Liveness:** Checked 2026-12-05: the companion names `SDD.md`, which exists in the same directory (`products/ka-desk/docs/SDD_open_issues.md:L3`; `products/ka-desk/docs/SDD.md:L1-L6`).
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling. Existing report numbers were 1, 2 and 3; this run takes 4.

## Items worked

None this run.

## Left for the owner

### 3.2 — Confirm seed picking as the first loop and the six expansions

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** left for the owner
- **Why:** The outstanding decision is which first workflow is worth receiving, rather than how to implement it (`products/ka-desk/docs/SDD_open_issues.md:L17-L25`). The owner requested a proposal of exact cuts, while settling the direction toward complete workflows (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). That request does not record acceptance of seed picking over controlling existing work. The deciding ground is the owner's value from those two first deliveries; this run cannot substitute technical simplicity for that product judgment. The answering prompt reserves questions about what the product does for its user to the owner (`<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md`, § Check 1 resolves three ways, not two). The blank Keep or re-cut field remains blank (`products/ka-desk/docs/SDD_open_issues.md:L25`).
- **The answer I would have given:** Keep `pick-and-see` first and keep the six expansions. Seed picking already forms an explicit product use case, with a request followed by an observed result (`products/ka-desk/docs/PRD.md:L209-L217`). The first slice includes setup, request uncertainty, duplicate exclusion and recovery, rather than delivering them separately (`products/ka-desk/docs/SDD.md:L320-L329`). Each expansion adds an observable workflow, and the later six may reorder without changing their common dependency (`products/ka-desk/docs/SDD.md:L331-L415`). This is a recommendation, not an accepted cut.
- **Checks against settled requirements:** Keep the existing runtime and architecture untouched; neither proposed first workflow requires reopening them (`products/ka-desk/docs/SDD.md:L90-L100`). A completed increment must not claim the full release, which still owes every success bar (`products/ka-desk/docs/SDD.md:L312-L318`; `system/projects/ka-desk/finish_line.md:L12-L21`). The owner's workflow direction and this narrower proposal can therefore coexist.
- **Failure paths:** With no eligible pick, offer no invented action; show the authoritative empty, unavailable or refused state (`products/ka-desk/docs/SRS.md:L150-L165`). Missing server contracts remain entry gates, not permission for local journey rules (`products/ka-desk/docs/SDD.md:L318-L325`). Stale or concurrent replies, repeated presses and restarts must not manufacture completion or duplicate a request (`products/ka-desk/docs/SDD.md:L160-L172,324-L325`). A refusal leaves the journey unchanged and gives the server's reason (`products/ka-desk/docs/SRS.md:L156-L157`). These obligations apply to either first workflow.
- **What would change the recommendation:** Prefer `follow-and-stop` if the owner values controlling existing work first, or if its required server contracts become usable first. Neither preference nor relative contract readiness is established by this review. Their different contract needs are stated in `products/ka-desk/docs/SDD_open_issues.md:L22-L23`.
- **No split:** The technical comparison supports the product decision; it is not a separate unanswered technical choice. The proposal already states those contracts and their failure bars (`products/ka-desk/docs/SDD.md:L320-L340`).

## Skipped

None this run. Zero previously filled answer slots were skipped; the companion contains one blank answer field (`products/ka-desk/docs/SDD_open_issues.md:L17-L25`).

## Companions opened

- **products/ka-desk/docs/UXD_open_issues.md** — **opened** — companion to `products/ka-desk/docs/UXD.md`, landed in commit `a1abc0ee2e2e359552c5a279c783bd4d849e6296`, with its SDD citation corrected in `1c36958be19fb3f0e4746bcc3071fd88263a396d`

The experience direction bans blur and colour fade, and does not state the required quieter continuing background motion (`products/ka-desk/docs/UXD.md:L387,421-L431`). Its new item 2.1 proposes alignment with PRD version 8, leaving visual implementation to the design run (`products/ka-desk/docs/PRD.md:L191-L196,323-L346`).

- **products/ka-desk/docs/SRS_open_issues.md** — **opened** — companion to `products/ka-desk/docs/SRS.md`, landed in commit `41547dc0e4ca1cbfd1416f753fec750e849265e0`

The technical requirements stop at relative motion prominence (`products/ka-desk/docs/SRS.md:L170-L173`). Their new item 2.1 proposes carrying the current product requirement into behavior and acceptance without choosing animation values (`products/ka-desk/docs/PRD.md:L191-L196,338-L346`).

The SDD has no answer to fold: item 3.2 remains blank, and this run raised no item or split there (`products/ka-desk/docs/SDD_open_issues.md:L7-L33`). No SDD producer run is owed by this report.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk UXD`
- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk SRS`
