# Change Design — a step that loads a page waits until the page it loaded is the one in the browser

**Date:** 2026-11-24
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** no
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build runs from a recorded investigation at the base, through the shared reading in the port's module, to both adapters and the import walk, across layers 1 and 6 and two kinds of runs on the owner's Mac, and one removal has no green point apart from both adapters' switch.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened; Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened

---

## 1. Change Summary

`click_to_load` and `press_to_load` stay exactly as they are above the port: mark, press once, then wait on `document_replaced(mark)` with the one bound. What changes is what `document_replaced` means, and so what each adapter checks before it says yes. At the base, a document counts as the new page when it lacks the mark the harness wrote on `window` and reports `readyState === 'complete'`. Both conditions are things a document says about itself. The old page being torn down could meet them, and so could a document Chrome holds between the old page and the answer page. After this change a document counts as the answer page only when all five of these hold:

- it is not the marked document, judged by a value each document keeps for its whole life, its `performance.timeOrigin`, which the adapter read when it marked the old page and keeps on the harness side;
- it is at the marked document's origin (scheme, host and port), so neither `about:blank` nor the browser's own error document counts;
- it reports `readyState === 'complete'`;
- its navigation entry reports that its load event has ended;
- it does not hold the mark.

The judgement is one pure function over plain values, in the port's own module, `tests/e2e/pages.py`. Each adapter reads the values through its own library and keeps the marked document's reading, so Chrome, Firefox and WebKit decide by the same rule. The new rule is strictly stronger than the base's: every document it accepts, the base would also have accepted.

Before any of that code is written, the change names the cause from evidence (CP-857). Chrome runs of the layer at the base under load, with a logging-only diagnostic, record which document the base's wait accepted and why the next step's `NotOnPage` was raised. That record decides whether the fix is built (the cause is one the new rule rejects), whether the change stops at the record (the tracker sent a page without the element, CP-859), or whether the developer stops and reports a cause this design does not cover. The proof is both kinds CP-858 allows. Unit tests hold each adapter, through checked mocks of its library (QC-90), to the document state the cause names. Four Chrome runs under load on the changed tree, made the same way as the base runs, show no fault. Because those unit tests import their libraries, the import walk allows `selenium` in the Selenium adapter's unit tests and `playwright` in the WebKit adapter's (CP-861). The test modules under `tests/e2e/`, the tracker, `images/`, the port's methods and the loading steps' calls do not change.

---

## 2. Blast Radius

The parts table, `docs/SDD.md` § 3, places the tracker's code, and no part's `Owns` covers the end-to-end harness or its tests. The root unit's frame places `tests/` (§ 3, *The units*), and NFDR QC-74 and SDD § 4 TS-1 put the harness under `tests/e2e/` behind its one port, with one adapter module per library. So the six parts are listed unchanged, and each new piece of logic is placed by QC-74's split: plain values and the judgement in the port's module, and each library call in its adapter (Architect Review Notes, (e)).

