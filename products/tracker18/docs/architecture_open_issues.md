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
- **Confirm or override:** <the owner fills this in>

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
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds it on its next run like any other item here.
