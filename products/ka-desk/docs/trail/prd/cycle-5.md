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

> **This companion was opened by a `companion-answer` session on the owner's word, not by a
> `product-prd` run.** The PRD settled at version 4 on 2026-11-25 and its companion was removed, so
> this document's loop had no other channel. The item below came from `fdr_open_issues.md` § 2.1,
> which asks what a started move shows after ka-desk restarts. The owner answered there on 2026-11-25
> and asked for the PRD to be opened, because the answer adds to the PRD's gate.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

None.

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 The journey server must also give when a run started
- **Raised by:** Principal PM, walking the FDR's open issues with the owner — 2026-11-25
- **Tracked by:** none. No seed watches this item yet.
- **What it blocks:** `fdr.md` R-93. After ka-desk restarts, a move whose run is still going cannot
  show how long ago its run started, because ka-desk keeps no record of when the move was asked for.
- **Where it shows:** PRD § Gates & External Dependencies lists what the journey server does not give
  yet, and the start time of a run is not on that list. The owner asked: "why can I see the time in
  `kensaiapp-panel` and in `ka-desk` I won't be able to see?" The panel shows a running row as
  "running total" and a time (`core/tools/kensaiapp-panel/hooks/register.tsx`, its running-total
  text), taken from KensaiApp's own walk board, so KensaiApp already records when a run started. The
  owner's direction on the FDR's companion: the journey server gives that time, and ka-desk always
  shows it.
- **If a document has to be written:** none. The PRD's gate changes, by `product-prd`.
- **Answer:** The journey server gives when a run started, and the PRD's gate lists it until it does, as answered in `fdr_open_issues.md` § 2.1. (owner's answer)
