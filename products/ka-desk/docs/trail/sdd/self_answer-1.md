# Self-answer report — ka-desk's software design document

This report records the stand-in's decisions on the software design document's questions. Use it to review the reasoning and distinguish an answered item from a choice reserved for the owner.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None. These decisions rely on the product's requirements and proposed design, not on claims about a vendor's current behavior.
- **Inputs read:** SDD Draft (1) · SDD companion no Status line · PRD Settled (7), goals, success metrics, core features and gates · SRS Settled (4), relevant requirements · UXD Settled (4), interaction patterns and open questions · Finish line no Status line · Project card no Status line · Writing bar Settled (1.2.1)
- **Scope:** Both open items; no item restriction was supplied. Liveness checked on 2026-12-05: the header names `SDD.md`, which exists beside the companion.

## Items worked

### 2.1 — Explain an action whose acceptance is still unknown

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** confirmed
- **Why:** Confirm the proposed explanation and unavailable action. This resolves how the design represents missing evidence; it does not accept a new risk or choose a new visual treatment. The requirements already forbid duplicate requests and separate acknowledgment from observed progress (`products/ka-desk/docs/SRS.md:L152-L156,194`). Claiming success, refusal or completion without evidence would contradict those requirements. The proposed explanation follows that boundary without authorizing another submission (`products/ka-desk/docs/SDD.md:L165-L177`).
- **Settled-input check:** The experience already withholds the action between a press and observation, and leaves reconciliation to this design (`products/ka-desk/docs/UXD.md:L376-L377,781-L783`). This answer confirms that existing boundary's visible explanation. It neither changes the approved look nor invents a recovery control.
- **Failure paths:** With no outstanding request, there is nothing to label uncertain. Lost replies and stale readings cannot settle acceptance. Reconnection alone cannot clear the request; authoritative reconciliation must do so. Switching projects cannot transfer the uncertainty to another action. Repeated presses and restart cannot authorize a duplicate; an explicit refusal is shown as refusal, with its server reason. These cases are already covered by the design and requirements (`products/ka-desk/docs/SDD.md:L149-L177`; `products/ka-desk/docs/SRS.md:L153-L156,194`).
- **Limit:** This confirms the presentation, not a working reconciliation mechanism. The design still requires a documented server contract and withheld-reply/restart checks before its move slice can start (`products/ka-desk/docs/SDD.md:L471-L474`).

## Left for the owner

### 3.1 — Deliver the useful read-only project view before sending moves

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** left for the owner
- **Why:** The choice is whether the owner's first usable increment is worth having without in-app moves. The design assigns that product-value judgment to the chief product officer, rather than to technical dependency analysis (`products/ka-desk/docs/SDD.md:L38-L41,62-L64`). The answering prompt reserves questions about what the product does for its user for the owner (`<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md`, § Check 1 resolves three ways, not two). The missing ground is the owner's preference between earlier observation and earlier terminal-free action. The requirements demand both in the finished product but choose neither first increment (`products/ka-desk/docs/PRD.md:L122-L130,138-L147,225-L290`). The original slot therefore stays open; technical feasibility cannot stand in for that preference.
- **The answer I would have given:** Keep the five-slice cut. The first increment lets the owner select a project and observe its changing work and waiting items (`products/ka-desk/docs/SDD.md:L314-L323`). I judge that independently useful because live observation and seeing what waits are explicit product goals (`products/ka-desk/docs/PRD.md:L124-L127`). Keep the action and answer increments separate, and take either next when its actual server contract is ready. That preserves the design's distinction between required dependencies and preferred order (`products/ka-desk/docs/SDD.md:L325-L343,367-L379`).
- **Failure paths:** Do not call the first increment a conforming release or a missing implementation an unavailable server capability (`products/ka-desk/docs/SDD.md:L182-L184,324`). Empty or unavailable data must remain distinguishable, and a server failure must leave the last reading marked old (`products/ka-desk/docs/SRS.md:L128-L131,164-L165`). A missing discovery contract prevents the first slice from starting; a missing action contract prevents the move slice from starting (`products/ka-desk/docs/SDD.md:L321-L332`). Concurrent or refused moves remain obligations of the move slice, not evidence that observation alone passes the whole product (`products/ka-desk/docs/SDD.md:L329-L334`). All release and owner-observed bars remain required (`products/ka-desk/docs/PRD.md:L138-L192`).
- **What would change the recommendation:** If the owner values an increment only once it can both observe and act, take the combined alternative already drafted in the companion (`products/ka-desk/docs/SDD_open_issues.md:L29-L32`). That would change the product cut, not prove a new technical dependency. No separable technical question needs to move out of this item.

## Skipped

None this run. No filled answer slot or item addressed to the producing skill was present at intake (`products/ka-desk/docs/SDD_open_issues.md:L7-L40`, checked 2026-12-05).

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd ka-desk`
