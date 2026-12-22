# Self-answer report — ka-desk's software design document

This report records the stand-in's recommendation on the first useful delivery increment. Use it to decide whether observation should arrive before in-app actions; the product-value decision remains with the owner.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None. The recommendation rests on this repository's requirements and proposed delivery cut, without assuming any vendor behavior or present server capability.
- **Inputs read:** SDD Draft (2) · SDD companion no Status line · PRD Settled (7) · SRS Settled (4) · UXD Settled (4) · Finish line no Status line · Project card no Status line · Writing bar Settled (1.2.1) · prior SDD self-answer report no Status line
- **Scope:** The invocation supplied no item restriction. The companion contains one open item and no filled answer slots (`products/ka-desk/docs/SDD_open_issues.md:L7-L31`, checked 2026-12-05).
- **Liveness:** Passed on 2026-12-05: the header names the bare filename `SDD.md`, and that document exists beside the companion (`products/ka-desk/docs/SDD_open_issues.md:L3`; sibling-file check returned `liveness: pass`).

## Items worked

None this run.

## Left for the owner

### 3.1 — Deliver the useful read-only project view before sending moves

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** left for the owner
- **Why:** The decision is whether an earlier observation-only increment is worth using while actions still require another window. This concerns the owner's product value, not whether reading is technically required before acting. The design assigns that judgment to the chief product officer and explicitly excludes it from the chief technology officer's decisions (`products/ka-desk/docs/SDD.md:L38-L41,L64-L66`). The answering prompt reserves questions about what the product does for its user for the owner (`<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md`, § Check 1 resolves three ways, not two). The named missing ground is the owner's preference between earlier observation and earlier action from the same window. The requirements demand both in the finished product, without choosing that first increment (`products/ka-desk/docs/PRD.md:L122-L147,L224-L290`). Leave the slot at its placeholder; no upstream requirement needs changing to express either proposed cut.
- **The answer I would have given:** Keep the five-slice cut. I judge the first increment independently useful because watching work and seeing where a project stands are explicit use cases (`products/ka-desk/docs/PRD.md:L194-L214`). Its ordinary onboarding, live view, switching and failure recovery produce an observable result before mutation is added (`products/ka-desk/docs/SDD.md:L316-L325`). Keep moves and stopped-question answers separate, with either able to follow observation when its own server contract is ready (`products/ka-desk/docs/SDD.md:L327-L347`). This is a recommendation, not the owner's decision.
- **Draft check:** The draft offers a complete observation path rather than an adapter-only fragment, and its acceptance bar includes a running Mac window and real-server recovery (`products/ka-desk/docs/SDD.md:L319-L325`). Combining observation and actions would test reconciliation earlier, but also makes that first result depend on the move contract (`products/ka-desk/docs/SDD_open_issues.md:L19-L21`). I prefer the smaller reversible result; this does not establish that its prerequisites are available now.
- **Settled-input check:** The first increment explicitly excludes moves, answers, complete large-list reach and owner installation, and cannot claim to be a conforming release (`products/ka-desk/docs/SDD.md:L324`). The full release still owes every success bar and external gate (`products/ka-desk/docs/PRD.md:L138-L192,L542-L567`). Therefore keeping the proposed development cut does not remove any requirement. The later slices' relative order remains a preference, rather than a new dependency (`products/ka-desk/docs/SDD.md:L371-L383`).
- **Failure paths:**
  - **Empty:** First use and a project without a journey must be recognizable states, not fabricated successful readings (`products/ka-desk/docs/SRS.md:L94,L130-L131`). The first slice includes ordinary onboarding and no-journey acceptance (`products/ka-desk/docs/SDD.md:L320`).
  - **Absent:** Missing instance validation or project enumeration prevents the first slice from starting; a mock cannot meet its real-server entry condition (`products/ka-desk/docs/SDD.md:L314,L321`). Missing move contracts constrain the move slice independently (`products/ka-desk/docs/SDD.md:L332`). Do not describe an unimplemented app action as a missing server capability (`products/ka-desk/docs/SDD.md:L324`).
  - **Stale:** Retain the last reading marked old, recover automatically, and keep switching and pause usable during server loss (`products/ka-desk/docs/SRS.md:L164,L188-L194`). The first slice must demonstrate that recovery, so a pleasant static view does not meet its bar (`products/ka-desk/docs/SDD.md:L320`).
  - **Concurrent:** Project switching cannot mix readings, and late responses cannot repaint another project (`products/ka-desk/docs/SDD.md:L160,L320`). Duplicate presses and restart admission remain acceptance obligations of the move slice; finishing observation proves neither (`products/ka-desk/docs/SDD.md:L331-L332`).
  - **Refused:** Invalid instance selection must preserve the server's refusal and allow another selection (`products/ka-desk/docs/UXD.md:L290-L295`). Refused actions must remain refusals when the move slice arrives (`products/ka-desk/docs/SRS.md:L156`; `products/ka-desk/docs/SDD.md:L331`). Neither refusal requires combining the slices.
- **What would change the recommendation:** If the owner values the first increment only once it supports actions, choose the combined alternative in `products/ka-desk/docs/SDD_open_issues.md:L19-L21`. The technical evidence above informs that choice but does not settle it. There is no independent second question to split out.

## Skipped

None this run. Zero filled slots and zero items addressed only to the producing skill were present at intake (`products/ka-desk/docs/SDD_open_issues.md:L7-L31`, checked 2026-12-05).

## Companions opened

None this run.

## Launchers owed

None this run.
