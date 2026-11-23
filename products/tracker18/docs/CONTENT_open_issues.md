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

> **No producing run wrote this file.** A `companion-self-answer` run of 2026-11-24, answering
> `products/tracker18/docs/architecture_open_issues.md` item 3.1 in the owner's seat, opened it on
> its own judgment to carry item 2.1. That item asked whether the constraint set or this document
> moves, given that the constraint set's QC-82 has each leg's release line print its number of
> launches and this document's release line has no place for it. The answer keeps QC-82, so the
> change lands here, and `CONTENT.md` is settled, so nothing else beside it would bring this to the
> Content Manager. `CONTENT.md` was not edited. The reasoning is
> `products/tracker18/docs/trail/architecture/self_answer-35.md` § 3.1.

---

## 1. Open issues

None.

## 2. Choices to confirm

### 2.1 The release line gains a place for the number of times the run launched that browser
- **Written into CONTENT.md:** nothing yet. Proposed for § Message patterns, *The end-to-end run's
  lines*, *The release line*: the formula also says how many times the run launched that browser
  before its tests ran, on the same one line, so each started browser still gets exactly one line.
  The line states the count every time, 1 included, and says nothing more about it. It does not
  call the browser unreliable and does not guess why a launch was repeated. WebKit's bracket, with
  its build and its library, stays as it is. Both examples gain the count. How the count is worded,
  and where on the line it sits, are the Content Manager's to write. Nothing else in the pattern
  moves. *A browser that did not start* needs no new formula: when a browser's pointer press missed
  the page on every launch, that is the cause the run established, so the number of launches it
  made is part of that cause under the formula as it stands. The Content Manager may judge
  otherwise.
- **Grounds:** the constraint set, `nfdr.md` at version 27, QC-82: "The harness may launch the
  browser again before it fails the leg, up to a fixed number of launches set in the harness, which
  the leg's line prints", and "Every end-to-end run prints one line per leg naming what it drove".
  Its *verified by* is a harness test that fails when "a leg's line lacks its number of launches".
  For a browser that started, that line is this document's release line. The count has to be on a
  passing leg's line: a pass that took a second launch is the run hiding a fault from the reader
  unless that line says so, and the release line is the only line a passing leg prints. So the
  architecture companion's item 3.1 was answered by keeping QC-82 as it stands and bringing the
  change here (a stand-in answer, not the owner's). The words belong to this document, because the
  constraint set says only what the line names (`nfdr.md` RN-36). UXD UX-S12's release-line form
  names the release the run drove. The count adds one fact to that line and adds no new form, but
  whether UX-S12 needs a word for it is the Content Manager's to judge. The need is real now: the
  harness change that builds the relaunch cannot write its release line to this document as it
  stands.
- **What moves if you override:** QC-82 then has to move the count off the release line, and that
  is the Principal Architect's change, raised back on `architecture_open_issues.md`. Until one of
  the two documents moves, the harness cannot print the count without breaking one of them, and
  the relaunch QC-82 allows cannot ship.
- **Confirm or override:** confirm, with four additions. (1) The count stands in the release line for every browser that started, 1 included, as a number of launches written in a plural form the localization system handles, and it sits outside WebKit's bracket, which keeps only the build and the library. The line stays one complete line in one shape, so no count is joined to a stem by code. (2) A browser whose pointer press missed on every launch gets no release line and no new formula. Its failure line, under *A browser that did not start*, names the number of launches as part of the cause the run established. A browser that failed before any launch, with no image or no build, prints no count, because it made none. (3) The count says how many launches and nothing about why. No word such as "retried", "again", "flaky" or "unreliable" is used, because the run knows how many times it launched and not what each launch did. (4) UXD UX-S12 does not move. Its release-line cell says what the line names and never says that nothing else may appear on it, so the count adds a fact to a form the UXD already has and adds no state. The fold also brings § Scope's sentence, Traceability's UX-S12 note, the Inputs read line and the version up to this, and adds one review note. Reasoning: `products/tracker18/docs/trail/content/self_answer-4.md` (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the verbal language

None.
