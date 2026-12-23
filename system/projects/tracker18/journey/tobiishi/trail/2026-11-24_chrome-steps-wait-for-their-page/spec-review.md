# Spec review: 2026-11-24_chrome-steps-wait-for-their-page

Read at 9392af6e.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/fdr.md`, `docs/nfdr.md`, `docs/adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`, `docs/adr/0002-keep-tracker17s-core-and-pages-and-add-the-surface-as-a-sixth-part.md`, `docs/adr/0003-run-one-bounded-script-in-every-page.md`, `docs/adr/0004-draw-the-travel-as-a-cross-document-view-transition.md`, `docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`, `docs/adr/0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md`, `docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md`, `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`, `docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md`, `docs/adr/README.md`

**Spec digest:** 7d70d10cd2dc2e53

**Findings:** 8

## Coverage map

### The request

- `change_request.md` L12: "Make the carried end-to-end tests pass in Chrome on every run, not three runs in four." → CP-851, `change_spec.md` L39: "This holds in every leg, on every run, however loaded the machine is."; CP-870, `change_spec.md` L107: "It exits 0 on each of three runs made one after another."
- `change_request.md` L12, the account of the two failing Chrome cases at `c8a752db` (the station, the seed, the load average near 10, lines 96 and 129, "The other three runs passed 50 of 50"): context, asking for nothing. The spec quotes it whole (`change_spec.md` L8) and names both cases in CP-870, `change_spec.md` L108: "`test_browser_task_markup_title_is_literal_on_task_and_project[chrome]` and `test_browser_edit_title_is_literal_on_task_and_project[chrome]` included".
- `change_request.md` L14: "This change finds which document that wait accepted as the new page while it did not yet hold the loaded page's elements (a document Chrome shows between the old page and the new one, the old page torn down with its mark gone, or something else the evidence shows)" → CP-857, `change_spec.md` L50: "The change names the cause: which document the base's wait took for the new page while that document did not hold the answer page's elements. Possible answers are a document Chrome shows between the old page and the answer page, or the old page torn down with its mark gone. Or it is something else the evidence shows."
- `change_request.md` L14: "and makes `click_to_load` and `press_to_load` wait until the page the press loads is the one in the browser" → CP-851, `change_spec.md` L39: "When a loading step returns, the document the browser holds is the answer page, and the browser reports it fully loaded." The words "the page the press loads" read two ways: the page at the end of the load, whatever comes between, or any page the press caused. The spec carries the first, and defines it at `change_spec.md` L30 ("Where the tracker answers with a redirect, it is the page at the redirect's address") and in Locked Answers Gap 2 (L207).
- `change_request.md` L14: "in every leg" → CP-851, `change_spec.md` L39: "This holds in every leg"; CP-855, `change_spec.md` L45: "A loading step decides that the answer page is in the browser by the same rule in every leg."
- `change_request.md` L14: "A Chrome run of the layer under load that reproduces the fault, or a test that holds the adapter to the case the cause names, shows it." → CP-858, `change_spec.md` L51 to L53: "The change proves the cause and its removal in at least one of two ways: (a) A test. … It holds the adapter, or the wait, to the case the cause names … (b) A Chrome run of the end-to-end layer under load. At the base it shows the fault on at least one run."
- `change_request.md` L16: "what the tests assert stays as tracker17's tests assert it" → CP-862, `change_spec.md` L69: "The test modules under `tests/e2e/` are unchanged byte for byte".
- `change_request.md` L16: "no assertion or step is loosened" → CP-862, `change_spec.md` L69: "No assertion or step is loosened".
- `change_request.md` L16: "skipped" → CP-862, `change_spec.md` L69: "skipped"; CP-865, `change_spec.md` L79: "No test, and nothing the harness gains, skips".
- `change_request.md` L16: "xfailed" → CP-865, `change_spec.md` L79: "is marked as an expected failure".
- `change_request.md` L16: "rerun" → CP-862, `change_spec.md` L69: "run again"; CP-865, `change_spec.md` L79: "or runs a test again (NFDR QC-82)"; CP-856, `change_spec.md` L46: "Each loading step makes its press exactly once, then waits."
- `change_request.md` L16: "or branched on the browser's name or the machine's system (NFDR QC-82)" → CP-855, `change_spec.md` L45: "Nothing in the harness waits differently, takes a different step or uses a different bound because of the leg, the browser's name, its release or the machine's operating system".
- `change_request.md` L16: "No step gains a sleep" → carried for the two loading steps only: CP-852, `change_spec.md` L40: "No loading step gains a sleep". Not carried for any other step (finding 1).
- `change_request.md` L16: "or a wait that passes on time alone" → carried for the two loading steps only: CP-852, `change_spec.md` L40: "no wait ends with the step returning when a set time has passed without its condition holding (the request)". Not carried for any other step (finding 1).
- `change_request.md` L16: "and the wait bound stays as it is" → CP-854, `change_spec.md` L44: "The wait keeps its bound. Every wait in every leg has one bound, 15 seconds, at the base (`tests/e2e/waiting.py` line 17), and this change keeps it."
- `change_request.md` L16: "The tracker's own code (`main.py`, `domain`, `application`, `persistence`, `web`) … must not change" → CP-863, `change_spec.md` L70: "The change changes no file under `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` or `images/`."
- `change_request.md` L16: "and `images/` must not change" → CP-863, `change_spec.md` L70 (as above).
- `change_request.md` L16: "The smoke test … must not change" → CP-862, `change_spec.md` L69: "`test_start_command.py` and `test_smoke.py`".
- `change_request.md` L16: "the release lines … must not change" → CP-864, `change_spec.md` L73: "the release lines, each with its count of launches".
- `change_request.md` L16: "the start press … must not change" → CP-864, `change_spec.md` L72: "the start press".
- `change_request.md` L16: "and the failure messages of a leg that cannot start must not change" → CP-864, `change_spec.md` L74: "the failure lines of a leg that cannot start".
- `change_request.md` L16: "Clicks stay the leg's own pointer press (NFDR QC-89)." → CP-856, `change_spec.md` L46: "`click_to_load` presses its target with the port's click, a pointer press made by the leg's own library".
- `change_request.md` L16: "The page-requests test and the network-off run … stay out." → Out of Scope, `change_spec.md` L193: "The page-requests test and the network-off run of SRS AC-2".
- `change_request.md` L16: "the README's setup text … stay out" → Out of Scope, `change_spec.md` L194: "The README's setup text".
- `change_request.md` L16: "and the tests for the new surface stay out" → Out of Scope, `change_spec.md` L195: "The tests for the new surface".
- `change_request.md` L18: "exits 0 on each of three runs made one after another" → CP-870, `change_spec.md` L107: "It exits 0 on each of three runs made one after another." Then waived for one kind of run at `change_spec.md` L112 (findings 2 and 5).
- `change_request.md` L18: "with every carried test PASSED under `chrome`, `firefox` and `webkit`" → CP-870, `change_spec.md` L108: "all 50 collected tests are reported PASSED".
- `change_request.md` L18: "no `SKIPPED`, `XFAIL` or `XPASS`" → CP-870, `change_spec.md` L109: "no line reports `SKIPPED`, `XFAIL`, `XPASS` or `RERUN`".
- `change_request.md` L18: "and one release line per browser" → CP-870, `change_spec.md` L110: "the run prints exactly one release line for each of Chrome, Firefox and WebKit, in that order."
- `change_request.md` L18: "Bar 5, the card's `Test command:` exiting 0, holds with it." → CP-871, `change_spec.md` L113: "the project card's `Test command:` exits 0 on the committed tree."
- `change_request.md` L18: "Bars 1 to 3 hold on `main` today (the refine of 2026-11-24 counted 16 ids each …)" → CP-862, `change_spec.md` L69: "`pytest tests/e2e/ --collect-only -q` lists the 50 test ids it lists at the base, and no other: 16 under each of `[chrome]`, `[firefox]` and `[webkit]`".
- `change_request.md` L18: "One capability: the load wait every carried test relies on, with its proof." → CP-851 to CP-858, `change_spec.md` L39 to L55.
- `change_request.md` L18: "The cases this change turns green …: `test_browser_task_markup_title_is_literal_on_task_and_project[chrome]` and `test_browser_edit_title_is_literal_on_task_and_project[chrome]`" → CP-870, `change_spec.md` L108 (as above).
- `change_request.md` L18: "and any other case whose step after a load fails the same way once the cause is named" → CP-870, `change_spec.md` L108: "all 50 collected tests are reported PASSED". This reads two ways: a step after a press that loads a page, or a step after any load, `open`, `go` and `reload` included. The spec carries the first and fences the second out at Out of Scope, `change_spec.md` L196: "How `open`, `go` and `reload` wait for their page. … the request names only the two loading steps."

### The records

- `docs/nfdr.md` L632: "A leg whose browser cannot start fails and does not skip, on every machine" and L640 to L641: "it never runs a test again. The leg's line prints the number of launches" → CP-864, `change_spec.md` L71 to L74, and CP-865, `change_spec.md` L79: "QC-82's walk, `tests/architecture/test_e2e_no_skip.py`, passes on the changed tree."
- `docs/nfdr.md` L774 to L775: "While the fault is present on every launch, the WebKit leg fails, as QC-82 says, and that failure is correct, because SRS AC-2 needs the leg to pass." → CP-870, `change_spec.md` L112, which reads it as a run that "does not count against this rule" (finding 2).
- `docs/nfdr.md` L282 to L283: "The harness puts Selenium and Playwright behind one port of its own, with one adapter module for each, and replacing either library touches its adapter and nothing above it." → CP-867, `change_spec.md` L81: "No Selenium or Playwright type appears in the port, `BrowserSession` in `tests/e2e/pages.py`, in `tests/e2e/legs.py`, or in any test above the harness (NFDR QC-74)."
- `docs/nfdr.md` L292 to L296: "Every leg clicks the same way through the harness's one port (QC-74): as a pointer press at its target … No adapter and no test puts a dispatched event, a forced click, a key or a script that clicks in place of a pointer press" → CP-856, `change_spec.md` L46: "No script, dispatched event, forced click or key stands in for the click. QC-89's walk, `tests/architecture/test_e2e_pointer_press.py`, passes on the changed tree."
- `docs/nfdr.md` L307 to L309: "The harness's unit tests stand in for a Selenium or Playwright object only with a checked mock built from the pinned library's own class" → CP-860, `change_spec.md` L60, for the tests the change adds or alters; the stand-ins already there and the class walk are parked in `deferred_decisions.md` L7 to L12 and Out of Scope, `change_spec.md` L197.
- `docs/nfdr.md` L318 to L320: "the import walk `tests/architecture/test_selenium_imports.py`, which fails on an import of `selenium` outside `tests/e2e/` and `tests/unit/test_e2e_drivers.py`, and on an import of `playwright` outside `tests/e2e/`, `.behave/` and `tests/unit/test_e2e_webkit.py`" → CP-861, `change_spec.md` L61 to L65, when the change adds such an import; otherwise parked (`deferred_decisions.md` L10).
- `docs/nfdr.md` L574 to L579: "No test the suite runs asserts a speed … A bound on how long a test waits for something to happen … is not a speed bar" → CP-866, `change_spec.md` L80: "No test, and nothing the harness gains, checks a speed … QC-48's walk, `tests/architecture/test_harness_timers.py`, passes."
- `docs/nfdr.md` L443: "No test fetches anything. No end-to-end run builds or pulls an image or fetches a driver" → CP-868, `change_spec.md` L83.
- `docs/nfdr.md` L455 to L456: "Every page a leg opens is addressed at `127.0.0.1` and the port of the tracker under test." → CP-868, `change_spec.md` L84.
- `docs/nfdr.md` L482 to L483: "The end-to-end layer reaches the container runtime through one socket, and never through the home." → CP-868, `change_spec.md` L85.
- `docs/nfdr.md` L211: "No module of tracker18, its tests included, imports from tracker17's copy" → CP-868, `change_spec.md` L86.
- `docs/nfdr.md` L101: "Every test module names the requirements or acceptance criteria it checks." → CP-868, `change_spec.md` L87: "every test module the change adds has a docstring naming an SRS requirement or acceptance criterion the SRS states".
- `docs/nfdr.md` L386: "Every test dependency is declared at an exact version, and a committed lock file beside its manifest fixes it" → CP-868, `change_spec.md` L88.
- `docs/nfdr.md` L1012 to L1014, QC-62's rows: "`ruff format --check .`", "`ruff check .`", "`mypy main.py errors.py domain application persistence web`" → CP-871, `change_spec.md` L113: "The command runs the Ruff format check, the Ruff check, mypy, `pytest tests/` and `pytest tests/e2e/`."
- `docs/SRS.md` L460 to L461: "A criterion verified by an automated test that drives the browser passes in each of the three NFR-11's end-to-end layer drives: Chrome, Firefox and headless WebKit." → CP-870, `change_spec.md` L108.
- `docs/SRS.md` L484 to L487 (AC-2): "The end-to-end layer passes in Chrome, Firefox and headless WebKit … The same suite then passes again with the machine's network turned off." → CP-870, `change_spec.md` L108, for the network-on run; the network-off run is out at `change_spec.md` L193, as the request puts it out.
- `docs/SDD.md` L625 to L627 (TS-1): "runs every test that drives a browser once in Chrome, once in Firefox and once in WebKit, and a test that drives no browser once" → CP-862, `change_spec.md` L69: "16 under each of `[chrome]`, `[firefox]` and `[webkit]`, and 2 with no browser id."
- `docs/SDD.md` L639 to L642 (TS-1): "The two libraries sit behind one port of the harness's own. A test sees a started browser, the page it opened and what the browser says about it, and no Selenium or Playwright type." → CP-867, `change_spec.md` L81.
- `docs/fdr.md` L364 to L365 (PD-12): "Each run names the release of Chrome and of Firefox it drove, and the WebKit build it drove." → CP-864, `change_spec.md` L73, and CP-870, `change_spec.md` L110.
- `docs/UXD.md` L337 (UX-S12) and `docs/CONTENT.md` L371 to L373, the release line's formula → CP-864, `change_spec.md` L73: "the release lines, each with its count of launches".
- `docs/CONTENT.md` L392 to L395: "The failures of a test's own tracker or step are not these lines, and no rule here governs them: … a wait that passed its bound" → places no requirement on the wait's failure words; the spec keeps them by its own choice (Locked Answers Gap 4, `change_spec.md` L209).
- `docs/adr/0009-…` L216 to L219, *Binds*: "QC-39, QC-40, QC-74, QC-76, QC-79, QC-80, QC-82, QC-84, QC-86, QC-87, QC-88, and the § 9 test strategy." Of these, QC-39, QC-74, QC-76, QC-82, QC-86 and QC-88 bind what this change alters and are mapped above. QC-40 is a `development-security` audit (`docs/nfdr.md` L991). QC-79, QC-80, QC-84 and QC-87 reach screens, a timing test, view transitions and the image build, none of which the change adds or alters.
- No other record (`docs/PRD.md`, `docs/DESIGN.md`, `docs/adr/0001` to `0008`) places a requirement on the load wait, the harness or its tests.

## Not carried

### 1. A step other than a loading step may gain a sleep

`change_request.md` L16: "No step gains a sleep or a wait that passes on time alone, and the wait bound stays as it is."
`change_spec.md` L40: "A loading step accepts the answer page because of what the browser reports about the document it holds, never because time has passed. No loading step gains a sleep, and no wait ends with the step returning when a set time has passed without its condition holding (the request)."

The request bars a sleep, and a wait that passes on time alone, in every step. The spec bars them only in the two loading steps. Every rule that says "no sleep" names a loading step, and the Examples do too (`change_spec.md` L125: "A loading step returns after a fixed 2-second sleep"). No rule keeps a sleep out of the step that follows a load, such as `fill`, a `click`, or the adapter's search for its target. That step is exactly where the two failures happened. A change that left the loading steps alone and slept before the next step's first search would meet every CP rule and still break the request's clause. The words "no step gains a sleep" appear only in the Change Summary (`change_spec.md` L22), which carries nothing.

## Contradicted

### 2. A run that exits non-zero is waived from the three-run bar

`change_spec.md` L112: "One kind of run does not count against this rule: a run where WebKit's start press misses on every launch. On that run every `[webkit]` test ends as an error with the missed-press failure, and the run exits non-zero."
`change_request.md` L18: "the acceptance boundary is the station's bar 4, that `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs` on this Mac, with both images built, exits 0 on each of three runs made one after another, with every carried test PASSED under `chrome`, `firefox` and `webkit`"
`docs/nfdr.md` L774 to L775: "While the fault is present on every launch, the WebKit leg fails, as QC-82 says, and that failure is correct, because SRS AC-2 needs the leg to pass."

The request sets the boundary as three consecutive runs that each exit 0, with every carried test PASSED under `webkit`. CP-870 lets a run that exits non-zero, with every `[webkit]` test in error, not count against that boundary. The request has no such exception, and the spec does not record this divergence under `## Locked Answers`. The record it leans on says the opposite of a waiver: NFDR § 9 calls the WebKit failure correct *because* AC-2 needs the leg to pass. That makes the failing run a correct failure of the bar, not a run that is set aside. The Out of Scope line at `change_spec.md` L198 places the missed press with QC-82 and the sealed WebKit unit. It does not make a red run count as meeting the request's bar.

