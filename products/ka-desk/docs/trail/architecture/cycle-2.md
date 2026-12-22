# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has no SDD, the Principal
> Architect decided how the product is built inside and recorded those choices without asking you. A
> choice reaches you here only when it sets the product's shape or carries a cost, a risk or a limit
> you would feel. A decision none of those inputs states is written into the decisions document,
> `architecture_decisions.md`. Where the product has an SDD, every such decision is a choice to
> confirm here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.


> Opened by companion-self-answer on 2026-12-07 while reviewing `products/ka-desk/docs/SDD_open_issues.md`. No architecture-producing run wrote this companion. SDD review note RN-8 led to the conflicting obligations below (`products/ka-desk/docs/SDD.md:L506`; `products/ka-desk/docs/nfdr.md:L199-L206,350-L355,368-L376`).

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 Derive the affected obligations from the current requirements and design

- **Seat:** principal-architect
- **Lands in:** `nfdr.md`, introduction, RN-1, QC-21, QC-37, QC-39 and their verification-map rows.
- **Drafted into the records:** The NFDR says the product has no SRS or SDD, validates and launches the former server entrypoint, and logs every move with the server-named seat (`products/ka-desk/docs/nfdr.md:L12,199-L206,350-L355,368-L376,509-L516`).
- **Proposed correction:** Derive these obligations from the current SRS and SDD. Replace the obsolete no-SRS/no-SDD premise; reconcile core validation and launch with the selected core's supported entrypoint. Carry owner attribution for launcher presses and readable log fields into QC-37 and its checks. Preserve accepted architecture decisions unless a separate, evidenced decision supersedes one.
- **Rationale:** Checked 2026-12-07: SRS version 6 is Settled, and SDD version 3 is Draft (`products/ka-desk/docs/SRS.md:L1-L6`; `products/ka-desk/docs/SDD.md:L1-L6`). The project card declares the full definition (`system/projects/ka-desk/project.md:L6`). The SDD explicitly owes the NFDR server-entrypoint and attribution alignment (`products/ka-desk/docs/SDD.md:L217,506`). The server's own description names `mcp/kensaiapp_server.py` through `tools/locked_python.sh` (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9`). SRS NFR-14 requires owner attribution for launcher presses and readable fields (`products/ka-desk/docs/SRS.md:L215`).
- **Failure cases to preserve:** A missing or unsuitable core must remain refused; a process failure must preserve old readings and block unsafe actions. No role may be invented for an observed launcher, and secrets must remain excluded (`products/ka-desk/docs/SRS.md:L108-L110,155-L157,164-L165,202-L205,215`).
- **If overridden:** Name a current source that justifies each conflicting obligation. The SDD's draft status must be recorded rather than treated as absence; the first-workflow choice remains separate (`products/ka-desk/docs/SDD.md:L3-L6,310-L318`).
- **Confirm or override:** override: Apply the proposed correction, with these additions. Include QC-3: an observed launcher names no initiator, while an owner-pressed launcher is attributed to the owner; do not infer a role from a launcher step. Include QC-36 with QC-37: preserve readable required log fields while excluding secrets and question/answer bodies. Derive validation and startup from the selected core's supported entrypoint, preserving invalid-core refusal, one process per core, explicit instance roots, old readings, disabled unsafe actions and duplicate-request protection. Record the SDD as Draft version 4, and leave its first-workflow choice separate. Preserve accepted ADR history; any reversal needs a separately evidenced superseding record. See `products/ka-desk/docs/trail/architecture/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.2 Bring the remaining architecture provenance and test-strategy references forward

> Raised by this companion-self-answer run on 2026-12-07 while answering item 2.1. No architecture-producing run wrote this item. Reading the records exposed the stale input premise and QA route cited below.

- **Seat:** principal-architect
- **Lands in:** `adr/README.md` introduction, `architecture_decisions.md` introduction, and `nfdr.md` § 9.
- **Drafted into the records:** The index and decisions introduction say there is no SRS or SDD; the latter also names `Definition: prd-and-finish-line` (`products/ka-desk/docs/adr/README.md:L10-L13`; `products/ka-desk/docs/architecture_decisions.md:L3-L9`). The test strategy places specification scenarios under `features/` and says QA is not a chain step (`products/ka-desk/docs/nfdr.md:L433,L444-L447`).
- **Proposed correction:** Refresh the introductions against the current full definition, recording the SDD's draft status and preserving accepted decisions. Reconcile § 9's scenario location and QA hand-off with the current flow; point to that flow for its conditions instead of maintaining another copy. This does not decide the project card's unresolved fields or change accepted testing boundaries.
- **Rationale:** The card declares the full definition, and the SRS and SDD now exist (`system/projects/ka-desk/project.md:L6`; `products/ka-desk/docs/SRS.md:L3-L6`; `products/ka-desk/docs/SDD.md:L3-L6`). The shared flow includes conditional QA stage 1a and names `.behave` as the scenario home (`<CORE>/doctrine/flow/development_flow.md:L42,L56`). These are factual contradictions, not a request for a newer style.
- **If overridden:** Cite the current input or routing contract that supports each retained claim. Do not edit historical ADR decisions to make their old context read as current; the index requires supersession for a reversal (`products/ka-desk/docs/adr/README.md:L3-L8`).
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write these records

None.
