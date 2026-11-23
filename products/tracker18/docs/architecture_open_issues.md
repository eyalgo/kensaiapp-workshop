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

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry items 3.1 and 3.2, because both records are settled and nothing else
> beside them would bring these to the Principal Architect. Neither record was edited.

---

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 The pinned WebKit build's mouse presses miss their target on some runs, and ADR-0009 says nothing of it
- **Raised by:** PM — 2026-11-23
- **Which record:** `adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md`
  § Decision (the WebKit leg, from the build the pinned Playwright release bundles), and `nfdr.md`
  QC-82 with SRS CP-810's reading that a test gives the same result in every run
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** the end-to-end layer passing whole in the WebKit leg. The carried browser
  tests that click are red under `webkit` on some runs and green on others, with no change to the
  code or the tracker.
- **Where it shows:** WebKit 27.2, the build `playwright==1.65.2` installs, on the owner's Mac
  (macOS 26.6.2). On a run where the fault is present, the page's window reports `screenX` and
  `screenY` of `-10000`, and a mouse press sent at (60, 60) reaches the page at about
  (-1141, 1159), on the `html` element, so no pointer click reaches its target. A bare page with one
  button and no harness code fails the same way. A keyboard Enter and a dispatched click reach the
  button. Measured on 2026-11-23: in five full or targeted runs of the WebKit cases, the fault was
  present in three (every case that clicks failed at its first click, as `This step waited 15
  seconds for exactly one visible button whose name contains 'Create' …`) and absent in two. Two
  later runs the same day of `pytest tests/e2e/test_first_project.py tests/e2e/test_tasks.py -k
  webkit` found it absent (`1 failed, 13 passed` both times, the one red case failing for a reason
  that is not the click). ADR-0009 decides the leg on that build and states no answer for a build
  whose pointer events do not reach the page: whether the pin moves to a build that delivers them,
  whether the leg clicks in a way that does not go through the pointer, or whether something else
  holds. The harness does not branch on the leg or the machine (QC-82), so it cannot work around
  the fault on its own without a decision here.
- **If a document has to be written:** none beyond the records. A change to the decision is
  `product-architecture`'s.
- **Answer:** No decision in ADR-0009 moves: the library, the build fetched at setup and the pin
  stand, and the fold records the fault as a constraint and a dependence, in four parts. (1) **The
  pin stays at `playwright==1.65.2`.** It is the newest release (PyPI, read 2026-11-23), so no later
  build exists to move to, and an earlier one is not measured to be free of the fault. ADR-0009
  already lets a change move the pin, and the change that measures a release delivering the press
  moves it. (2) **The WebKit leg presses through the pointer, as the other two legs click through
  WebDriver.** No adapter puts a dispatched event, a key or a forced click in place of a press. SRS
  § 8's first rule has a test that drives a browser pass in each of the three legs, and the same
  test has to check the same act in each. A dispatched click skips hit-testing, which is where a
  page built of depth and 3D transforms is likeliest to differ between engines. It would also empty
  the departing-mark test's reading of whether a button holds focus on a click (ADR-0009
  § Consequences; SDD § Open Questions). The new constraint traces there, and to QC-74's one port. It
  is verified by a layer-6 walk of `tests/e2e/`. (3) **QC-82 counts a browser whose pointer press
  does not reach the page as a browser that has not started.** When the harness starts a leg, it
  presses one button on a bare page through the port, in every leg, so no leg is singled out. When
  the press misses, the leg fails and does not skip. The failure names the fault, the build's version
  and the library's release, once, in place of every clicking case failing at its first click. The
  harness may launch the build again before it fails the leg. The number of launches has a fixed
  limit, the run's line for the leg prints it, and no test is ever run again. The change design sets
  the limit and measures whether a fresh launch clears the fault. While the fault is present on
  every launch, the WebKit leg fails, and that failure is correct, because SRS AC-2 needs the leg to
  pass. (4) **The Playwright dependence gains one fact.** The leg rests on the bundled build
  delivering a pointer press to the page in a headless window. On 2026-11-23 that was measured false
  on some runs: WebKit 27.2 on macOS 26.6.2, with `screenX` and `screenY` at `-10000`. ADR-0009 is
  Accepted, so the fact is stated in the NFDR, in QC-82's trace and § 9's layer-5 notes. The next
  record that supersedes ADR-0009 also states it. The reasoning is in
  `products/tracker18/docs/trail/architecture/self_answer-34.md` § 3.1 (stand-in answer, not the owner's)

### 3.2 ADR-0009 says every end-to-end test runs once in each leg, and a test that opens no page runs once
- **Raised by:** PM — 2026-11-23
- **Which record:** `adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md`
  § Decision, line 37
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing is unbuilt; the record now says something the suite does not do.
- **Where it shows:** line 37: "The end-to-end layer, under `tests/e2e/`, has three legs, and every
  test runs once in each." `tests/e2e/` now holds two tests that open no page and drive no browser,
  among them `test_start_command.py`'s test of the real start command, and each is collected once
  with no browser id: the collection lists 50 ids, 16 under `chrome`, 16 under `firefox`, 16 under
  `webkit` and 2 with none. The draft for the fold: "every test that opens a page runs once in
  Chrome, once in Firefox and once in WebKit; a test that opens no page runs once". The SDD's TS-1
  states the same sentence and is raised on its own companion.
- **If a document has to be written:** none.
- **Answer:** The draft's distinction is right. It is put in the SRS's words, and it does not go
  into ADR-0009's line 37. That record is Accepted and is never rewritten. Its sentence was true on
  the morning it was accepted, before the two tests that drive no browser were added that evening.
  A new record that only corrects a count fails the significance test, because no decision moves.
  So the fold puts the corrected count in the NFDR: in § 9's layer-5 notes, beside QC-82. In SRS
  § 8's own words, and as SDD version 9's § 4 TS-1 now puts it, the sentence is: "every test that
  drives a browser runs once in Chrome, once in Firefox and once in WebKit, and a test that drives
  no browser runs once." It names the harness's `browser` fixture as the mechanism, and it traces to
  SRS § 8's first rule and SDD § 4 TS-1. ADR-0009's line stays as written, the record of what was
  decided then, the way ADR-0009 itself treats ADR-0004's line on Edge. The next record that
  supersedes ADR-0009 states the corrected sentence, beside the dependence § 3.1's answer names. The
  reasoning is in `products/tracker18/docs/trail/architecture/self_answer-34.md` § 3.2 (stand-in
  answer, not the owner's)
