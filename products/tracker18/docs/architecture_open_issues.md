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
