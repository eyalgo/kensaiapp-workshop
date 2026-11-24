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

### 3.1 The missed-press cause says the press "missed the page", and the run only knows it missed the button
- **Raised by:** PM — 2026-11-24
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing. The line already says "missed the button it was aimed at", so it
  departs from the formula's words.
- **Where it shows:** § Message patterns, *A browser that did not start*: "Where the browser's
  pointer press missed the page on every launch the run made". The run checks only whether the
  button on its bare page received the press, and `nfdr.md` § 9 records that in the fault the press
  lands on the page, off its target. The product's line is
  `tests/e2e/failures.py` lines 152 to 154.
- **If a document has to be written:** none beyond `CONTENT.md`, through `product-content`.
- **Answer:** <the owner fills this in>

### 3.2 The formula's step "as the reader types it" has no rule for a step that is a command the run cannot know
- **Raised by:** PM — 2026-11-24
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing. The line names the step without a command.
- **Where it shows:** the same formula asks for the step "with any command, setting or path written
  as the reader types it". The step for a missed press is to start the run again the way the reader
  started it, and the run does not know which command that was. The product's line ends "Start the
  end-to-end run again the same way you started this one." (`tests/e2e/failures.py` line 154).
- **If a document has to be written:** none beyond `CONTENT.md`, through `product-content`.
- **Answer:** <the owner fills this in>

### 3.3 No rule says whether WebKit's bracketed release stands inside a failure line
- **Raised by:** PM — 2026-11-24
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing. The failure line carries the release with its bracket.
- **Where it shows:** the carried grammar allows parentheses only in "(unassigned)". *The release
  line* gives WebKit's line its bracket, "27.2 (playwright 1.65.2)", but no rule says whether that
  bracket stands when a failure line gives the same release. The product's line is
  `tests/e2e/failures.py` lines 153 and 154 ("the release it drove is {release}").
- **If a document has to be written:** none beyond `CONTENT.md`, through `product-content`.
- **Answer:** <the owner fills this in>

### 3.4 "launch" has no row in Terminology
- **Raised by:** PM — 2026-11-24
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing. The word is used for one start of a browser by the run, and nothing
  else.
- **Where it shows:** *The release line* and *A browser that did not start* use "launch" and
  "launches", and § Terminology has no row fixing the word or its rejected alternatives. The product
  prints it on every release line (`tests/e2e/releases.py` line 21) and in two failure lines
  (`tests/e2e/failures.py` lines 153 and 165).
- **If a document has to be written:** none beyond `CONTENT.md`, through `product-content`.
- **Answer:** <the owner fills this in>

### 3.5 No rule says whether the three-sentence limit reaches the end-to-end run's lines
- **Raised by:** PM — 2026-11-24
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing. The added sentence is one sentence.
- **Where it shows:** the carried grammar gives a message at most three sentences. A failure line
  that keeps a launch error's words whole and gains "The run made {launches} of this browser, and on
  each launch before the last, its first pointer press missed." can pass three
  (`tests/e2e/failures.py` lines 161 to 166), as several of the harness's existing failure messages
  already do. No rule says whether the limit reaches them.
- **If a document has to be written:** none beyond `CONTENT.md`, through `product-content`.
- **Answer:** <the owner fills this in>

**How it closes.** `product-content` folds it on its next run exactly as it folds §§ 1–2.
