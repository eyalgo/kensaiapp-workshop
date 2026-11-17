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
- **Answer:**

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 Carry tracker17's decision records and constraint set into tracker18 by reference
- **Lands in:** both — `adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`, and
  `nfdr.md`'s header and every carried entry
- **Drafted into the records:** tracker17's ten accepted records bind tracker18: seven whole, and
  three with one part a tracker18 record stands in place of. Those three are the rule core (now with
  a sixth part, ADR-0002), no script in any page (replaced by ADR-0003), and the end-to-end layer
  driving Chromium (replaced by ADR-0005). tracker17's 64 constraints carry. Nine are rewritten for
  tracker18 under their own IDs, and the new ones start at QC-65. tracker17's files are not edited.
  tracker18's own records are numbered from ADR-0001, so in tracker18's documents tracker17's are
  written "tracker17's ADR-n". Inside a carried constraint, trace tags, commits and "this is met"
  evidence stay tracker17's. The carried "identity not applicable" declaration in § 3 comes along
  with the rest.
- **Rationale:** tracker18's SRS, SDD and FDR each carry tracker17's documents this way, for the
  same reason: a copy can drift from the one tracker17's code was built against (SRS RN-1; SDD RN-1;
  FDR RN-1). No upstream document says what happens to tracker17's decision log or constraint set,
  so this is the run's own reading, and it is yours to confirm, as the FDR's carry was
  (`products/tracker18/docs/trail/fdr/cycle-1.md` § 2.1).
- **If overridden:** to restate everything, ADR-0001 is superseded by a record saying tracker18's
  log stands alone. Each carried decision then needs its own tracker18 record, and `nfdr.md` grows
  by the 55 carried entries, written out. To carry nothing, the rule core, the saved data and the
  history rules have no record in tracker18, and the forbidden imports bind nothing until written
  again.
- **Confirm or override:** confirm, with two additions. (1) Pin tracker17's decision log to a commit as well as a date: it binds as it stands at `da7d9b4`, the last commit to touch `products/tracker17/docs/adr/` (2026-11-06), so a reader resolves the pin with one git command and a commit landing later on 2026-11-17 cannot blur it. The constraint set is already pinned by its version, 33. (2) One carried entry states a check that is false in tracker18. tracker17's QC-63 says its layer-5 history tests prove "the build the pinned library installs, Chromium 158.0.8127.18 under `playwright==1.65.1`". The carry rule reads a carried entry's check as tracker18's, and tracker18's layer 5 drives the four released browsers through Selenium (ADR-0005; § 9). The carry rule should say that where a carried entry names the browser or the library its layer-5 check drives, that name is tracker17's measured result and tracker18's layer 5 is § 9's. One sentence there covers QC-63 and any entry like it, which restating QC-63 alone would not. The counts hold at the source: 16 records, 10 accepted, 6 superseded, and 64 entries at version 33. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-1.md` § 2.1.

### 2.2 The one script, `motion.js`, gets no Node check — the four browsers test it
- **Lands in:** both — `adr/0003-run-one-bounded-script-in-every-page.md` (its reconstructed half),
  and `nfdr.md` § 9 and RN-10
- **Drafted into the records:** `motion.js` has no `node --check` parse gate and no `node --test`
  suite. Its behaviour is tested at the end-to-end layer in the four browsers that run it. Its
  rules — no request, no storage, no text change, no focus move, no imports — are layer-6 walks over
  its source, in pytest (QC-71, QC-73, QC-77).
- **Rationale:** Once the card reads `Languages: Python, JavaScript` (SDD § 3; RN-6), the
  JavaScript rules in core apply, and their two gates need Node
  (`core/doctrine/engineering/languages/javascript/quality_gates.md` § The two gates). The SDD names
  three test layers, all run by pytest, and pins pytest, ruff, mypy and `selenium` only (SDD § 4
  TS-1, RT-4). It never mentions Node. The JavaScript rules themselves say their runtime has "no
  browser runtime in scope", so a Node test can't reach what a browser script does. And each browser
  parses the script on every end-to-end run. **Seat: CTO** — the SDD's test tooling is the CTO's.
- **If overridden:** Node joins the suite's prerequisites (an SDD § 4 RT-4 change, and the setup
  instructions), `node --check web/surface/motion.js` joins § 10 as a suite row, and ADR-0003 is
  superseded by a record that drops its last alternative.
- **Confirm or override:** confirm, with one addition. The draft's reason holds for `node --test`: the JavaScript packet's suite runs under Node with no browser runtime in scope, so it cannot reach what `motion.js` does in a page. For `node --check` the reason holds through one path only, and the records should name it. A `motion.js` that fails to parse leaves every page whole, as ADR-0003 designs it, so most end-to-end tests still pass. What catches it is a test that relies on one of the script's jobs, and the one that does so in every browser, Firefox included, is QC-84's test that a pointer press leaves the pressed slab carrying the departing mark. § 9 and ADR-0003's consequences should say that this test is what catches a parse error, so a change that drops or narrows it knows it removes the catch. While § 1.1 stays open, the Chrome, Edge and Firefox legs are expected to fail under the gate tool before they start, so there the gate catches a parse error only if the Safari leg runs. The SDD needs no change: it pins pytest, ruff, mypy and `selenium` and no Node (SDD § 4 RT-4), and confirming reads it as it stands. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-1.md` § 2.2.

