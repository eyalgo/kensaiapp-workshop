# Self-answer report — ka-desk architecture

## Header

- **Companion:** `products/ka-desk/docs/architecture_open_issues.md`
- **Document:** `products/ka-desk/docs/adr/` and `products/ka-desk/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-07
- **Inputs read:** NFDR Settled (2); ADRs Accepted; architecture decisions Accepted; FDR Settled (13); PRD Settled (8); SRS Settled (6); SDD Draft (4). The project card, finish line, setup interview and architecture answer trail have no status line; the proposal is Proposed and its material has no status line.
- **Sources re-read:** The shared core's server description names `mcp/kensaiapp_server.py` through `tools/locked_python.sh` (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9`). Its flow places QA's conditional red-behaviour step in the chain, with scenarios under `.behave` (`<CORE>/doctrine/flow/development_flow.md:L42,L56`). No vendor claim is needed for this correction.
- **Record home:** The architecture trail holds this report under `<CORE>/doctrine/setup/kensaiapp_structure.md` § 3, *A trail is not the document's sibling — it is filed under trail/*.

## Items worked

### 2.1 — Derive the affected obligations from the current requirements and design

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Take the proposed correction and cover the observed-launcher case in QC-3 as well as the logging rules. The SRS distinguishes an owner press from an observed launcher and requires readable log fields (`products/ka-desk/docs/SRS.md:L155,L215`). QC-3 still assigns every observed move a role, and QC-37 still uses the server-named seat (`products/ka-desk/docs/nfdr.md:L55-L57,L350-L355`). Correcting only startup and QC-37 would leave that contradiction binding.

1. **Seat.** This is an architecture consistency decision. It changes obligations derived from existing requirements and chooses no new product scope, visual treatment or privacy trade-off (`products/ka-desk/docs/SRS.md:L155,L202-L205,L215`; `products/ka-desk/docs/SDD.md:L195-L196`).
2. **Draft.** The proposed correction holds, but its named landing places omit QC-3 and QC-36. Include both and the affected verification rows (`products/ka-desk/docs/nfdr.md:L55-L57,L343-L355`). Use the slot's `override:` form to carry these additions; the proposed correction itself is retained.
3. **Settled inputs.** Derive from SRS version 6 and the current SDD, version 4 Draft (`products/ka-desk/docs/SRS.md:L3-L6`; `products/ka-desk/docs/SDD.md:L3-L6`). The companion's supporting text still names SDD version 3; this run leaves that text unchanged. The SDD records the NFDR alignment it owes and excludes question/answer bodies from logging (`products/ka-desk/docs/SDD.md:L196,L217,L506`). Preserve accepted ADR history: the index requires a new superseding record for a reversal (`products/ka-desk/docs/adr/README.md:L3-L5`).
4. **Failure paths.** Empty history creates no initiator to infer. Missing or unsuitable cores remain refused; unreachable servers preserve old readings and disable unsafe actions (`products/ka-desk/docs/SRS.md:L108-L110,L155,L164-L165`). A stale response must not replace the current project; repeated input, reconnect and restart must not duplicate a mutation (`products/ka-desk/docs/SDD.md:L192`; `products/ka-desk/docs/fdr.md:L334`). A refused request remains refused, and readable logging must not expose secrets or answer text (`products/ka-desk/docs/SRS.md:L156,L202-L205`; `products/ka-desk/docs/SDD.md:L196`). Validate the selected core's supported launch contract rather than assuming the obsolete entrypoint exists (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9`; `products/ka-desk/docs/nfdr.md:L199-L206,L368-L376`).

The first-workflow choice remains separate, as the companion requests; this answer does not settle it (`products/ka-desk/docs/architecture_open_issues.md:L44`).

## Left for the owner

None this run.

## Skipped

None this run. No pre-existing filled slot was skipped.

## Raised on this document

### 2.2 — Bring the remaining architecture provenance and test-strategy references forward

- **What the document is owed:** Refresh the index and decisions introductions, and reconcile the test strategy's QA route and scenario home with the current flow.
- **Why it is worth a cycle:** A fact in it is now false. The introductions deny the SRS and SDD, while both exist and the card declares a full definition (`products/ka-desk/docs/adr/README.md:L10-L13`; `products/ka-desk/docs/architecture_decisions.md:L3-L9`; `system/projects/ka-desk/project.md:L6`). The NFDR says QA is outside the chain and uses `features/`; the flow includes QA conditionally and places scenarios under `.behave` (`products/ka-desk/docs/nfdr.md:L433,L444-L447`; `<CORE>/doctrine/flow/development_flow.md:L42,L56`). The new item's slot stays open for the next round.

## Companions opened

- **products/ka-desk/docs/fdr_open_issues.md** — **opened** — companion to `products/ka-desk/docs/fdr.md`, landed in commit `a731cc31eff4bd7ec492815f127d5f92b0abdd3f`

Something upstream moved and the FDR has not seen it: PRD version 8 requires quieter continuing background motion, while FDR R-58 only requires relative prominence (`products/ka-desk/docs/PRD.md:L338-L347`; `products/ka-desk/docs/fdr.md:L212`). The new choice asks the Principal PM to derive that behaviour and reconcile PD-7 with the current reference baseline, preserving pause, reduced motion and owner sign-off (`products/ka-desk/docs/fdr_open_issues.md:L29-L36`). Its slot is deliberately unanswered.

## Launchers owed

- **products/ka-desk/docs/adr/ and products/ka-desk/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk fdr`
