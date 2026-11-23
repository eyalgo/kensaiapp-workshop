# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. A decision none of those inputs states, which
> the run wrote into the decisions document, `architecture_decisions.md`, is still a choice to confirm
> here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-82 has each leg's release line print its number of launches, and CONTENT's release line has no place for it
- **Raised by:** Architect — 2026-11-24
- **Which record:** `nfdr.md` § 7, QC-82 (its relaunch sentence and its *verified by*), against
  `CONTENT.md` § Message patterns, *The end-to-end run's lines*, *The release line*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** building QC-82's launch count. The harness cannot print the count on a leg's
  release line without printing a line CONTENT's formula does not allow, and the words around the
  count cannot be written to CONTENT as it stands, because its pattern gives a count no place.
  QC-82's harness test, which fails when "a leg's line lacks its number of launches", cannot pass
  while CONTENT's release line holds.
- **Where it shows:** QC-82, at version 27: "The harness may launch the browser again before it
  fails the leg, up to a fixed number of launches set in the harness, which the leg's line prints",
  and its *verified by*, a `pytester` test that fails when "a leg's line lacks its number of
  launches". The leg's line is the one "Every end-to-end run prints one line per leg naming what it
  drove", the release line. CONTENT, at version 4, *The release line*: "one line for each browser
  that started, in the shape "{Browser} release: {version}"". It names one addition to that shape,
  WebKit's build and library "in brackets after the version", and its two examples are the whole
  line: "Chrome release: {version}" and "WebKit release: {version} ({library} {library release})".
  A line that also prints a number of launches is not in that shape, and the pattern names no
  addition for it. CONTENT's version 4 was written before QC-82 was restated at version 27. RN-36
  says the missed-press failure's words are CONTENT's pattern for a browser that did not start, and
  that the NFDR sets only what that line names, but it says nothing of the release line's words. So
  the two documents cannot both hold, and the NFDR is the later of the two in the documents' order.
- **If a document has to be written:** none beyond the records. Either QC-82 and its *verified by*
  say where the number of launches is printed, if not on the release line, or the release line
  carries it, and then `CONTENT.md`'s *The release line* formula and examples gain a place for the
  count, which is the Content Manager's to write.
- **Answer:** QC-82 stands, and `CONTENT.md` moves. The number of launches stays on the leg's
  line, because a pass that needed a second launch is the run hiding a fault from the reader unless
  that line says so, and the release line is the only line a passing leg prints. Moving the count to
  a line of its own would break QC-82's one line per leg, and it would be a line no form of UX-S12
  governs. The constraint set says what the line names and `CONTENT.md` writes its words (RN-36), so
  the release line's formula and examples are owed a place for the count. That change is carried on
  `products/tracker18/docs/CONTENT_open_issues.md` item 2.1, for the Content Manager. The fold makes
  one clarification here and nothing else. QC-82 says which line is "the leg's line": a started
  browser's release line, which prints the count every time, 1 included. For a browser whose start
  press missed on every launch, the failure line names the number of launches it made, next to the
  fault, the version and the library's release. A browser that failed before any press, with no
  image or no build, prints no count. The *verified by* harness test reads the count from those two
  lines only, and § 10's QC-82 row follows. No record moves. The reasoning is in
  `products/tracker18/docs/trail/architecture/self_answer-35.md` § 3.1 (stand-in answer, not the owner's)
