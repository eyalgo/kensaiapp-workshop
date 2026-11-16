# Writing bar open issues — kensaiapp-workshop

> Companion to `system/doctrine/writing_bar.md` — the bar every document authored in this instance is
> held to. The Content Manager settled that bar without stopping to interview you; this file holds
> the calls it made and wants your sign-off on, each with the reason behind it and what moves
> underneath it if you override, plus the few things it genuinely could not settle.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**,
> then re-run `kensaiapp-writing-bar`. It folds your answers in and drops the resolved items. When
> nothing is left open it **deletes this file**: no file = the writing bar is settled.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git refuses to
> remove a file with uncommitted edits in it — so an uncommitted answer stops that run before it can
> commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the Content Manager folds them in, it first copies
> this file whole to `system/doctrine/trail/writing_bar/` — so what you decided, and why, stays
> readable and citable for good.

---

## 2. Choices to confirm

### 2.1 A fact about what a commit changed is sourced and dated by the commit itself
- **Written into the writing bar:** "In a commit body, a fact about what that commit changes was
  checked against the commit itself. It names no further source, and the commit's own date is the
  date it was checked. Any other fact in a commit body names its source, and its date where it can
  change, as above." (§ 1.4, last paragraph)
- **Grounds:** None: the Content Manager's call, made to keep the bar coherent. Your answer in
  `system/doctrine/trail/writing_bar/cycle-2.md` § 1.1 puts § 1.4 over every commit body. § 1.4 says
  a fact names where it was checked and, if it can change, the date. Read strictly, that fails almost
  every commit, because a body saying what its commit changed names no file or command. The diff and
  the date already sit in the commit, so this run reads them as that source and date. If you
  override, say what a commit body must cite for such a fact instead, or "no exception". On "no
  exception", the last paragraph of § 1.4 is removed.
- **Confirm or override:** Confirm. — owner, 2026-11-17
