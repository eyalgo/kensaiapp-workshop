# Finish line open issues — tracker18

> Companion to `finish_line.md`. The CPO declared the finish line non-interactively; this file holds what it
> could not settle from the inputs (the settled PRD and the project card).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**,
> then re-run `project-finish-line`. It folds your answers into the finish line and drops the resolved items.
> When nothing is left open, `project-finish-line` **deletes this file**: no file = the finish line is declared.
>
> **Commit before re-running.** The run that finishes clean removes this file, and git refuses to
> remove a file carrying uncommitted edits — so an uncommitted answer stops that run before it can
> commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies this file
> whole to `trail/finish_line/` — so what you decided, and why, stays readable and citable for good.
>
> **This file was opened by `companion-self-answer`, not by a `project-finish-line` run.** That run
> was answering `products/tracker18/docs/PRD_open_issues.md`, whose item 4.1 drops Edge from the
> supported browsers and names this finish line as restating the four. No companion carried the
> change to this file, and `product-prd` folds the PRD only, so this file exists to carry it. Its
> reasoning is in `products/tracker18/docs/trail/prd/self_answer-3.md` § Companions opened.

---

## 1. Open issues — questions about the terminus with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 Every automated check passes in three supported browsers, not four: Chrome, Firefox and, on a Mac, Safari
> Raised by a `companion-self-answer` run on 2026-11-20, not written by a `project-finish-line` run. The run was answering item 4.1 of `products/tracker18/docs/PRD_open_issues.md`, which the owner had already confirmed. That item names this finish line's paragraph *Where each bar is checked* as still listing Edge. The run left `finish_line.md` unchanged and raised the change here.
- **Drafted into the finish line:** Nothing yet. The paragraph *Where each bar is checked* reads:
  "Every automated check in these bars passes in each of the four supported browsers: Chrome, Edge,
  Firefox and Safari, at the release of each that is current on the day of the check. The owner may
  make each of their own pass/fail calls in any one of the four." The proposed text is: "Every
  automated check in these bars passes in each of the three supported browsers: Chrome, Firefox and,
  where the machine is a Mac, Safari, at the release of each that is current on the day of the check.
  The owner may make each of their own pass/fail calls in any one of the supported browsers the
  machine has." The paragraph keeps its citation of the PRD's § Success Metrics and § UX Notes,
  *Where people use it*.
- **Rationale:** The paragraph restates two PRD sections, and both are narrowing. The owner ruled on
  2026-11-20 that Edge is dropped if its container image does not set up without trouble on
  Apple-silicon Macs (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1). The measurement
  found that it does not, and ADR-0008 records that
  (`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`).
  The owner then confirmed PRD item 4.1 with "If edge is too complicated to set-up, then we won't use
  it." The SRS, the SDD and the FDR are already settled on the three browsers. Left alone, this finish
  line would name a bar no document asks for and no suite runs, because no leg drives Edge, so the
  bar could never pass. Safari is named "where the machine is a Mac" because Safari runs only on a Mac
  (`products/tracker18/docs/PRD.md` § UX Notes, *Where people use it*). On a machine that is not a Mac,
  the bar is met in Chrome and Firefox. The owner's own calls name "the supported browsers the machine
  has" for the same reason: "any one of the four" would offer Safari on a machine that cannot run it.
- **If overridden:** The paragraph keeps Edge, and a bar stays that no suite in the design can pass,
  so the finish line could not be reached as written. The terminus itself does not move either way.
  Only the list of browsers its checks run in changes.
- **Confirm or override:** confirm — reasoning in `system/projects/tracker18/trail/finish_line/self_answer-1.md` § 2.1.
