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

### 3.1 Both records still say the gate tool carries no Selenium driver cache, and it now does
- **Raised by:** PM — 2026-11-19
- **Which record:** `adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`,
  its paragraph on the two things the suite reads of the machine (lines 81–94); and NFDR § 9, the
  layer-5 bullet on what it reads of the machine and the `motion.js` bullet's last sentence
  (lines 479–482 and 501–508)
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing fails yet. Both records state as current that neither half of the
  owner's 2026-11-17 choice has landed in shared core, and that until the tool's half lands the gate
  fails the Chrome, Edge and Firefox legs for a missing driver "whatever the change did". The first
  change to build the end-to-end harness is designed against these records. Reading them as written,
  it would plan for a gate failure that no longer happens, or read a real leg failure as the gate
  tool's.
- **Where it shows:** the pinned `<CORE>/tools/empty_home.py` now names Selenium Manager's driver
  folder, `SE_CACHE_PATH` at the home's `.cache/selenium` (line 49), so the empty home carries the
  cache across. The pinned `<CORE>/doctrine/engineering/testing_doctrine.md` (version 2.12.0)
  § *A test reads nothing of the machine it runs on* now states the end-to-end exception, "the
  owner's call, 2026-11-17" (lines 163–171). ADR-0005 reads "As read on 2026-11-17 neither has
  landed", and § 9 reads "Until the tool's lands, the gate on the owner's Mac fails the Chrome, Edge
  and Firefox legs". The records' other statement in the same place still holds and is not in
  question: a browser the machine does not have fails its leg (QC-82). Measured 2026-11-19, this Mac
  has Chrome and Safari and no Edge or Firefox, so those two legs will fail for that reason until the
  operator installs them.
- **If a document has to be written:** none.
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds it on its next run like any other item here.
