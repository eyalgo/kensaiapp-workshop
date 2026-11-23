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
- **Answer:** <the owner fills this in>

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
- **Answer:** <the owner fills this in>
