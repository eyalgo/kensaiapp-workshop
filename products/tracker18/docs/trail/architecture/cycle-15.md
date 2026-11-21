# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the SRS, the SDD
> and the FDR.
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

### 3.1 The suite runs QC-48's timed run, which § 10 gates once, at implementation
- **Raised by:** the owner — 2026-11-21
- **Which record:** NFDR § 10's QC-48 row and § 5, against `tests/integration/test_timed_run.py`
- **Tracked by:** the open station of `2026-11-17_run-the-suite-in-four-browsers-offline`, whose change
  `2026-11-20_browser-images` halted at the seal three times on this
- **What it blocks:** every seal on a machine that is not idle. § 10 gates QC-48 at
  "`development-implementation`, on the owner's machine", once. But the test file in the suite calls
  the timed run's `main` and asserts that no action came in "at or over 1 s", so the speed
  measurement runs at every gate the card's `Test command:` runs, the seal included. Under machine
  load an action is slower, the measurement fails, and a finished change halts with nothing wrong in
  its code.
- **Where it shows:** `docs/nfdr.md:770`; `tests/integration/test_timed_run.py`, the tests that call
  `harness.main(tmp_path)` and assert `"over" not in report`, with `LIMIT = 1.0`; three seal halts of
  `2026-11-20_browser-images` on 2026-11-20: 6, 1 and 4 failures, all in that file or the fresh-clone
  tests, with the load average between 40 and 115 and the suite taking 41 to 42 minutes against 8
  on a quiet machine.
- **If a document has to be written:** none.
- **Answer:** (a). The owner, 2026-11-21: "a". The timed run leaves the suite and runs where § 10
  says, once, at implementation on the owner's machine. The suite keeps tests of the harness's own
  logic (its verdict, its report, its refusals) that do not depend on how fast the machine is that
  day, and no test in the suite asserts a speed. How the records say it is this record's to write.
