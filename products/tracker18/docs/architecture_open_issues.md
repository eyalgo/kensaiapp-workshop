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

### 1.1 Under the gate tool on your Mac, the end-to-end tests in Chrome, Edge and Firefox look set to fail before they start. How should that be resolved?
- **Lands in:** both — `adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`,
  and `nfdr.md` § 9 and § 10 (every `pytest tests/e2e/` row, gated at the suite)
- **Why it matters:** The SDD has the end-to-end tests use the browsers installed on the machine,
  and keep their drivers in a cache in your home folder, `~/.cache/selenium` (SDD § 4 RT-4). The
  gate tool runs a product's suite on your Mac with an empty home folder. It carries a few tools'
  folders across, Playwright's browser folder among them, but not Selenium's driver cache
  (`core/tools/empty_home.py`, version 1.1.0, `toolchain_dirs`). Read that way, every gate on a
  tracker18 change would fail its Chrome, Edge and Firefox legs with "driver missing", whatever the
  change did. Nothing has run yet, because tracker18 has no code.

  Behind the tool's gap sits a rule. The house testing rule says a test reads nothing of the machine
  it runs on: no cache in the home folder, and no dependence on the system's own programs
  (`core/doctrine/engineering/testing_doctrine.md` § *A test reads nothing of the machine it runs
  on*). SRS NFR-11 requires the released browsers installed on the machine, which are the system's
  own programs. The two can't both hold for the end-to-end layer as written.

  Three ways out, each owned outside these records. **(a)** Have the gate tool carry Selenium's
  cache across, as it does Playwright's, and record end-to-end tests that drive the installed
  browsers as an accepted exception to the testing rule. That is a change to core. **(b)** Have
  tracker18 keep its drivers somewhere the empty home can see. That is an SDD change, the CTO's.
  **(c)** Change NFR-11, the SRS's. This run wrote down what the SDD decided and changed nothing.
  The tool's side is also filed as a finding:
  `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md`.

  The last answer round left this item for you and wrote down the answer it would have given, (a),
  with its reasoning and its failure paths:
  `products/tracker18/docs/trail/architecture/self_answer-1.md` § 1.1. It is a suggestion, not an
  answer: the slot below is still yours.
- **Answer:** A.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

*None open.* The three choices of the last round are folded in; they are kept in
`products/tracker18/docs/trail/architecture/cycle-1.md`.

## 3. Raised from downstream — an item from a seat that did not write these records

*None yet.*

**How it closes.** `product-architecture` folds it on its next run like any other item here.