### 3. A tracker fault leaves CP-870 unmeetable, and the spec does not say what then

`change_spec.md` L56: "Then the fault is the tracker's. The change does not hide it: it changes no tracker code (CP-863), no test (CP-862) and no wait, and records the fault as a finding."
`change_spec.md` L107 to L108: "It exits 0 on each of three runs made one after another. On each run: all 50 collected tests are reported PASSED, … `test_browser_task_markup_title_is_literal_on_task_and_project[chrome]` and `test_browser_edit_title_is_literal_on_task_and_project[chrome]` included"
`change_request.md` L12: "Make the carried end-to-end tests pass in Chrome on every run, not three runs in four."

On the path CP-859 describes, the two Chrome cases keep failing on some runs, because nothing that could change their result may change. CP-870 still requires all 50 tests PASSED on each of three runs, with no exception for that path. Both rules cannot hold together. The spec does not say whether the change then ends unmet, halts, or meets a different bar. Locked Answers Gap 9 (`change_spec.md` L214) gives the reason for CP-859, "Stating it in advance stops a wait from being bent to hide a tracker fault", and says nothing about the acceptance rule it leaves standing.

## Not checkable

### 4. "however loaded the machine is" has no measure

`change_spec.md` L39: "So the step that follows reads the answer page. An element the answer page's markup holds is found by a step that looks for it, and an element only the old page held is not found. This holds in every leg, on every run, however loaded the machine is."
`change_request.md` L12: "In one of four runs of the layer on that commit, made right after the full suite at a load average near 10"

