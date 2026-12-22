# Self-answer report — ka-desk software design document

This report recommends a first workflow and records the corrections this review raises for the next document runs.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-07
- **Sources re-read:** On 2026-12-07, `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9` names `mcp/kensaiapp_server.py` through `tools/locked_python.sh` as the server start. This supports the architecture correction. The workflow recommendation relies on repository requirements, without assuming which action contracts are available.
- **Inputs read:** SDD Draft (3) · PRD Settled (8) · SRS Settled (6) · UXD Settled (5) · NFDR Settled (2), relevant sections · SDD companion no Status line · SDD cycle-2 and self_answer-4 no Status line · project card and finish line no Status line · writing bar Settled (1.2.1).
- **Liveness:** Checked 2026-12-07: the companion names its sibling `SDD.md`, and that document exists (`products/ka-desk/docs/SDD_open_issues.md:L3`; `products/ka-desk/docs/SDD.md:L1-L6`).
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling. The directory listing held reports 1 through 4; this run takes 5.

## Items worked

None this run.

## Left for the owner

### 3.2 — Confirm seed picking as the first loop and the six expansions

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** left for the owner
- **Why:** The owner requested proposed exact cuts, while settling complete workflows beginning with a small viewing-and-action loop (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). The remaining choice is which first delivery is worth receiving: picking new work or controlling existing work (`products/ka-desk/docs/SDD_open_issues.md:L33-L36`). Technical simplicity cannot establish that personal priority. The answering prompt reserves what the product does for its user to the owner (§ Check 1 resolves three ways, not two). The blank answer field remains unchanged; it contains no previous answer (`products/ka-desk/docs/SDD_open_issues.md:L37`).
- **The answer I would have given:** Keep `pick-and-see` first and the six proposed expansions. Seed picking is an explicit product use case, including asking and observing the result (`products/ka-desk/docs/PRD.md:L209-L217`). The first slice includes setup, uncertainty, duplicate exclusion and recovery, so it tests a complete action loop (`products/ka-desk/docs/SDD.md:L320-L329`). Keep the six later workflows reorderable after that working boundary, as their separate entry contracts allow (`products/ka-desk/docs/SDD.md:L331-L415`). This is a recommendation, not the owner's acceptance.
- **Settled constraints:** The recommendation follows the owner's complete-workflow direction, rather than reopening the rejected read-only-first cut (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). Completing one workflow does not satisfy the final release, which still owes every success bar (`products/ka-desk/docs/SDD.md:L312-L318`; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Failure paths:** With no eligible pick, offer no invented action; unavailable information must not become an empty result (`products/ka-desk/docs/SRS.md:L150-L165`). Missing entry contracts prevent real acceptance; fixtures establish only the application's side (`products/ka-desk/docs/SDD.md:L318-L325`). Lost replies, stale observations, concurrent input and restart must neither duplicate a request nor manufacture completion (`products/ka-desk/docs/SDD.md:L160-L172,324-L325`). A refusal shows its reason and leaves the journey unchanged (`products/ka-desk/docs/SRS.md:L156-L157`).
- **What would change the recommendation:** Prefer controlling existing work first if the owner values that earlier, or if its entry contracts become available first. This review establishes neither preference nor relative readiness; the two contract sets are stated in `products/ka-desk/docs/SDD_open_issues.md:L34-L35`.
- **No split:** The technical comparison supports this product-value decision; it does not expose a separate undecided technical choice (`products/ka-desk/docs/SDD.md:L320-L340`).

## Skipped

None this run. Zero previously filled slots were skipped; the companion had one blank answer field (`products/ka-desk/docs/SDD_open_issues.md:L29-L37`).

## Raised on this document

### 2.1 — Remove the resolved experience-alignment obligation

- **What the document is owed:** Remove RN-13's outstanding experience-alignment obligation; preserve the design requirements it already carries (`products/ka-desk/docs/SDD.md:L211-L215,511`).
- **Why it is worth a cycle:** The experience document now explicitly permits soft water edges and requires quieter continuing background motion (`products/ka-desk/docs/UXD.md:L390,421-L435`). Therefore the SDD's obligation names a correction already present, and can send another run toward settled work. This meets the answering prompt's ground: something upstream moved and the document has not seen it. The new item's confirmation stays open for the next round.

## Companions opened

- **products/ka-desk/docs/architecture_open_issues.md** — **opened** — companion to `products/ka-desk/docs/nfdr.md`, landed in commit `26c313b3eb1ed6d15bc0d05b613656f48637c2bc`

Its item 2.1 proposes aligning the definition premise, core validation and launch, and launcher attribution in logs. The conflicts are in `products/ka-desk/docs/nfdr.md:L12,199-L206,350-L376,509-L516`; current sources are `products/ka-desk/docs/SRS.md:L215` and `products/ka-desk/docs/SDD.md:L217,506`. The server entrypoint was checked at its own source, listed in the header. The new confirmation stays unanswered for the architecture seat's next answer run.

No existing companion held these records: the 2026-12-07 file listing returned only `SDD_open_issues.md` and `DESIGN_open_issues.md` under the product's documents. The new companion follows `<CORE>/templates/product-templates/architecture_open_issues_template.md`, whose pointer names both `adr/` and `nfdr.md`. No architecture record was edited.


## Launchers owed

- **products/ka-desk/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd ka-desk`
- **products/ka-desk/docs/nfdr.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk architecture`
