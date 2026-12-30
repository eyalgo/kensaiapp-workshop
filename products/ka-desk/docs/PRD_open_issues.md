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

> This companion was opened at the owner's request, not by a `product-prd` run. It carries the
> owner's words of 2026-12-30 on a screen for one instance, given in a session about the proposal
> `docs/proposals/2026-12-30_ka-desk-instance-screen/brief.md`.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

None.

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 A screen for one instance goes into the requirements
- **Raised by:** Owner, in a session — 2026-12-30
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** Cutting a seed for the instance screen. The PRD leaves out a "whole-instance view", and the finish line says a new screen goes into the PRD first.
- **Where it shows:** `PRD.md` § Out of Scope, "no whole-instance view"; `system/projects/ka-desk/finish_line.md` § *A new part goes into the PRD first, and this file follows*.
- **If a document has to be written:** The CPO folds this into `PRD.md` with `product-prd`.
- **Answer:** "The instance screen circles can show the seed that the project is on." Then, asked what step 2 of the next steps is: "Seed on *instance* screen. It should include the UI and the clickable projects. The breadcrumbs should not be forgotten." (owner's answer)

### 4.2 The requirements change first, and talking to an on-call stays out
- **Raised by:** Owner, in the same session — 2026-12-30
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** Knowing which parts of the proposal enter the PRD now.
- **Where it shows:** The proposal's `brief.md` § *What the instance screen shows* and § *What must exist before this can be built*.
- **If a document has to be written:** The same `PRD.md` revision as 4.1.
- **Answer:** The owner picked the option "Requirements, then seed". The session worded it, not the owner: "The CPO adds this screen to the requirements first. Then the Principal PM cuts the seed. Talking to an on-call stays out, because the core can't offer it to an app yet." The choice is the owner's. (owner's answer)

**How it closes.** `product-prd` folds the answer on its next run exactly as it folds §§ 1–3, and
this file's own lifecycle is unchanged.