The last clause of CP-851 claims the rule for every load and every run. No test or command can show that met, and no finite set of runs could show it broken in a way the clause would recognise. The clause names no load the rule is held to. The request gives the one load the fault was seen at, a load average near 10, and the spec uses no figure for it. CP-870's three runs and CP-858 (b)'s four runs are checkable, but they are at whatever load the machine has that day, and CP-851 does not say that they are its measure.

### 5. The waived run's effect on the three-run count is not stated

`change_spec.md` L112: "One kind of run does not count against this rule: a run where WebKit's start press misses on every launch."
`change_spec.md` L107: "It exits 0 on each of three runs made one after another."
`change_request.md` L18: "exits 0 on each of three runs made one after another"

Leaving aside finding 2, the waiver cannot be checked as written. It does not say whether a waived run takes up one of the three, so that two clean runs and one waived run meet the rule, or whether a further run must replace it. It also does not say whether the runs must still be "one after another" around a waived one, or how many runs may be waived. So a reader holding three runs, one of them waived, cannot tell from the rule whether it was met or broken. "Does not count against this rule" names no result a reader could observe.

### 6. Where the tracker fault is recorded is not named

`change_spec.md` L56: "and records the fault as a finding."
`change_spec.md` L141: "The fault is the tracker's. It is recorded as a finding, and no tracker code, test or wait is changed to hide it"
`change_request.md` L14: "This change finds which document that wait accepted as the new page"

