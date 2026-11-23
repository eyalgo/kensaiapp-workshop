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
> was answering `products/tracker18/docs/PRD_open_issues.md`, whose item 4.1 carries the owner's
> ruling of 2026-11-23, "Use WebKit.": the automated checks run in headless WebKit, Safari's engine,
> in place of the released Safari. This finish line restates the PRD's browser bar in its paragraph
> *Where each bar is checked*, and the item did not name it. The PM raised the ruling on the PRD,
> SRS, SDD, FDR and architecture companions, and none of them reaches this file. `product-prd` folds
> the PRD only, so this file exists to carry the change here. Its reasoning is in
> `products/tracker18/docs/trail/prd/self_answer-4.md` § Companions opened.

---

## 1. Open issues — questions about the terminus with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 Every automated check runs in Chrome, Firefox and headless WebKit, not in the released Safari
> Raised by a `companion-self-answer` run on 2026-11-23, not written by a `project-finish-line` run. The run was answering item 4.1 of `products/tracker18/docs/PRD_open_issues.md`, which carries the owner's ruling "Use WebKit." in its Answer slot. That item names the PRD's lines on the browser bar, and this finish line repeats them in its paragraph *Where each bar is checked*. The run left `finish_line.md` unchanged and raised the change here.
- **Drafted into the finish line:** Nothing yet. The paragraph *Where each bar is checked* reads:
  "Every automated check in these bars passes in each of the three supported browsers: Chrome,
  Firefox and, where the machine is a Mac, Safari, at the release of each that is current on the day
  of the check. The owner may make each of their own pass/fail calls in any one of the supported
  browsers the machine has." The proposed text is: "Every automated check in these bars passes in
  the release of Chrome and of Firefox that is current on the day of the check, and in headless
  WebKit, Safari's engine, in place of the released Safari. Safari stays a supported browser where
  the machine is a Mac, and the owner may make each of their own pass/fail calls in any one of the
  supported browsers the machine has, the released Safari included." The paragraph keeps its
  citation of the PRD's § Success Metrics and § UX Notes, *Where people use it*, and its sentence on
  Edge. The wording should follow whatever the PRD's fold of its item 4.1 settles on, because this
  paragraph restates the PRD and does not decide the bar itself.
- **Rationale:** The owner ruled on 2026-11-23 that the end-to-end layer's Safari leg runs in
  headless WebKit, because the released Safari, driven through `safaridriver`, stops whenever its
  window loses focus, and so cannot run unattended on the owner's Mac (the owner's words are quoted
  in `products/tracker18/docs/PRD_open_issues.md` § 4.1). The PRD's item 4.1 carries that ruling to
  the PRD, whose § Success Metrics this paragraph restates. Once the PRD folds it, this finish line
  would still ask for an automated check in the released Safari, which no suite will drive. That bar
  could not then pass, and the project could not reach its finish line as written. The ruling leaves
  Safari a supported browser for the operator and leaves the owner free to make their own calls in
  it, and the proposed text keeps both. It says nothing about Firefox, so Firefox stays the released
  browser. One case the proposed text does not settle: headless WebKit's version is the one the
  browser-engine library ships, not a release Apple publishes, so "current on the day of the check"
  does not read the same way for it. That is the PRD's to state, and this paragraph should repeat
  what the PRD says.
- **If overridden:** The paragraph keeps the released Safari, and it then asks for a check the
  owner has ruled out, so this bar could not be met as written. The terminus itself does not move
  either way. Only where the checks run changes.
- **Confirm or override:** confirm, with one addition. The PRD has since settled at version 5, and
  the paragraph follows its § Success Metrics. Keep the proposed text, and after its first sentence
  add the PRD's own limit: "Headless WebKit stands in for the released Safari, so the automated
  checks do not show what only the released Safari does." Attach no "current on the day" clause to
  headless WebKit, since the PRD attaches none. Add `products/tracker18/docs/trail/prd/cycle-5.md`
  § 4.1 to the paragraph's citations, beside the PRD's § Out of Scope entry *Automated checks in the
  released Safari*. Reasoning: `system/projects/tracker18/trail/finish_line/self_answer-2.md`
  (stand-in answer, not the owner's)
