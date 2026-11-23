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

---

## 1. Open issues

None.

## 2. Choices to confirm

None.

## 3. Raised from downstream — an item from a seat that did not write the verbal language

### 3.1 Whether the language governs the lines the end-to-end run prints to the person who runs it
- **Raised by:** PM — 2026-11-23
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** no seed; the end-to-end run's terminal lines have no wording standard behind
  them. § Scope says the language "governs no output of a script a developer runs to check or measure
  the tracker", and the end-to-end run is such a script. Yet its lines are read by the owner and by a
  stranger following the setup instructions: one release line per leg (`tests/e2e/releases.py`), and
  the message of a leg that cannot start, which names the setup step to run (`tests/e2e/failures.py`,
  `NoRuntime` and `WebKitNotInstalled`; FDR R-204 and NFDR QC-82 ask for them). Those strings were
  written by analogy to the carried terminal-message pattern, with no rule stating it.
- **Where it shows:** the strings in `tests/e2e/failures.py` and `tests/e2e/releases.py`. One
  question rides with it: the carried banned table bars "above, below, left, right" as words that
  locate a control (`products/tracker17/docs/CONTENT.md:203`), and the WebKit message's Linux form
  says "administrator rights" (`tests/e2e/failures.py:123`, from FDR R-205). If the language comes to
  govern these lines, does that row reach a "rights" that locates nothing?
- **If a document has to be written:** none — a line in `CONTENT.md` § Scope, and, if the scope
  widens, the message pattern these lines follow, written by the Content Manager through
  `product-content`.
- **Answer:** <the owner fills this in>

**How it closes.** `product-content` folds it on its next run exactly as it folds §§ 1–2.