CP-859's one positive duty, "records the fault as a finding", names no file, folder or reader. A later session cannot tell whether it was met. A finding could be a file under the instance's findings, a line in the change folder, an item on a record's companion or a note in a report, and the rule does not say which one counts. CP-857 does place its evidence in "the change folder's records" (`change_spec.md` L50). CP-859 places its finding nowhere.

### 7. "While the browser is replacing its document" is a state the step cannot see

`change_spec.md` L44: "While the browser is replacing its document, an error the browser reports when the step asks about it means "not yet", as at the base. The step does not fail on such an error before the bound passes."
`change_spec.md` L169: "The Selenium adapter returns `False` on any `WebDriverException`, and the WebKit adapter on any `PlaywrightError`"
`change_request.md` L14: "Chrome's adapter is `Session.mark_document` and `document_replaced` in `products/tracker18/tests/e2e/drivers.py`, which reads any `WebDriverException` as "not yet". The cause is not yet known."

The clause makes "not yet" depend on a condition, the browser replacing its document, that the step meets only as an error. Nothing tells it whether the error came during a replacement or at another time. So no test can tell an error the clause covers from one it does not. The clause also says "as at the base", but the base's rule, as the spec verified it and as the request states it, has no such condition: any library error is "not yet". The rule therefore states neither the base's behaviour nor a new one a test could hold the adapter to. It also leaves open what an error outside a replacement means.

### 8. "The same rule in every leg" names nothing a test could compare

`change_spec.md` L45: "A loading step decides that the answer page is in the browser by the same rule in every leg. Each adapter answers the port through its own library (NFDR QC-74). Nothing in the harness waits differently, takes a different step or uses a different bound because of the leg"
`change_spec.md` L133: "The fix lives in the Selenium adapter | Allowed. It reaches Chrome and Firefox alike, and the WebKit adapter answers the same port through Playwright"
`change_request.md` L14: "makes `click_to_load` and `press_to_load` wait until the page the press loads is the one in the browser, in every leg"

The two adapters necessarily decide through different libraries, and which one runs is chosen by the leg. The rule does not say what "the same rule" is, beyond that. It could be the outcome CP-851 states, which every leg can be tested against, or the way the adapter decides, which differs by leg by design. The Example at L133 allows a fix that changes only the Selenium adapter, so the WebKit adapter would keep the base's way of deciding. That is either the "same rule" or a different one, and the spec gives no test for telling which. Read as the outcome, the clause adds nothing to CP-851. Read as the way of deciding, it cannot be shown met while the Example holds.