### 2.3 Behave scenarios reach tracker18 through the browser, by way of the starter's Playwright Chromium
- **Lands in:** `nfdr.md` § 9, the `**Behave way in:**` line, and RN-6
- **Drafted into the records:** `**Behave:** behave` and `**Behave way in:** browser`.
- **Rationale:** The Behave call isn't in doubt. tracker18 is a product this repository owns, with
  code, that a person uses, which is your first criterion of 2026-11-10. The way in is `browser`,
  because the browser is the only interface and what tracker18 adds (motion, pause, themes, fonts) is
  visible only in a page. The catch: the starter's browser way in drives headless Chromium through
  Playwright (`core/templates/behave-starter/README.md` § *The three ways in*). That is the kind of
  engine build SRS NFR-11 and ADR-0005 turned down for the end-to-end layer. Behave scenarios are a
  separate layer (7) and break no requirement, but a Behave pass is no evidence of the four-browser
  bar, and the records say so.
- **If overridden:** `server` would reach tracker18's pages over HTTP, through `httpx`, with no
  browser at all. It would see every word and control on a page, but no motion, theme-following or
  font. Only the way-in line and RN-6 change.
- **Confirm or override:** confirm, with one correction to § 9. `behave` follows the owner's first criterion, and `browser` is the one way in that reaches what tracker18 adds. But § 9 says layer 7 "has no producer: no stage writes scenarios and no `Test command:` runs them, so a failing scenario fails no gate", and that QA is not a step in this product's chain. Once the project card reads `**Behave:** behave`, both are false. The chain's QA step writes and commits scenarios for every change whose spec reads `**Behaviour:** changing`, and the close runs every scenario under `.behave` and stops the change before its seal on a red scenario or on no report (`<CORE>/doctrine/flow/development_flow.md`, Stage 1a and the close). § 9 should say so, and should say that each scenario runs in the headless Chromium the starter needs installed once per machine with `uv run --locked playwright install chromium`, beside the four released browsers. A Behave pass then gates every change's seal and still says nothing about the four-browser bar, which only layer 5 holds. The project card's `**Behave:**` line, which still carries both forms, takes `behave`; that is `product-card`'s to write. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-1.md` § 2.3.

## 3. Raised from downstream — an item from a seat that did not write these records

*None yet.*

**How it closes.** `product-architecture` folds it on its next run like any other item here.
