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

> **No producing run wrote this file.** The PM opened it on 2026-11-18, from
> `architecture_open_issues_template.md`, to raise item 3.1 below. The NFDR was Settled with no
> companion, and a settled record has no other way to reach `product-architecture`. Sections 1 and 2
> are empty because no authoring run raised anything.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 § 9 names layer 5 as the only test that reads the machine, and the fresh-clone test reads it too
- **Raised by:** PM — 2026-11-18
- **Which record:** `nfdr.md` § 9, *Test strategy*, the bullet *Layer 5 reads two things of the machine*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`
- **What it blocks:** nothing runs wrong; the record is out of date. § 9 names layer 5's two reads, the
  installed browsers and the driver cache, as the product's exception to `testing_doctrine.md`
  § *A test reads nothing of the machine it runs on* (`nfdr.md` L500-507). The product now holds a
  layer-2 test, `tests/integration/test_fresh_clone.py`, that makes a `git clone` of the repository at
  the commit the checkout is on, runs the README's commands through `/bin/sh` with a `PATH` holding
  `python3`'s directory and the system's command directories, and reads the fixed address
  `127.0.0.1:8018`. § 9 does not name it, so a reader of § 9 takes layer 5 as the only such test.
- **Where it shows:** `grep -n "fresh-clone\|fresh clone" products/tracker18/docs/nfdr.md` prints
  nothing. The test is at `tests/integration/test_fresh_clone.py`.
- **If a document has to be written:** none. What is owed is a § 9 line that names the fresh-clone test
  beside layer 5 and says what it reads: `git` and the commit the checkout is on, `/bin/sh`, the
  system's command directories and `127.0.0.1:8018`. It should also say that `git` and a Git
  repository are QC-47's carried prerequisite, so the test fails rather than skips without them, and
  that the address is checked first and the test fails rather than skips when something already
  answers there.
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds it on its next run like any other item here.
