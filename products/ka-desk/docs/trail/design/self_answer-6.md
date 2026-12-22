# Self-answer report — DESIGN.md

This report records the permission decision left for the owner and the bounded approval recommended after reviewing the design language.

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-07
- **Sources re-read:** None outside the repository and supplied KensaiApp contracts. The recommendation concerns execution authority; it relies on no vendor-behaviour claim.
- **Inputs read:** DESIGN Draft (version 4) · DESIGN companion no Status line · DESIGN owner-answer cycle 3 no Status line · prior self-answer report 5 no Status line · project card no Status line · finish line no Status line · writing bar Settled (version 1.2.1)

## Items worked

None this run.

## Left for the owner

### 1.2 — The required format check needs an authorized execution

- **Bucket:** 1. Open issues
- **Verdict:** left for the owner
- **Why:** The companion requests registry access to fetch and execute a public package after a recorded approval rejection (`products/ka-desk/docs/DESIGN_open_issues.md:L14-L24`). I classify that permission as a security-risk decision reserved for the owner by the answering prompt (`<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md:L101-L120`). The linter choice is already prescribed; this question concerns permission to execute it, rather than choosing a technical approach (`<CORE>/../skills/cdo/.claude/skills/product-design/prompts/rich.md:L207-L215`). A stand-in answer cannot grant runtime approval or override a refusal (`<CORE>/prompts/codex_execution.md:L21-L32`).
- **The answer I would have given:** Approve only `npx @google/design.md@0.4.0 lint products/ka-desk/docs/DESIGN.md`, from the instance root, with the registry access needed for that invocation. Have the next design-authoring run request actual command approval before execution. This is a recommendation, not authorization. Grant no blanket interpreter access, override no refusal, and require the actual lint result before closing validation (`<CORE>/prompts/codex_execution.md:L21-L32`; `products/ka-desk/docs/DESIGN_open_issues.md:L21-L24`).
- **Soundness:** The item correctly separates execution authority from successful validation, so permission alone cannot settle it (`products/ka-desk/docs/DESIGN_open_issues.md:L21-L24`). I treat it as one question: the lint result is its completion condition, not an independently answerable half.
- **Settled decisions:** Keep the owner's soft water-edge choice and continuing quieter motion while something waits; both answers are recorded in the actual owner-answer trail (`products/ka-desk/docs/trail/design/cycle-3.md:L10-L34`). The recommendation changes neither visual decision. The design-authoring step owns running the machine gate and routing its diagnostics (`<CORE>/../skills/cdo/.claude/skills/product-design/SKILL.md:L308-L327`).
- **Failure paths:** With absent output, another registry error, or refused approval, leave validation unresolved and distinguish refusal from an executed failure (`<CORE>/prompts/codex_execution.md:L26-L32`; `products/ka-desk/docs/DESIGN_open_issues.md:L21-L24`). If results are supplied instead, require them to cover the revision being assessed. A stale result or concurrent edit cannot establish validation of the current file, because the gate applies to the design language the producing run wrote (`<CORE>/../skills/cdo/.claude/skills/product-design/SKILL.md:L308-L313`).

## Skipped

None this run. The companion had zero filled answer slots and one open item when read on 2026-12-07 (`products/ka-desk/docs/DESIGN_open_issues.md:L8-L33`).

## Companions opened

None this run.

## Launchers owed

None this run.

The permission slot stays at its placeholder (`products/ka-desk/docs/DESIGN_open_issues.md:L25-L25`). No producer run is owed when no answer is ready to fold and no item was raised or split, under `companion-self-answer` Step 6.
