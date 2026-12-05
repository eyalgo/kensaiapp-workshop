# PRD open issues — ka-desk

> Companion to `PRD.md`. The CPO authored the PRD non-interactively; this file holds
> what it could not settle from the inputs. **Answer inline** — fill each **Answer** /
> **Confirm-or-override** slot — **commit this file**, then re-run `product-prd`. It folds
> your answers into the PRD and drops the resolved items. When nothing is left unresolved,
> `product-prd` clears this file: no file = the PRD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies
> this file whole to `docs/trail/prd/` — so what you decided, and why, stays readable
> and citable for good.
>
> **§§ 1–3 are the CPO's own questions. § 4 is not.** It holds what a seat downstream of the PRD —
> one that never wrote a line of it — found missing while working from the documents the PRD
> grounds. Same file, same fold, different asker.

> This companion was opened at the owner's request, not by a `product-prd` run.
> It carries the owner's clarification after answering `DESIGN_open_issues.md` §§ 1.1 and 2.3.
> The owner supplied the answer in this conversation and asked that it reach the PRD before
> the SDD is re-run.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

None.

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 The reference is the expected result, with improvements welcome
- **Raised by:** Owner, through companion-answer — 2026-12-05
- **Tracked by:** This owner-requested companion; no journey item assigned.
- **What it blocks:** Settling the design against a written rule that contradicts the expected reference, or treating the reference as a reason to reject improvements the owner welcomes.
- **Where it shows:** `PRD.md` § UX Notes, "The look is the approved look"; `DESIGN_open_issues.md` §§ 1.1 and 2.3. The reference's water mask is in `docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html:30`; the conflicting no-colour-fade wording is in that material's `README.md:33-34`.
- **If a document has to be written:** The CPO folds this requirement into `PRD.md` with `product-prd`; visual implementation choices remain with the design run.
- **Answer:** The reference is what I am expecting. Keep it, including its soft water edges when the written rules contradict it. I will be happy if KensaiApp improves on it, like the second question in product-design: when something needs my attention, the other animations should quiet down but not completely stop. Preserve the reference as the expected baseline while welcoming improvements of that kind. (owner's answer)

**How it closes.** `product-prd` folds the answer on its next run exactly as it folds §§ 1–3, and
this file's own lifecycle is unchanged.
