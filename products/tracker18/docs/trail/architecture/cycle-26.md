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

### 3.1 QC-90's *verified by* says the import walk allows neither unit-test module, and the walk now allows both
- **Raised by:** PM — 2026-12-22
- **Which record:** `nfdr.md` QC-90, its *verified by*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing fails. A reader of QC-90 is told the import walk still has to change
  to meet the entry's first half, when it already has.
- **Where it shows:** `nfdr.md` line 321 to 322: "As read on 2026-11-24 the walk allows neither
  unit-test module, so it changes with this entry." The walk now allows them:
  `tests/architecture/test_selenium_imports.py`, lines 5 to 10 of its docstring, allows `selenium` in
  `tests/unit/test_e2e_drivers.py` and `playwright` in `tests/unit/test_e2e_webkit.py`, each as one
  exact path. The rest of the entry stays true: the class walk does not exist, and
  `tests/unit/test_e2e_drivers.py` still defines `FakeElement` (line 28) and `FakeDriver` (line 38),
  and `tests/unit/test_e2e_webkit.py` still defines `FakeLocator` (line 50), `FakePage` (line 78),
  `FakeBrowser` (line 117) and the rest, so "The entry starts unmet" still holds.
- **If a document has to be written:** none beyond the record. The sentence would read: "The import
  walk allows `selenium` in `tests/unit/test_e2e_drivers.py` and `playwright` in
  `tests/unit/test_e2e_webkit.py`, and fails on either library anywhere else outside the allowed
  folders."
- **Answer:** confirmed with addition. Replace the sentence at `nfdr.md` lines 321 to 322, "As read on
  2026-11-24 the walk allows neither unit-test module, so it changes with this entry.", with a dated
  reading instead of the item's undated one: "As read on 2026-12-22 the walk does this, allowing each
  unit-test module as one exact path, so a module whose name only begins like it is still a finding."
  The item's own wording would restate the clause just before it, which already says where the walk
  fails, and would drop the date every other reading in QC-90 carries. Nothing else moves: the class
  walk still does not exist, every class the entry lists is still defined, so "The entry starts unmet"
  stays as written, and RN-38's "changes with QC-90" stays as history. The reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-37.md` § 3.1 (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.
