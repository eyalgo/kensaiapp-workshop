# CONTENT open issues — tracker18

> Companion to `CONTENT.md`. The Content Manager authored the verbal language non-interactively;
> this file holds the calls it made and wants your sign-off on — each with the reason behind it,
> and what moves underneath it if you override — plus the few things it genuinely could not
> settle.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**,
> then re-run `product-content`. It folds your answers into `CONTENT.md` and drops the resolved
> items. When nothing is left open, `product-content` **deletes this file**: no file = the verbal
> language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git refuses
> to remove a file with uncommitted edits in it — so an uncommitted answer stops that run before
> it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the Content Manager folds them in, it first copies
> this file whole to `docs/trail/content/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 comes from outside this run.** The verbal language is read by everyone who writes a string,
> and a seat downstream can find a pattern it has no rule for. It is recorded there, answered here,
> and folded by the same run.
> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry item 3.1, because `CONTENT.md` is settled and nothing else beside it
> would bring this to the Content Manager. `CONTENT.md` was not edited.

---

## 1. Open issues

None.

## 2. Choices to confirm

None.

## 3. Raised from downstream — an item from a seat that did not write the verbal language

### 3.1 The UXD now names the end-to-end run's lines as a state, and § Scope still leaves them out
- **Raised by:** PM — 2026-11-23
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** no seed; the end-to-end run's lines still have no wording standard behind them,
  though the condition RN-17 set for giving them one now holds.
- **Where it shows:** `docs/UXD.md` at version 4, line 337: UX-S12, *The end-to-end run's lines*, a
  state with three forms — a browser that cannot start, the run's own tracker that cannot start, and
  the release line of each browser that started — covering those lines only. `docs/CONTENT.md` § Scope
  (lines 26 to 28) still says the language "governs no output of a script a developer runs to check or
  measure the tracker", and RN-17 (lines 481 to 489) says that if the UXD adopts the state, the next run
  of this skill widens § Scope by one clause that governs only those lines and adds one message pattern
  for them. The UXD adopted it after `CONTENT.md` reached version 3. The lines are in
  `tests/e2e/failures.py` and `tests/e2e/releases.py`. One case sits beside UX-S12's forms and outside
  them: the line printed when a tracker a test started does not stop and is killed
  (`tests/e2e/failures.py` lines 183 to 187, "… so the end-to-end run killed it."). Whether the widened
  scope reaches it, and so whether "killed" may stand there, is for the same fold.
- **If a document has to be written:** none — the § Scope clause and the message pattern RN-17 names,
  written by the Content Manager through `product-content`.
- **Answer:** <the owner fills this in>

**How it closes.** `product-content` folds it on its next run exactly as it folds §§ 1–2.