| Module | Status | What changes |
|---|---|---|
| `domain/`, `application/`, `persistence/`, `web/` (and `web/surface/`), `main.py`, `errors.py` | Unchanged | — (CP-863) |
| `images/` | Unchanged | — (CP-863) |
| `tests/e2e/pages.py` (the port's module) | Modified | New frozen value `DocumentReading`: what a browser reports about the document it holds, namely its address, its time origin, whether it is complete, whether its load event has ended, and whether it holds a given mark. It has a `from_probe` that gives `None` for an answer that is not a reading, and a judgement `replaces(marked)` implementing the five conditions of §1. `MARK_SCRIPT` now also returns the reading of the document it marked. `REPLACED_SCRIPT` is removed and `READING_SCRIPT` takes its place: it returns the reading, with whether the document holds the mark handed in. The docstrings of `BrowserSession.mark_document` and `document_replaced` state the tightened contract. No port method is added, removed or renamed, and no signature changes. |
| `tests/e2e/drivers.py` (Selenium adapter) | Modified | `Session.mark_document` runs `MARK_SCRIPT` and keeps the reading it returns with that mark. `Session.document_replaced` runs `READING_SCRIPT` and answers `True` only when the reading replaces the kept one. It answers `False` on a `WebDriverException`, on an answer that is not a reading, and for a mark other than the one last kept. Reaches Chrome and Firefox alike, with no branch on which. |
| `tests/e2e/webkit.py` (WebKit adapter) | Modified | `WebKitSession.mark_document` and `document_replaced` do the same through `page.evaluate`, with `PlaywrightError` read as "not yet". |
| `tests/e2e/legs.py` | Unchanged | `click_to_load`, `press_to_load`, `_mark` and `_wait_for_new_page` keep their calls, order, marks and bound (CP-855, CP-869). |
| `tests/e2e/waiting.py`, `failures.py`, `conftest.py`, `starting.py`, `releases.py`, `targets.py`, `matching.py`, the other harness modules | Unchanged | — (CP-854, CP-864) |
| `tests/e2e/test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py`, `test_start_command.py`, `test_smoke.py` | Unchanged | Byte for byte (CP-862) |
| `tests/unit/test_e2e_pages.py` | Modified (additions only) | Cases for `DocumentReading` and `replaces`. Its two port tests are unchanged and still pass, because the port's methods are unchanged. |
| `tests/unit/test_e2e_drivers.py` | Modified (additions and docstring) | New cases for `mark_document` and `document_replaced`, built on `create_autospec(WebDriver, spec_set=True, instance=True)`. The module docstring no longer says no checked mock can be built here. `FakeElement`, `FakeDriver` and the tests using them are unchanged (Out of Scope). |
| `tests/unit/test_e2e_webkit.py` | Modified (additions and docstring) | New cases for the two methods, built on checked mocks of `Page`, `Browser` and `Playwright`. The module docstring no longer says the stand-ins import nothing from Playwright. The six hand-written stand-ins and their tests are unchanged. |
| `tests/unit/test_e2e_legs.py` | Unchanged | Its four loading-step tests and its wait-words test pass unchanged (CP-869). |
| `tests/architecture/test_selenium_imports.py` | Modified | The allowed sets CP-861 states: `selenium` in `tests/e2e/` and `tests/unit/test_e2e_drivers.py`; `playwright` in `tests/e2e/`, `.behave/` and `tests/unit/test_e2e_webkit.py`. Each set gets planted cases showing it passes and fails as stated. Module docstring and the two functions' docstrings follow. |
| The change folder | New record | `load_wait_evidence.md`: the investigation and the proof runs (Sub-job A, Sub-job F). |

**Transitive blast radius.** No public surface changes. The port keeps every method name and signature, so `legs.py` and every test above the harness need nothing. The one module constant removed, `REPLACED_SCRIPT`, is imported only by the two adapters, both in the table above. A grep at the base of `tests/` and `.behave/` finds no other importer.

---

## 3. Sub-jobs

The harness modules changed are `pages.py`, `drivers.py`, `webkit.py` and the import walk, one sub-job each. Two sub-jobs belong to no module. Sub-job A is the investigation, whose outcome decides whether B to E are built at all. Sub-job F is the runs that prove the result. Both are logged as a departure from the one-sub-job-per-module shape (Architect Review Notes, (d)).

### Sub-job A — the cause, from evidence (change folder record; no module)
**Scope:** Name the cause from Chrome runs of the end-to-end layer at the base, under load, with a logging-only diagnostic applied in a disposable copy of the repository (`<CORE>/roles/CROSS_ROLE.md` § *Every seat*). Record the evidence in `load_wait_evidence.md` in the change folder. Nothing is committed to the product.

- **The copy.** A fresh clone of the instance repository, at a scratch directory made with `mktemp -d`, checked out at the base `991d23d7`. The diagnostic diff is applied there and recorded word for word in the record. Checks run in a subshell, `( cd "<scratch>" && … )`, and the clone is removed with `rm -rf "<scratch>"` in a command of its own once the output has been read.
- **What the diagnostic logs, to one file in the clone.** For every `document_replaced` poll in the Selenium adapter, it logs one reading: the base's own verdict, the document's `documentURI`, its `performance.timeOrigin`, its `readyState`, its navigation entry's `loadEventEnd`, and whether it holds the mark. All of it comes from a single script, so the diagnostic adds no extra round trip between the verdict and the reading. For every `NotOnPage` the Selenium adapter raises, it logs which branch raised it (nothing matched, or the one match went stale on both tries), the target, and the same reading of the document at that moment. For the reading of the old page at mark time, it logs the same fields. The diagnostic changes no verdict, no wait, no bound and no step.
- **The load.** Busy processes started from a shell outside the suite, one per logical CPU (`sysctl -n hw.logicalcpu`, 16 on the owner's Mac today), each running `yes > /dev/null`, started before the run and stopped after it. The one-minute load average is read with `sysctl -n vm.loadavg` once the run has started and again just before it ends, and each reading must be 10 or more (CP-858 (b)). The suite gains nothing that loads the machine or reads its load (CP-866).
- **The command,** typed from the clone's root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`. This is the whole layer, as the request saw the fault, read for its `[chrome]` outcomes.
- **How many runs.** Runs are made one after another until a run shows a `[chrome]` case failing with `NotOnPage` on the step after a loading step, up to 8 runs. If none shows it, up to 8 more are made with two busy processes per logical CPU. If none of the 16 shows the fault, the cause cannot be named from evidence. The developer records all 16 runs and stops, reporting that CP-857 cannot be met. B to F are not built.
- **The record** gives, for each run: the command; the commit (base `991d23d7` plus the diagnostic diff, quoted); how the load was made; both load-average readings; the outcome line; and, for each failing case, the log lines from its last mark to its `NotOnPage`. It names the cause by which reading the base's wait returned on, and says which `NotOnPage` branch fired, as CP-857 asks. It covers both cases the request names, or says why one cause accounts for both (CP-858). Paths and commands in it use placeholders, never the machine's home folder or login name (`<CORE>/doctrine/governance/records_name_no_machine.md`).

**Outcome, which decides B to F:**
1. **The accepted document is one `replaces` rejects.** That means it is the marked document by its time origin (the old page, torn down or not), a document at another origin (such as `about:blank` or the browser's error document), or one whose load event had not ended. Build B to F.
2. **The accepted document was the answer page, fully loaded, and it lacked the element.** The fault is the tracker's (CP-859). Record it beside the evidence: the answer page's address, the missing element, the command, the commit and what came back. Then stop. B to F are not built, no test or wait changes, and CP-870 stays unmet.
3. **Anything else.** Examples: the accepted reading passes all five conditions but the element is not found, as when the role match reads an accessible name the browser has not computed yet; or the fill before the press never landed. This design does not cover such a cause. Record it and stop, reporting it as a conflict between this design and what the code does (`<CORE>/roles/CROSS_ROLE.md` § 2, *raises — does not work around*). Do not bend a wait or a lookup to fit it.

**Exposes:** the named cause, which B to E's unit tests reproduce as the CP-858 (a) case. In the record it is a reading of the five values of `DocumentReading`.
**Depends on:** none.

### Sub-job B — `tests/e2e/pages.py`
**Scope:** The shared reading, the judgement and the two scripts. The port's methods keep their names and signatures. Only their docstrings tighten.
**Exposes:**
- `DocumentReading` — a frozen dataclass of plain values: `address: str` (the document's `documentURI`), `time_origin: float`, `complete: bool` (`readyState === 'complete'`), `load_ended: bool` (the first navigation entry exists and its `loadEventEnd` is above 0), and `holds_mark: bool`.
  - `DocumentReading.from_probe(values: object) -> DocumentReading | None` reads the five values in that order, as `MARK_SCRIPT` and `READING_SCRIPT` return them. It gives `None` for any answer that is not a list or tuple of exactly five values.
  - `DocumentReading.replaces(self, marked: DocumentReading) -> bool` is `True` exactly when the time origins differ, the two addresses share scheme and network location, `complete` and `load_ended` hold, and `holds_mark` is false.
- `MARK_SCRIPT` — sets `window.__endToEndDocumentMark` to `arguments[0]`, then returns the five values of the document it marked.
- `READING_SCRIPT` — returns the five values, `holds_mark` being whether `window.__endToEndDocumentMark === arguments[0]`. It replaces `REPLACED_SCRIPT`, which is removed.
- The port's contract, in the two docstrings. `mark_document(mark)` marks the document held now and keeps its reading with that mark, so a later document can be told from it. `document_replaced(mark)` is `True` only once the browser holds a document that replaces the one marked with that mark, in `DocumentReading.replaces`'s terms. It is `False`, never an error, in five cases: while the marked document is there in any state, torn down included; for a document at another origin; for a document still loading; while the library reports an error; and for a mark the session was not last handed.

**Depends on:** Sub-job A (outcome 1).

### Sub-job C — `tests/e2e/drivers.py`
**Scope:** `Session.mark_document` and `Session.document_replaced` only. Every other method, and the stale-element and `NotOnPage` handling of `_on_one` and `_each`, stay as at the base.
**Exposes:** nothing new. It meets the contract B states, through Selenium. The session keeps one pair, the last mark it was handed and that document's reading (`None` when `MARK_SCRIPT`'s answer was not a reading). `document_replaced` answers `False` for any other mark, for a kept reading of `None`, on any `WebDriverException`, and on an answer that is not a reading. Otherwise it answers `READING_SCRIPT`'s reading `.replaces(` the kept reading `)`. `mark_document` lets a library error propagate, as at the base.
**Depends on:** Sub-job B (`DocumentReading`, `MARK_SCRIPT`, `READING_SCRIPT`). Its tests depend on Sub-job E (the import of `selenium` in its unit-test module).

### Sub-job D — `tests/e2e/webkit.py`
**Scope:** `WebKitSession.mark_document` and `WebKitSession.document_replaced` only, run through `page.evaluate` with the module's `_PAGE_FUNCTION` wrapper as the base does, so each script's `arguments[0]` is the mark.
**Exposes:** nothing new. It meets the same contract as C, with `PlaywrightError` read as "not yet".
**Depends on:** Sub-job B. Its tests depend on Sub-job E (the import of `playwright` in its unit-test module).

### Sub-job E — `tests/architecture/test_selenium_imports.py`
**Scope:** The two allowed sets of CP-861, with planted cases.
**Exposes:** a walk that passes on a tree where `tests/unit/test_e2e_drivers.py` imports `selenium` and `tests/unit/test_e2e_webkit.py` imports `playwright`, and fails on any other import outside the allowed sets.
**Depends on:** Sub-job A (outcome 1). Nothing else: allowing more holds on today's tree, where neither unit-test module imports its library.

### Sub-job F — the proof runs and the result (change folder record; no module)
**Scope:** On the committed tree, record in `load_wait_evidence.md`:
- **(b), the changed half.** Four runs made the same way as A's: the same command, a disposable clone of the instance repository at the change's head commit, the same logging-only diagnostic adapted to the changed adapter, and the same load. Each run is read at a one-minute load average of 10 or more, and none may show the fault (CP-858 (b)). The diagnostic's log shows which reading each loading step returned on.
- **CP-870.** Three runs of `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`, typed from the instance root on the change's worktree, one after another, with no busy processes. Each must exit 0 with all 50 tests PASSED, no `SKIPPED`, `XFAIL`, `XPASS` or `RERUN` line, and exactly one release line each for Chrome, Firefox and WebKit, in that order.
- **CP-871.** The card's `Test command:` exits 0.
- **CP-862.** `pytest tests/e2e/ --collect-only -q` lists the base's 50 ids, and `git diff 991d23d7 --` over the five test modules prints nothing.

No run is set aside. A run that exits non-zero is recorded as it came, a run where WebKit's start press missed on every launch included, and CP-870 is then unmet.
**Exposes:** nothing.
**Depends on:** Sub-jobs B, C, D and E.

**Build sequence:**
```
Start: Sub-job A (at the base, in a disposable clone)
After A, on outcome 1 only — parallel start: Sub-job B, Sub-job E
After B: Sub-job C, Sub-job D  [parallel; each one's tests also wait on E]
After B + C + D + E: Sub-job F
```

**Atomic-landing edge:** `pages.py`'s removal of `REPLACED_SCRIPT` + `drivers.py`'s and `webkit.py`'s switch to `READING_SCRIPT` — no green point between them: both adapters import `REPLACED_SCRIPT` by name at the base, so the tree does not import while it is gone and either adapter still names it.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — the diagnostic and the runs | The diagnostic is one extra script beside the base's own, returning the base verdict and the five values together in one `execute_script` call, so nothing new runs between the verdict and the reading. It writes one line per event to a file opened in append mode in the clone. Each `NotOnPage` site in `_on_one` logs its branch before it raises. The busy processes are started in the background from the shell that runs the command and stopped by their process ids after it. The load average is the first of the three numbers `sysctl -n vm.loadavg` prints. |
| B — `DocumentReading` and the two scripts | Same shape as `PageReport` and `PROBE`: the in-page script returns a plain array in a fixed order, and a classmethod reads it. The origin comparison splits both addresses with `urllib.parse.urlsplit` and compares `(scheme, netloc)`, so `about:blank` (scheme `about`) and `chrome-error://chromewebdata/` never match a tracker page's `http://127.0.0.1:<port>`. In the page, `load_ended` reads `performance.getEntriesByType('navigation')[0]`, treating a missing entry as not ended. The time origin is compared for exact equality: the same document always answers the same value. |
| C — `Session`'s two methods | None |
| D — `WebKitSession`'s two methods | None |
| E — the import walk | None. The allowed set for each library becomes the end-to-end folder plus one named file. The existing prefix match on `END_TO_END_FOLDER` and `BEHAVE_FOLDER` cannot express a single file, so the allow check needs an exact-path case beside the prefix case. |
| F — the proof runs and the result | None |

---

## 5. Test Additions

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `tests/unit/test_e2e_pages.py` | 1 — Unit | none (plain values) | `DocumentReading.from_probe` reads the five values in order, and gives `None` for `None`, for a list of four or six values, and for a string. |
| B | `tests/unit/test_e2e_pages.py` | 1 — Unit | none | `replaces` is `True` for a document with another time origin, at the marked document's origin, complete, load ended, without the mark. That includes a document at **the same address** as the marked one (Example: same address). |
| B | `tests/unit/test_e2e_pages.py` | 1 — Unit | none | `replaces` is `False` for each of: the marked document's time origin with the mark gone, complete and load ended (Example: the old page torn down); the marked time origin holding the mark; another time origin at `about:blank`, complete, load ended, no mark (Example: a document between the old page and the answer page); another time origin at `chrome-error://chromewebdata/`; another time origin at `http://127.0.0.1` on another port; not complete; complete with load not ended; holding the mark. |
| C | `tests/unit/test_e2e_drivers.py` | 1 — Unit | a checked mock of Selenium's `WebDriver`, `create_autospec(WebDriver, spec_set=True, instance=True)`, handed to `Session`'s constructor | `mark_document(3)` runs `MARK_SCRIPT` with `3`, and `document_replaced(3)` runs `READING_SCRIPT` with `3`, asserted on the mock's `execute_script` calls. |
| C | `tests/unit/test_e2e_drivers.py` | 1 — Unit | the same | **The CP-858 (a) case.** `execute_script` answers the readings of the state A's record names, built with `DocumentReading`'s order: first the old page at mark time; then that state (for outcome 1's candidates, the old page's time origin with the mark gone, or `about:blank` complete with no mark); then the answer page. `document_replaced` is `False` for that state and `True` only for the answer page. The case fails at the base, which accepts the named state. |
| C | `tests/unit/test_e2e_drivers.py` | 1 — Unit | the same | A `WebDriverException` from `execute_script` on a poll gives `False`, and the next poll that answers the answer page gives `True` (Example: a `WebDriverException` at any point). An answer of `None` gives `False`. A mark other than the last one handed gives `False`. A `MARK_SCRIPT` answer that is not a reading leaves every later `document_replaced` for that mark `False`. |
| C | `tests/unit/test_e2e_drivers.py` | 1 — Unit | the same | Two marks: after `mark_document(2)` on the first answer page, the first answer page's reading gives `False` for mark 2, and a third document's reading gives `True` (CP-853 at the adapter). |
| C | `tests/unit/test_e2e_drivers.py` | — | — | Modify the module docstring: the driver is a checked mock in the new cases and a hand-written stand-in in the base's cases. It still names SRS NFR-11 and AC-2 and holds no `CP-` identifier (QC-11). No existing case changes. |
| D | `tests/unit/test_e2e_webkit.py` | 1 — Unit | checked mocks of Playwright's `Page`, `Browser` and `Playwright`, each `create_autospec(<class>, spec_set=True, instance=True)`, handed to `WebKitSession`'s constructor as `page`, `browser` and `library` | The same five kinds of case as C, through `page.evaluate`, with `PlaywrightError` in place of `WebDriverException`. That includes the CP-858 (a) case for the named state. |
| D | `tests/unit/test_e2e_webkit.py` | — | — | Modify the module docstring in the same way as C's. No existing case changes. |
| E | `tests/architecture/test_selenium_imports.py` | 6 — Architecture | none; trees planted under `tmp_path` | The real tree passes both walks. Planted trees: `selenium` in `tests/unit/test_e2e_drivers.py` passes; `selenium` in `tests/unit/test_e2e_webkit.py` fails; `playwright` in `tests/unit/test_e2e_webkit.py` passes; `playwright` in `tests/unit/test_e2e_drivers.py` fails. Every planted case at the base stays (Example: the walk allows the new import there and still fails elsewhere). |
| legs | `tests/unit/test_e2e_legs.py` | 1 — Unit | a checked mock of `BrowserSession` (unchanged) | No change. The four loading-step tests and `test_a_wait_that_never_holds_names_what_it_waited_for_in_the_change_texts_words` pass unchanged. They keep proving one press through `click` or `press`, the wait returning only once `document_replaced` says so, a separate mark per step, `WaitedPastBound` with the base's words, and one call sequence whichever session the steps hold (CP-855, CP-869). |
| pages | `tests/unit/test_e2e_pages.py` | 1 — Unit | a checked mock of `BrowserSession` (unchanged) | No change to the two port tests. Every method of the bare port still raises `NotImplementedError`, and the method list is unchanged. |

**What the change stops proving.** No assertion is retired. `REPLACED_SCRIPT` is named by no test at the base. The two adapters' unit-test modules gain cases and lose none. The loading-step and port tests are untouched.

**Coverage of the spec's Examples and rule-implied edges:**
- The fill of `#task-title` after Create, and the click on 'Alpha' after 'Projects' (CP-851): covered by F's CP-870 runs and its four runs under load, which run both cases in every leg. A's record covers both cases or says why one cause accounts for both.
- A document between the old page and the answer page, and the old page torn down with its mark gone (CP-851, CP-857): B's `False` rows, plus C's and D's CP-858 (a) case for the state A names.
- A sleep in a loading step or in `fill` (CP-852): covered by the review in Architect Review Notes and by QC-48's walk, which runs in the card's command. No sleep is added anywhere: C and D add one script call each, and `legs.py` and `waiting.py` are unchanged.
- The same address (CP-852): B's same-address `True` row.
- The `303` redirect (CP-852): covered by B's rows, since any document the browser holds before the redirect's page fails `replaces` by origin, by load or by time origin; and by F's runs, where Create and Add are both answered with a `303`.
- Two loading steps in a row (CP-853): C's and D's two-mark rows, and the unchanged `test_two_loading_steps_use_two_different_marks`.
- A page that never comes, and the bound raised to 30 seconds (CP-854): the unchanged `test_a_load_that_never_finishes_raises_waited_past_bound_naming_a_new_page` and the wait-words test. `waiting.py` is unchanged.
- A library error at any point (CP-854): C's and D's error rows.
- A fix only for Chrome, an extra port call in one leg, or an adapter branching on Chrome (CP-855): the unchanged legs tests prove one call sequence. Neither adapter reads the browser's name, as the review in Architect Review Notes confirms.
- The fix living in the Selenium adapter (CP-855, CP-867): D gives WebKit the same rule, and F's runs show it in every leg.
- A script click, or two clicks (CP-856): `click` is unchanged, the loading steps press once, and QC-89's walk runs in the card's command.
- No command or result in the record, and the stale reading (CP-857): A's record and its contents.
- A unit test with a checked mock as the proof (CP-858, CP-860): C's and D's CP-858 (a) rows.
- Runs under load: a run at load average 3, or a single run on the changed tree (CP-858): A's and F's load readings, and F's four runs.
- The tracker's page lacking `#task-title` (CP-859): A's outcome 2.
- `FakeDriver` or a hand-written class in a new test (CP-860): every new case uses `create_autospec`, as the review in Architect Review Notes confirms.
- The import added to `test_e2e_drivers.py`, and no import added (CP-861): E's rows. The no-import Example does not arise, because C and D add imports.
- The `git diff` of the test modules, and the collection count (CP-862): F's checks.
- A tracker code edit (CP-863): nothing under the tracker's parts is in the blast radius.
- The release line, and no runtime at the socket (CP-864): the unchanged integration tests named in CP-864 run in the card's command.
- A step that catches and skips, or a rerun plugin (CP-865): QC-82's walk runs in the card's command, and nothing is added that skips or reruns.
- A speed assertion, or a CPU-burning unit test (CP-866): no new test reads a clock or loads the machine. The load is made in A and F, outside the suite.
- A library type in `DrivenBrowser` (CP-867): `DocumentReading` holds only `str`, `float` and `bool`, as the QC-74 review in Architect Review Notes confirms.
- A docstring with no SRS identifier (CP-868): C's and D's docstring rows, and QC-11's walk.
- The port renamed, or a loading-step test after a design that asks a different question (CP-869): neither arises, because the port's methods are unchanged and the loading-step tests pass unchanged.
- Three runs after the change, one with WebKit's press missing, and the card's command (CP-870, CP-871): F.

---

## Testing the change from outside the code

- How `click_to_load` and `press_to_load` decide that the answer page is in the browser — reached through the way in the NFDR records, `browser` (`docs/nfdr.md` § 9, `**Behave way in:** browser`): no scenario can see it. That way in opens the tracker's pages in headless Chromium from a tracker the scenarios start, so it reaches only what the tracker serves. This change alters the end-to-end harness alone and keeps the tracker's code unchanged (CP-863). QA's record states the same (*No reach*), and this design adds nothing for a scenario to reach.

---

## Records this change makes false

- `products/tracker18/docs/nfdr.md` QC-90, *verified by* — "As read on 2026-11-24 the walk allows neither unit-test module, so it changes with this entry." Once Sub-job E lands, that walk allows `selenium` in `tests/unit/test_e2e_drivers.py` and `playwright` in `tests/unit/test_e2e_webkit.py`, so the import half of QC-90's *verified by* is met, and the sentence describes a state the tree no longer holds. → "The import walk allows `selenium` in `tests/unit/test_e2e_drivers.py` and `playwright` in `tests/unit/test_e2e_webkit.py`, and fails on either library anywhere else outside the allowed folders." The sentence "The entry starts unmet" stays true: the hand-written stand-ins remain (Out of Scope), and the class walk still does not exist.

Read for this section: `docs/fdr.md`, `docs/SRS.md`, `docs/nfdr.md` (§§ 1.2 to 1.4, 2's QC-39, QC-40, QC-76 and QC-86, 5's QC-48, 7's QC-82, 9, and 10), `docs/SDD.md` (§ 3 and § 4 TS-1), and `docs/adr/` (the index, ADR-0003, ADR-0004 and ADR-0009). None of them states how a loading step tells the answer page. A search of all of them for `readyState`, `document_replaced`, `mark_document`, `click_to_load`, `press_to_load`, `timeOrigin` and "new page to replace" found nothing.

---

## Architect Review Notes

- **(e) Placement — no part owns the harness:** the parts table places the tracker's parts, and no row's `Owns` covers `tests/e2e/`. The new logic is placed by NFDR QC-74 instead: `DocumentReading` and `replaces` are plain values in the port's module, beside `PageReport` and `page_opened`, which do the same job for `open`; each library call stays in its adapter. Why: QC-74 is the record that splits the harness, and putting the judgement in `pages.py` means both adapters decide by one rule (CP-855) without either importing the other.
- **(b) The port's methods stay; their meaning tightens:** CP-869 lets the loading-step tests and the port tests change. This design changes neither, and keeps `mark_document(mark)` and `document_replaced(mark) -> bool` as they are. Why: CP-869 also requires the wait-words test's `click_to_load` and `press_to_load` cases to pass unchanged, and that test sets `session.document_replaced.return_value = False` on a mock built with `spec_set=True`. Removing or renaming the method would break a test the spec says passes unchanged. Keeping the steps above the port as they are also makes CP-855's "same calls in the same order" hold by construction.
- **(b) "The answer page, fully loaded" realized as five conditions, by construction:** CP-851 rules out the old page, the old page being torn down, and any document in between. Each is ruled out by its own condition rather than by a coincidence of timing. The old page, in any state, is ruled out by a time origin kept on the harness side, which no page-side teardown can remove. A document in between is ruled out by origin and by its load event. A document still loading is ruled out by `readyState` and the load event. The window mark stays as a fifth condition, so the new rule accepts nothing the base rule would have refused. Why `performance.timeOrigin`: it is fixed per document for the document's whole life, differs between two documents at the same address (CP-852's same-address case), and is read the same way in all three engines. Why the origin check is safe for every loading step: every press in the carried tests stays at the run's own tracker (NFDR QC-86), so an answer page always shares the old page's origin.
- **(b) The redirect case:** CP-852 asks that the step not return on anything before the redirect's page. The tracker's `303` carries an empty body and a `Location`. A document the browser held before the redirect's page would have the old page's time origin, another origin, or no ended load, and `replaces` refuses all three. F's runs exercise it in every leg through Create, Add and Save.
- **(b) Answers that are not a reading:** an answer of the wrong shape (`None`, the wrong length) reads as "not yet", like a library error. A mark the session was not last handed reads as "not yet" too, and so does a mark whose own reading was not a reading. Why: each is a case where the step cannot tell that the answer page has arrived. Reading it as "not yet" never returns early. Should it last past the bound, it ends in the base's `WaitedPastBound` words (CP-854), so the change adds no failure words (`Publishes text: no`).
- **(b) The cause is named before the fix is built, and three outcomes are fixed in advance:** CP-857 requires evidence, and CP-859 requires that a tracker fault stop the change. The design orders A first, and fixes what each outcome does, outcome 3 included. Outcome 3 is a cause this design does not cover, such as the Selenium adapter's role match reading an accessible name before the browser has computed it. Why: the spec leaves how the harness tells the answer page to this stage, but the cause is not known. Designing a fix for a cause that may not be the cause, and building it whatever the evidence says, would be the "reasoning alone" CP-857 refuses. A cause that falls outside the five conditions is something only evidence can show, and it goes back as a reported conflict rather than an improvised wait.
- **(b) How the runs under load are made:** the spec's Out of Scope leaves this to this stage. One `yes > /dev/null` per logical CPU, outside the suite, with the one-minute average read twice per run. Up to 8 runs at the base, then up to 8 more at twice the busy processes, before the developer stops for want of evidence. The diagnostic logs and changes no verdict. Why: the request saw the fault once in four runs near a load of 10, so 8 runs give a fair chance of reproducing it. The cap stops an open-ended hunt. Two busy processes per CPU is the one step up before reporting.
- **(b) Both proofs CP-858 allows, not one:** the unit tests of (a) hold each adapter to the named state. The four runs of (b) on the changed tree show that the real fault is gone under the load it was seen at. Why: (a) proves the rule refuses the named document, but only (b) shows that refusing it was enough. The request's bar is that every run passes. Taking both is the conservative choice, and it costs no change to the suite.
- **(b) The base's run under (b) is the diagnostic run:** CP-858 (b) asks the base to show the fault on at least one run, and the changed tree to be run the same way. A's runs are the base's half, made with the logging-only diagnostic. F's four runs carry the same diagnostic, adapted to the changed adapter. Why: the diagnostic is what names the cause, and running both halves with it keeps them made the same way. Its diff is quoted in the record, so the reader sees that it changes no verdict.
- **(d) Two sub-jobs that are not modules:** Sub-job A (the investigation) and Sub-job F (the proof and result runs) belong to no module, which departs from Step 3's one-sub-job-per-module shape. Why: A's outcome decides whether B to E are built at all, which is an ordering edge no module sub-job can carry. F's runs depend on every module sub-job and prove CP-858 (b), CP-870 and CP-871, which no unit test can.
- **(d) The evidence record's name:** `load_wait_evidence.md` in the change folder. CP-857 and CP-859 put the evidence and any tracker fault there, but neither names the file. One file holds A's runs, F's runs and, on outcome 2, the tracker fault, so the PM reads one place at the seal.
- **Review delegated to this stage — NFDR QC-74** (a change that touches `tests/e2e/`'s harness): **pass.** `DocumentReading` holds only `str`, `float` and `bool`. `pages.py` and `legs.py` import no library. Every Selenium call stays in `drivers.py` and every Playwright call in `webkit.py`. No test above the harness names a library type. Replacing either library touches its adapter and that adapter's unit tests only.
- **Review delegated to this stage — NFDR QC-90's class half** (a change to either adapter's unit-test module): **pass for everything this change adds.** Every new case stands in with `create_autospec(<library class>, spec_set=True, instance=True)`: `WebDriver` in `test_e2e_drivers.py`, and `Page`, `Browser` and `Playwright` in `test_e2e_webkit.py`. No new class is defined in either module. The base's `FakeElement`, `FakeDriver`, `FakeLocator`, `FakePage`, `FakeBrowser`, `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint` remain, untouched, and are handed on by the spec's `deferred_decisions.md` entry (Out of Scope).
- **Review delegated to this stage — NFDR QC-48** (a change that adds a test reading the clock): **does not arise.** No new test reads a clock. The adapter cases take no clock, and the legs tests that do already hand in a checked mock of `Clock`, unchanged. No test asserts how long a step took.
- **Review delegated to this stage — NFDR QC-40 and QC-39** (a change that adds or moves a test dependency, or touches `.behave/`'s manifest or a build definition): **do not arise.** `selenium` and `playwright` are already pinned in `pyproject.toml`'s `dev` group (`selenium==4.53.0`, `playwright==1.65.2`), and importing them from two unit-test modules adds no dependency. `.behave/` and `images/` are unchanged.
- **Reviews not reached:** QC-23 and QC-27 (a change to `web/` or `web/surface/`) and QC-73 (a change to `motion.js`): the change touches none of them.
- **The packet:** nothing this design fixes requires code the Python packet forbids. The adapters keep the collaborator they are already handed, the driver or the page, and build nothing themselves. The new unit tests hand checked mocks through the constructors and touch no real browser, process or clock (`languages/python/testing.md` § Rules; `conventions.md` § Constructs). The scripts are Python string constants run in the page by the libraries, as at the base. They are not part of the `web/surface` unit the JavaScript packet governs, and the design adds no JavaScript file.
- **QA's step:** QA's record says its way in reaches none of this change, and this design asks nothing of QA's scenarios.
