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

### 2.1 QC-82 says a press that "does not reach the page" fails the leg, and the measured fault reaches the page and misses the button
> Raised by the `companion-self-answer` skill on 2026-11-24, and written by no `product-architecture`
> run. It came out of reading QC-82 and § 9 of `nfdr.md` side by side while answering item 3.1 of
> `products/tracker18/docs/CONTENT_open_issues.md`. It is a proposed change and not a drafted
> decision, and it sits here because a change to the NFDR reaches it only through this file. The
> run's reasoning is in `products/tracker18/docs/trail/content/self_answer-5.md`.

- **Lands in:** `nfdr.md` QC-82, in the sentence "A browser whose pointer press does not reach the
  page has not started either", and in the review note that restates QC-82 with the same words
  ("Item 3.1, the missed presses").
- **Drafted into the records:** Nothing. This item proposes a change and no record carries it. The
  proposal is that both places say a press that does not reach its button, in place of one that does
  not reach the page.
- **Rationale:** § 9's *pointer press* bullet records the measured fault: a press sent at (60, 60)
  "reached the page at about (-1141, 1159), on the `html` element", measured on 2026-11-23. So in the
  fault the press reaches the page and misses the button. QC-82's next sentences say the harness
  "presses one button on a bare page" and that the leg fails "when that press misses". A reader who
  takes only the first sentence could build a check that the press reached the page, and that check
  passes in the measured fault, so the leg would pass where QC-82 wants it to fail. The harness's own
  check is the right one: `_press_reaches` in `tests/e2e/starting.py` says whether the button
  received the press. The code is not at fault. The sentence is.
- **If overridden:** QC-82 and its review note keep their words, and the wording stays looser than
  § 9's measurement. The verbal language does not move either way, because `CONTENT.md` says "the
  button it was aimed at" on the answer to item 3.1 of its own companion.
- **Confirm or override:** confirm, with three additions. QC-82's sentence becomes "A browser whose
  start press does not reach the button it was aimed at has not started either", in CONTENT's words
  and the words `StartPressMissed` prints. (1) RN-36 is not rewritten. It is a Review Note and was
  loose when written, so its bullet *Item 3.1, the missed presses* keeps its words and gains a
  *Corrected at version 29* note pointing at the new Review Note, the form RN-28's *What the files
  say* bullet already carries. The Version line's account of version 27 stays as history too.
  (2) The same loose words sit in § 9's bullet heading, "The WebKit leg rests on its build
  delivering a pointer press to the page in a headless window", and in QC-82's trace, which cites
  that heading. In the measured fault the press was delivered to the page at the wrong point, so
  the heading becomes "delivering a pointer press to the point it was aimed at in a headless
  window", and QC-82's trace follows it. (3) Nothing else moves. QC-82's rule, its harness test,
  § 10's QC-82 row and every record stay, and `_press_reaches` already checks the right thing. The
  reasoning is `products/tracker18/docs/trail/architecture/self_answer-36.md` § 2.1.
  (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 The stand-ins for the browser libraries in the harness's unit tests have no home and nothing verifies them
- **Raised by:** PM — 2026-11-24
- **Which record:** `nfdr.md` QC-64 ("one verified fake per contract"), read beside QC-74, QC-19 and
  § 9's layer table
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing fails today. The harness's unit tests stand in for the browser
  libraries with fakes written inside each test module, and no suite checks any of them against the
  real library, so a fake can drift from what Selenium or Playwright really does and every unit test
  built on it still passes.
- **Where it shows:** `tests/unit/test_e2e_drivers.py` (`FakeDriver`, `FakeElement`) and
  `tests/unit/test_e2e_webkit.py` (`FakePage`, `FakeBrowser`, `FakeLocator` and the rest), each
  defined in its test module. QC-64 asks for one fake per contract, verified against the real
  implementation, and § 9 places each contract's suite at layer 2. But QC-74 and QC-19 let only
  `tests/e2e/` import Selenium or Playwright, so no checked mock can be built from the real classes
  in `tests/unit/`, and a layer-2 run may start no real browser. The records do not say whether QC-64
  reaches a third-party browser library, where its stand-ins live, or what checks them.
- **If a document has to be written:** none beyond the records. Either QC-64 says it does not reach
  the browser libraries and why, or the NFDR names where their stand-ins live and the layer whose
  run checks them against the real library.
- **Answer:** Both halves, and the second governs. (1) QC-64 does not reach the browser libraries.
  Its text covers the contracts `application/contracts.py` states, `save` and `now`, and its walk
  reads only those. QC-64 should say so in one sentence, because this item shows a reader taking it
  wider. (2) That leaves the stand-ins under the testing rule itself, and the NFDR should say how
  they meet it, in a new entry. The pinned `testing_doctrine.md`, version 2.13.1, § *Below
  end-to-end, a test's double is the language's checked library mock*, says a double at layers 1 to
  4 is the checked mock, `create_autospec(<class>, spec_set=True, instance=True)` in Python. A
  hand-written fake is allowed for a running process's handle, but it must then pass a layer-2
  contract suite run against the real thing, and a layer-2 run may start no browser. So that
  allowance cannot be met here. The entry says: the harness's unit tests stand in for a Selenium or
  Playwright object only with a checked mock built from the pinned library's own class, and define
  no class of their own in its place. The mock refuses a method or an argument the real class
  lacks, and it follows the class each time the pin moves (QC-39). What the library does beyond
  its interface is checked at layer 5, where every leg drives the real adapter. So the unit tests
  of the two adapters, `tests/e2e/drivers.py` and `tests/e2e/webkit.py`, may import their own
  library to build those mocks, and no other module outside `tests/e2e/` may. QC-74's text already
  allows that: it forbids a library type only "above the harness", and an adapter's own tests are
  not above it. The import walk, `tests/architecture/test_selenium_imports.py`, is stricter than
  QC-74 and changes with this entry. Replacing a library still touches its adapter and that
  adapter's tests, as it does today, when the stand-ins copy the library's methods by hand. The
  entry's checks are that walk with its narrower allowance, and a layer-6 walk that fails on a class
  in an adapter's unit tests that the adapter is handed in place of a library object. How that walk
  tells such a class is `development-design`'s to decide, and until the walk exists it is a review
  there. Measured 2026-11-24 with the product's own environment, `selenium==4.53.0` and
  `playwright==1.65.2`: checked mocks built from `WebDriver`, `WebElement`, `Page`, `Locator`,
  `Browser`, `BrowserType` and `Playwright` answer every method the stand-ins carry, refuse
  `click(1)` and refuse a method `Page` lacks, and start no browser. The harness does not meet the
  entry yet: `FakeDriver`, `FakeElement`, `FakePage` and the rest are the delivery tier's to
  replace. The reasoning is `products/tracker18/docs/trail/architecture/self_answer-36.md` § 3.1.
  (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.
