# Self-answer report — ka-desk software design document

This report recommends the first workflow and its expansions, and records why accepting that proposal remains the owner's decision.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-07
- **Sources re-read:** None outside the repository support this recommendation. It compares specified workflows and requirements; it makes no claim that either workflow's server contracts are available.
- **Inputs read:** SDD Draft (4) · PRD Settled (8) · SRS Settled (6) · UXD Settled (5) · Finish line no Status line · Writing bar Settled (1.2.1) · SDD companion, SDD cycle-2, SDD self_answer-5 and architecture companion no Status line.
- **Liveness:** Checked 2026-12-07: the header names `SDD.md`, which exists beside the companion (`products/ka-desk/docs/SDD_open_issues.md:L3`; `products/ka-desk/docs/SDD.md:L1-L6`).
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling. The directory check found reports numbered 1–5, so this run takes 6.
- **Slot reading:** The header requests an answer in **Keep or re-cut**, and the single field is blank, not filled (`products/ka-desk/docs/SDD_open_issues.md:L3,25`). This run treats that empty field as unanswered and leaves it byte-for-byte unchanged.

## Items worked

None this run.

## Left for the owner

### 3.2 — Confirm seed picking as the first loop and the six expansions

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** left for the owner
- **Why:** The owner settled complete workflows beginning with a small viewing-and-action loop, then asked the chief technology officer to propose exact cuts (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). The remaining choice is which useful result to receive first: picking new work or controlling existing work (`products/ka-desk/docs/SDD_open_issues.md:L21-L24`). Technical scope supports a recommendation but cannot establish that personal priority. The answering prompt reserves a question about what the product does for its user to the owner (`<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md:L127-L138`).
- **The answer I would have given:** Keep `pick-and-see` first and keep all six proposed expansions. The first workflow asks for an idea to be picked and then shows the result, matching an explicit product use case (`products/ka-desk/docs/PRD.md:L209-L216`). It includes setup, settings recovery and request reconciliation, so its value does not depend on delivering another slice (`products/ka-desk/docs/SDD.md:L320-L329`). Keep `run-and-stop`, `answer-and-follow`, `advance-journey`, `find-and-copy`, `switch-and-continue` and `install-and-use` as separate workflows with their stated fences (`products/ka-desk/docs/SDD.md:L331-L395`). Their displayed order remains reorderable after the first working app boundary (`products/ka-desk/docs/SDD.md:L397-L413`). This is the stand-in's recommendation, not the owner's acceptance.
- **Soundness:** The proposed first loop exercises one role request and its observed result; the alternative needs launcher observation and stopping from the outset (`products/ka-desk/docs/SDD_open_issues.md:L21-L23`). This supports trying the narrower action family first. It does not prove a shorter implementation or earlier server readiness. Each expansion adds a separately observable result and names what it excludes (`products/ka-desk/docs/SDD.md:L331-L395`).
- **Settled constraints:** Keep the owner's complete-workflow direction; do not restore the rejected read-only first delivery (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). No increment substitutes for final acceptance: every current product success bar still applies (`system/projects/ka-desk/finish_line.md:L12-L21`; `products/ka-desk/docs/SDD.md:L312-L318`).
- **Empty and absent cases:** With no eligible pick, offer no invented action; unavailable information must not become an empty result (`products/ka-desk/docs/SRS.md:L128-L131,151,164-L165`). First use includes choosing an instance and its project, while missing entry contracts prevent the slice reaching real acceptance (`products/ka-desk/docs/SDD.md:L318-L325`).
- **Stale and concurrent cases:** Reject late observations, preserve the unknown-result state, and prevent repeated presses or restarting the app from duplicating a request (`products/ka-desk/docs/SDD.md:L160-L172,324-L325`). A local latch or scripted fixture alone cannot establish server admission across restart (`products/ka-desk/docs/SDD.md:L318-L325`).
- **Refused case:** Show the server's reason and leave the journey unchanged; refusal is not completion (`products/ka-desk/docs/SRS.md:L152-L157`; `products/ka-desk/docs/UXD.md:L231-L240`).
- **What would change the recommendation:** Prefer observing and stopping existing work first if the owner values that result earlier, or if a concrete contract check establishes that only that loop is ready. This run establishes neither; the companion states both sets of requirements (`products/ka-desk/docs/SDD_open_issues.md:L22-L24`).
- **No split:** The technical comparison supports the first-workflow choice; it is not an independent undecided question. The proposal keeps the same architecture and request invariants whichever first workflow is chosen (`products/ka-desk/docs/SDD.md:L468-L474`).

## Skipped

None this run. Zero filled slots were skipped; item 3.2 has the companion's only answer field, and it is blank (`products/ka-desk/docs/SDD_open_issues.md:L7-L33`).

## Companions opened

None this run.

## Launchers owed

None this run.

The companion still has no filled answer, and this run raised no item or split half. The producing skill therefore has nothing to fold under `companion-self-answer` Step 6.
