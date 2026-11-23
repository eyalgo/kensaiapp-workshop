# UXD open issues — tracker18

> Companion to `UXD.md`. The CDO authored the UXD non-interactively; this file holds
> what it could not settle from the inputs (the PRD, the project's finish line and its doctrine, the
> SRS when present, and any context the owner handed over) — and, when a design run has produced
> output for this product, the pointer to it. **Answer inline** — fill each **Answer** / **Confirm-or-override**
> slot — **commit this file**, then re-run `product-uxd`. It folds your answers into the UXD
> and drops the resolved items. When nothing is left open, `product-uxd` **deletes this file**:
> no file = the UXD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/uxd/` — so what you decided, and why, stays readable and citable
> for good.
>
> **A third source of items, and it is not the CDO.** § 3 holds what a seat downstream of the UXD
> found missing while working from documents the UXD fed. It is answered here and folded by the same
> run, but it was never this run's question.
>
> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-11-23, while
> answering `CONTENT_open_issues.md` § 3.1, because that item's change belongs to this document and not
> to `CONTENT.md`. It holds one item, 2.1, whose reasoning is that run's and whose decision is the next
> round's. The UXD itself was not edited.

---

## 1. Open issues — experience questions with no answer yet

None.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

### 2.1 Whether the UXD names the lines the end-to-end run prints as a state, so the verbal language can govern them
- **Drafted into the UXD:** Nothing yet. This is a proposal, raised from outside the UXD. It adds one
  state to § 6, beside UX-S2, for the lines the end-to-end test run prints to the person who runs
  it. The state has two forms: the message of a browser that cannot start, and the line that names
  the release each started browser ran. The state covers these lines only. It does not make the tests
  a screen, and § 10's statement that the tests are outside the tracker's interface stays true.
- **Rationale:** `CONTENT.md` § Scope governs no output of a script a developer runs to check the
  tracker, and tracker17's rule for that clause (its RN-25) says § Scope follows the UXD if the UXD
  ever makes the run's output something the reader is told to read. The UXD does not. Its UX-F1 ends
  at the browser, and § 10 puts the tests outside the interface. The product's later documents do
  tell the reader to read these lines. FDR R-203 has the setup instructions say that each run names the
  release of each browser it drove. R-204 has them say that a run that reaches no container runtime
  fails, naming the setting to change and the step to run. R-208 has the missing WebKit build fail
  and name the step, the folder and the setting. NFDR QC-82 requires the failure and the per-leg
  release line, and PRD § Core Features says the tests "are part of what the reader comes to read".
  The reader meets the failure lines at the moment they are stuck in setup, which is what UX-F1 is
  for. The lines already exist (`tests/e2e/failures.py`, `tests/e2e/releases.py`) and were written to
  the terminal-message pattern by analogy. The verbal language cannot name a rule for them until a UXD
  state does, because each of its rules traces to a state or a concept. The lean is to name the state.
  *Where that lean could be wrong:* the UXD may judge that the tests' output is the repository's
  business and not the experience's. That is a design call, and it is this item's question.
- **If overridden:** `CONTENT.md` § Scope stays as it stands, and these lines keep no wording rule of
  their own. Whoever writes them keeps working by analogy to the carried terminal messages. FDR R-203,
  R-204 and R-208 and NFDR QC-82 still require what the lines must say, and no document says how
  they are worded. If the UXD instead says that the output is deliberately outside the experience,
  `CONTENT.md` § Scope can say so in the same sentence and close the gap in that direction. If
  confirmed, the Content Manager widens § Scope by one clause and adds one message pattern when its
  next run takes up the UXD change.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
