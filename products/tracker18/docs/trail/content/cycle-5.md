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
- **Answer:** Say the smaller true thing. In § Message patterns, *A browser that did not start*,
  change "the browser's pointer press missed the page on every launch the run made" to "the
  browser's first pointer press missed the button it was aimed at on every launch the run made".
  The run's check is whether the button on its bare page received the press, and `nfdr.md` § 9
  records that in the measured fault the press reached the page and landed off the button. So "missed
  the page" claims what the run did not establish and what § 9 says is false. The line's own words
  become the formula's. Add the line as a third example, with its placeholders: "WebKit didn't
  start, because on every launch its first pointer press missed the button it was aimed at. The run
  made {launches}, and the release it drove is {release}. Start the end-to-end run again the same way
  you started this one." It says nothing about where the press landed. The reasoning is in
  `products/tracker18/docs/trail/content/self_answer-5.md` § 3.1 (stand-in answer, not the owner's)

### 3.2 The formula's step "as the reader types it" has no rule for a step that is a command the run cannot know
- **Raised by:** PM — 2026-11-24
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing. The line names the step without a command.
- **Where it shows:** the same formula asks for the step "with any command, setting or path written
  as the reader types it". The step for a missed press is to start the run again the way the reader
  started it, and the run does not know which command that was. The product's line ends "Start the
  end-to-end run again the same way you started this one." (`tests/e2e/failures.py` line 154).
- **If a document has to be written:** none beyond `CONTENT.md`, through `product-content`.
- **Answer:** Say the step in words and write no command. The clause "written as the reader types
  it" applies where the run knows the text, such as WebKit's install command or the setting that
  chose a folder. For a press that missed on every launch, the one step is to start the end-to-end
  run again, and the run cannot see how the reader started it. So the line says "Start the
  end-to-end run again the same way you started this one." and invents no command, because a command
  the run did not establish would be a guess about the reader's machine. The sentence is one
  imperative and promises nothing. It never says the next run will pass, because the run knows only
  that the press missed on every launch it made. This takes the one form that occurs, the restart
  step. A step that needs another command the run cannot know is answered "not until it occurs".
  The release line's ban on "again" is about the count, and here "again" names the reader's act. The
  reasoning is in `products/tracker18/docs/trail/content/self_answer-5.md` § 3.2 (stand-in answer,
  not the owner's)

### 3.3 No rule says whether WebKit's bracketed release stands inside a failure line
- **Raised by:** PM — 2026-11-24
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing. The failure line carries the release with its bracket.
- **Where it shows:** the carried grammar allows parentheses only in "(unassigned)". *The release
  line* gives WebKit's line its bracket, "27.2 (playwright 1.65.2)", but no rule says whether that
  bracket stands when a failure line gives the same release. The product's line is
  `tests/e2e/failures.py` lines 153 and 154 ("the release it drove is {release}").
- **If a document has to be written:** none beyond `CONTENT.md`, through `product-content`.
- **Answer:** The bracket stands. The release is one value, and wherever a line in this pattern names
  a browser's release, it is spelled as the release line spells it. For WebKit that is the version,
  then the library and its release in brackets, as in "27.2 (playwright 1.65.2)". The failure line
  copies that spelling whole, and never drops the bracket or moves it out. Two spellings of one value
  would make the reader match a failure line against the other browsers' release lines by eye, the
  split RN-11 refuses for a status word. The carried rule on parentheses does not reach it, because
  the pattern already gives the release its bracket, and where the two meet this document's rule
  governs. The answer rests on a fact the formula does not state yet, so the fold adds it: a failure
  line for a press that missed on every launch names the release the run drove. `nfdr.md` QC-82
  requires it ("the version the browser reports and, for WebKit, the library's release"), and the
  release line's own text says that line stands in its place. Where the driver reports no release,
  the line names none and leaves no empty phrase. It never says the release is current. The
  reasoning is in `products/tracker18/docs/trail/content/self_answer-5.md` § 3.3 (stand-in answer,
  not the owner's)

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
- **Answer:** Add one row to § Terminology. The concept is one start of a browser by the end-to-end
  run, counted. The term is "launch", as in "the run launched Chrome" and "2 launches", with the
  count a numeral and its noun in a plural form the localization system handles. Rejected: "attempt",
  "try" and "retry", which say why a launch was repeated when the release line says only how many
  (RN-19); "run", which already names the whole end-to-end run; "start", because "didn't start" is a
  browser's outcome after all its launches and "start the end-to-end run" is the reader's act, so one
  word would name three things; and "session", which names a mechanism. The row's note says the
  release line's count says how many and nothing about why, and that on a failure line the missed
  press is the cause the run established, and the line says so. Checked 2026-11-24: tracker17's
  `CONTENT.md`, which this document carries, never uses "launch", so the row collides with no
  carried term. The product prints the word on every release line and in two failure lines, so the
  occurrence bar is met. The reasoning is in
  `products/tracker18/docs/trail/content/self_answer-5.md` § 3.4 (stand-in answer, not the owner's)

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
- **Answer:** Yes, the limit reaches them. The pattern already says so: its sentences "follow the
  grammar rules above and the carried ones", and the carried rule is at most three sentences of at
  most 20 words each. The fold makes it plain with one sentence. The limit counts the sentences the
  run writes about a browser, and the verbatim message that a browser, runtime or framework prints
  after the line stays outside it, as § Scope already says. The launch count and the miss are one of
  the three sentences or a clause inside one, never a fourth. A line whose cause takes two sentences
  has room for the launch sentence as its third, and a cause that takes three carries the count
  inside one of them. A line already over three, such as the WebKit build message, which I count at
  seven sentences, is a finding for a change that publishes text, and nothing is edited here. If
  three sentences cannot carry what a reader must do, that is a finding back to this seat in that
  change's `change_text.md`, and not a line left over the limit. The reasoning is in
  `products/tracker18/docs/trail/content/self_answer-5.md` § 3.5 (stand-in answer, not the owner's)

**How it closes.** `product-content` folds it on its next run exactly as it folds §§ 1–2.
