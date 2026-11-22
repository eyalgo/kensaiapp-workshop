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
> run of 2026-11-22, to carry items 3.1 to 3.4, because both records are Settled and nothing else
> beside them would bring them back to the Principal Architect. Neither record was edited.

---

## 3. Raised from downstream — an item from a seat that did not write these records

All four items have one cause. `tests/e2e/` now holds a test,
`tests/e2e/test_smoke.py::test_the_first_page_opens`, collected once for each of Chrome, Firefox and
Safari, and the project card's `Test command:` ends with
`uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`. Four NFDR
sentences still say the folder holds no test or that the card leaves its run out.

### 3.1 § 9's *no layer 1 to 4* bullet says `tests/e2e/` holds no test and the card does not run it
- **Raised by:** PM — 2026-11-22
- **Which record:** `nfdr.md` § 9, the bullet *The script has no layer 1 to 4 of its own*, its last sentence
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. A reader is told the end-to-end layer is not gated when it is.
- **Where it shows:** `nfdr.md` lines 602 to 604: "Whether any leg catches a parse error or runs green
  under that empty home has not been measured, because `tests/e2e/` holds no test yet and the card's
  `Test command:` does not run it (§ 10)." The draft for the fold: the card's `Test command:` runs
  `pytest tests/e2e/` under the gate tool's empty home, and the Chrome and Firefox legs open the first
  page there; whether a leg catches a `motion.js` parse error is still not measured, because no test
  yet relies on the script.
- **If a document has to be written:** none. The fold is `product-architecture`'s.
- **Answer:**

### 3.2 § 9's *Layer 5 reads the machine in two ways* bullet says no gated run has been measured
- **Raised by:** PM — 2026-11-22
- **Which record:** `nfdr.md` § 9, the bullet *Layer 5 reads the machine in two ways*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright.
- **Where it shows:** `nfdr.md` lines 639 to 640: "No run under the gate tool itself has been
  measured, because `tests/e2e/` holds no test yet." A run under the gate tool has now been measured:
  the card's whole command through the gate tool, on the owner's Mac, ran the end-to-end layer, and the
  Chrome and Firefox legs printed `Chrome release: 158.0.8127.36` and
  `Firefox release: 160.0.1`. Safari's leg did not start, because Safari's remote automation is not
  turned on. The draft for the fold: name that run as the first measurement under the gate, Safari's
  leg still waiting on its setting.
- **If a document has to be written:** none.
- **Answer:**

### 3.3 § 10's opening says the card leaves the `pytest tests/e2e/` run out
- **Raised by:** PM — 2026-11-22
- **Which record:** `nfdr.md` § 10, the opening paragraph
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. § 10 is the map a reader uses to see which rows a gate runs,
  and this sentence tells them none of the `pytest tests/e2e/` rows is gated.
- **Where it shows:** `nfdr.md` lines 766 to 768: "It runs `pytest tests/e2e/`, in each of the
  end-to-end layer's browsers, once that folder holds a test. Until then the card leaves that run out,
  by the owner's call, because a pytest run that collects nothing fails every seal, so no gate yet runs
  a row whose command is `pytest tests/e2e/`." The draft for the fold: the card runs `pytest tests/e2e/`
  now, and a row whose command is `pytest tests/e2e/` is gated only as far as its layer-5 test exists.
- **If a document has to be written:** none.
- **Answer:**

### 3.4 QC-80's *verified by* says the change that writes the timing test is the first to put a test in `tests/e2e/`
- **Raised by:** PM — 2026-11-22
- **Which record:** `nfdr.md` QC-80, *verified by*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. The rule itself does not move: the exclusion of the timing
  test still lands in the change that writes it.
- **Where it shows:** `nfdr.md` lines 519 to 522: "that change also first puts a test in `tests/e2e/`,
  which brings the card's end-to-end run in (§ 10's opening), so a later exclusion would leave the
  first seal after it running the measurement." The card's end-to-end run is already in. The draft for
  the fold: the exclusion lands in the change that writes the timing test, because the card's
  end-to-end run, already in the card, would otherwise run the measurement at that change's seal.
- **If a document has to be written:** none.
- **Answer:**

**How it closes.** `product-architecture` folds them on its next run like any other item here.
