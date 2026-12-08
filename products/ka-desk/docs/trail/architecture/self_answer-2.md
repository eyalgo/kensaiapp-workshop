# Self-answer report — ka-desk architecture records

## Header

- **Companion:** `products/ka-desk/docs/architecture_open_issues.md`
- **Document:** `products/ka-desk/docs/adr/` and `products/ka-desk/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Inputs read:** NFDR Settled (3) · ADR-0001–0009 Accepted · ADR index no Status line · SDD Settled (5) · SRS Settled (6, relevant requirements and acceptance sections) · architecture companion no Status line · SDD owner-answer trail cycle 3 no Status line · architecture decisions introduction no Status line · project card and finish line no Status line · writing bar Settled (1.2.1)
- **Sources re-read:** `<CORE>/doctrine/engineering/languages/README.md` § Gate environment defaults makes the committed CI runner the default environment source. `<CORE>/prompts/gate_suite.md` § The check and § The environment entry distinguish resolution from an explicit override. The Rust and TypeScript environment packets supply their language-specific defaults. No answer depends on a vendor capability claim.

This report records the stand-in's answer to the CI alignment request and the grounds the architecture producer should use when folding it.

## Items worked

### 3.1 — Align the operational constraints and verification map with the accepted CI delivery

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** Accept the correction because the current design requires a CI-checked installer, while the enforcement document still derives its environment from no CI (`products/ka-desk/docs/SDD.md:L335-L335,513-L513`; `products/ka-desk/docs/nfdr.md:L409-L412,589-L594`).

  **Seat.** This is an enforcement correction within the Principal Architect's records. It implements the owner's existing acceptance of installation and CI second, rather than making a new product-value or spending decision (`products/ka-desk/docs/trail/sdd/cycle-3.md:L17-L25`).

  **Framing.** The item requests a correction rather than supplying a drafted constraint, so the verdict is answered. It cites the changed design itself; the downstream rule against widening without an occurrence does not reject this correction (`products/ka-desk/docs/architecture_open_issues.md` § 3.1; `products/ka-desk/docs/SDD.md:L513-L513`).

  **Consistency.** Carry the accepted clean-checkout, applicable-checks, retained-results and same-revision installer obligations into § 8 and § 10. Preserve the existing Behave strategy and native acceptance boundary (`products/ka-desk/docs/SDD.md:L316-L316,335-L339`; `products/ka-desk/docs/nfdr.md:L483-L522`).

  **Environment.** The required workflow was absent when checked on 2026-12-08: `git ls-files .github/workflows` returned no paths, and the existence check for `.github/workflows/ka-desk.yml` returned `False`. That absence describes implementation, not permission to drop the accepted requirement (`products/ka-desk/docs/SDD.md:L335-L335`).

  Keep the future CI obligation distinct from today's local-gate resolution. CI runners govern packet defaults; an explicit environment entry is owed only when the evidence check says so (`<CORE>/doctrine/engineering/languages/README.md` § Gate environment defaults; `<CORE>/prompts/gate_suite.md` § The check). This answer selects no paid runner, toolchain version or override.

  **Failure paths.** Empty collection is not success: the design requires each named test file to exist and collect at least one test (`products/ka-desk/docs/SDD.md:L316-L316`). Missing results or an absent workflow cannot establish a checked image. A failed required check excludes that image; stale or concurrent runs cannot lend success to a different commit's artifact (`products/ka-desk/docs/SDD.md:L335-L335`). Native installation or acceptance can still fail after browser checks pass (`products/ka-desk/docs/nfdr.md:L497-L503`).

  **Limits.** This answer authorizes the document correction, not a claim that CI ran or an installer passed. The design calls these commands acceptance obligations, not authoring-run results (`products/ka-desk/docs/SDD.md:L316-L316`). No product-card field changes are requested.

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot was skipped.

## Raised on this document

### 2.1 — Replace outdated current-state claims with pointers to their owners

- **What the document is owed:** Replace the current-state copies in NFDR RN-6 and the ADR index with pointers, preserving historical records and accepted decisions.
- **Why it is worth a cycle:** A fact in it is now false. RN-6 says the card still has a Python test default and blank languages; the card now supplies Rust/TypeScript checks and languages (`products/ka-desk/docs/nfdr.md:L601-L604`; `system/projects/ka-desk/project.md:L10-L14`). The index names SDD Draft version 4 as current; SDD is Settled version 5 (`products/ka-desk/docs/adr/README.md:L10-L14`; `products/ka-desk/docs/SDD.md:L3-L5`). These are live assertions about other files, unlike the dated inputs recorded for a past revision. The proposed correction replaces those assertions with pointers so they cannot drift again. This new item's confirmation slot remains unanswered for the next round, as the invoked skill requires.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
