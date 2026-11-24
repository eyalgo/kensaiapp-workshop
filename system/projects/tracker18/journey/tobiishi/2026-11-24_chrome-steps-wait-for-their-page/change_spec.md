# Change Spec — a step that loads a page waits until the page it loaded is the one in the browser

**Date:** 2026-11-24
**Category:** nfdr
**Behaviour:** changing
**Request:** the **Request** of this folder's `change_request.md`, verbatim:

> Make the carried end-to-end tests pass in Chrome on every run, not three runs in four. Opened from the station `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (item 6 on the seed `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`), its fourth unit. The third, `tracker18 · tobiishi · 2026-11-23_webkit-start-press-and-date-field`, sealed on 2026-11-24 at `c8a752db` with WebKit green. In one of four runs of the layer on that commit, made right after the full suite at a load average near 10, two Chrome cases failed with `NotOnPage` on the first step after a step that loads a new page. `test_browser_task_markup_title_is_literal_on_task_and_project[chrome]` failed at `products/tracker18/tests/e2e/test_tasks.py` line 96, filling `#task-title` right after `create_project`, whose last step is `click_to_load` on Create: the page held no `#task-title`. `test_browser_edit_title_is_literal_on_task_and_project[chrome]` failed at line 129, clicking the link holding 'Alpha' right after `click_to_load` on the link 'Projects': the page held no such link. The other three runs passed 50 of 50.
>
> So the step after a load found a page without the elements the loaded page has. The wait both steps rely on is `DrivenBrowser._wait_for_new_page` in `products/tracker18/tests/e2e/legs.py`: it marks the document on `window` before the press (`MARK_SCRIPT`) and waits until `REPLACED_SCRIPT` reads the mark gone and `document.readyState === 'complete'` (`products/tracker18/tests/e2e/pages.py` lines 111 to 114). Chrome's adapter is `Session.mark_document` and `document_replaced` in `products/tracker18/tests/e2e/drivers.py`, which reads any `WebDriverException` as "not yet". The cause is not yet known. This change finds which document that wait accepted as the new page while it did not yet hold the loaded page's elements (a document Chrome shows between the old page and the new one, the old page torn down with its mark gone, or something else the evidence shows), and makes `click_to_load` and `press_to_load` wait until the page the press loads is the one in the browser, in every leg. A Chrome run of the layer under load that reproduces the fault, or a test that holds the adapter to the case the cause names, shows it.
>
> What must not be weakened: what the tests assert stays as tracker17's tests assert it, and no assertion or step is loosened, skipped, xfailed, rerun or branched on the browser's name or the machine's system (NFDR QC-82). No step gains a sleep or a wait that passes on time alone, and the wait bound stays as it is. The tracker's own code (`main.py`, `domain`, `application`, `persistence`, `web`) and `images/` must not change. The smoke test, the release lines, the start press and the failure messages of a leg that cannot start must not change. Clicks stay the leg's own pointer press (NFDR QC-89). The page-requests test and the network-off run, the README's setup text, and the tests for the new surface stay out.
>
> Sizing: the acceptance boundary is the station's bar 4, that `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs` on this Mac, with both images built, exits 0 on each of three runs made one after another, with every carried test PASSED under `chrome`, `firefox` and `webkit`, no `SKIPPED`, `XFAIL` or `XPASS`, and one release line per browser. Bar 5, the card's `Test command:` exiting 0, holds with it. Bars 1 to 3 hold on `main` today (the refine of 2026-11-24 counted 16 ids each for `[chrome]`, `[firefox]` and `[webkit]`). One capability: the load wait every carried test relies on, with its proof. The cases this change turns green, red when it opens on one run in four: `test_browser_task_markup_title_is_literal_on_task_and_project[chrome]` and `test_browser_edit_title_is_literal_on_task_and_project[chrome]`, and any other case whose step after a load fails the same way once the cause is named.

**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened; Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened

---

## Change Summary

The end-to-end tests have two steps that press something and then wait for the page that press loads: `click_to_load` and `press_to_load`. After this change, each of them returns only once the page the tracker sent in answer to the press is the page in the browser, fully loaded. Today, in Chrome under load, they can return while the browser holds some other document, so the next step finds the page without its elements and the test fails one run in four. The change finds out which document that was, shows it with evidence, and fixes the wait the same way for Chrome, Firefox and WebKit. The tests themselves, the tracker and the images do not change, and no step gains a sleep.

Paths below are relative to the product root, the directory `system/projects/tracker18/project.md` names in its `Product path:` field, unless a command says it is typed from the instance root. These words are used as follows:

- A *leg* is one browser the run drives. Its *id* is the one each of its tests carries: `chrome`, `firefox` or `webkit`.
- A *loading step* is `DrivenBrowser.click_to_load` or `DrivenBrowser.press_to_load`.
- The *press* is the act a loading step makes on its target: the port's pointer click for `click_to_load`, and the port's key press for `press_to_load`.
- The *old page* is the document the browser held when the loading step began.
- The *answer page* is the page the tracker sends in answer to the press. Where the tracker answers with a redirect, it is the page at the redirect's address.
- The *base* is commit `991d23d7`, from which this change's worktree was cut.

---

## Rules

### The loading steps wait for the answer page

- **CP-851:** When a loading step returns, the document the browser holds is the answer page, and the browser reports it fully loaded. It is not the old page, and not the old page while it is being torn down. Nor is it any other document the browser holds between the old page and the answer page. So the step that follows reads the answer page. An element the answer page's markup holds is found by a step that looks for it, and an element only the old page held is not found. This holds in every leg, on every run, however loaded the machine is.
- **CP-852:** A loading step accepts the answer page because of what the browser reports about the document it holds, never because time has passed. No loading step gains a sleep, and no wait ends with the step returning when a set time has passed without its condition holding (the request). Two cases have to come out right:
  - **The same address.** An answer page at the same address as the old page is still told apart from the old page and waited for.
  - **A redirect.** The tracker answers every form submission with a redirect, `303 See Other` with an empty body and a `Location` header (`web/routes.py` lines 1325 to 1326). There, the step does not return while the browser holds anything that comes before the page at the redirect's address.
- **CP-853:** Each loading step waits for its own answer page. When two loading steps run one after the other, the second never takes the first step's answer page as its own.
- **CP-854:** The wait keeps its bound. Every wait in every leg has one bound, 15 seconds, at the base (`tests/e2e/waiting.py` line 17), and this change keeps it. If the answer page is not in the browser when the bound passes, the step fails with `WaitedPastBound`, in the base's words: `This step waited 15 seconds for a new page to replace this one and load completely. When the wait ended, that still wasn't true.` While the browser is replacing its document, an error the browser reports when the step asks about it means "not yet", as at the base. The step does not fail on such an error before the bound passes.
- **CP-855:** A loading step decides that the answer page is in the browser by the same rule in every leg. Each adapter answers the port through its own library (NFDR QC-74). Nothing in the harness waits differently, takes a different step or uses a different bound because of the leg, the browser's name, its release or the machine's operating system (the request; NFDR QC-82). Chrome and Firefox share one adapter, so a change to it reaches both.
- **CP-856:** The press does not change (NFDR QC-89). `click_to_load` presses its target with the port's click, a pointer press made by the leg's own library: WebDriver's element click in Chrome and Firefox, Playwright's pointer click in WebKit. `press_to_load` sends its key through the port's key press. Each loading step makes its press exactly once, then waits. No script, dispatched event, forced click or key stands in for the click. QC-89's walk, `tests/architecture/test_e2e_pointer_press.py`, passes on the changed tree.

### The cause, and the proof

- **CP-857:** The change names the cause: which document the base's wait took for the new page while that document did not hold the answer page's elements. Possible answers are a document Chrome shows between the old page and the answer page, or the old page torn down with its mark gone. Or it is something else the evidence shows. The cause is named from evidence that the change folder's records give: the command, the commit it ran on, and what came back. Reasoning alone does not name it. That evidence also settles what the base's `NotOnPage` meant. At the base, the Selenium adapter reports "the page has none" in two cases: when nothing matched the target, and when the one match went stale on both of its tries (`tests/e2e/drivers.py` lines 237 to 252). So the request's "the page held no `#task-title`" is only one reading of the failure.
- **CP-858:** The change proves the cause and its removal in at least one of two ways:
  - **(a) A test.** It runs in the project card's `Test command:`, fails at the base and passes on the changed tree. It holds the adapter, or the wait, to the case the cause names: given a browser whose document is in the state the cause names, the loading step does not return, and the adapter does not report the answer page as in the browser.
  - **(b) A Chrome run of the end-to-end layer under load.** At the base it shows the fault on at least one run. Run the same way on the changed tree, it shows the fault on none of at least four runs. The records give the command, how the load was made and how heavy it was, both commits, and each run's outcome.

  Either way, the proof covers both failing cases the request names, or says why one cause accounts for both.
- **CP-859:** The evidence might show that the document the wait accepted was the answer page, fully loaded, and that the answer page itself lacked the elements. Then the fault is the tracker's. The change does not hide it: it changes no tracker code (CP-863), no test (CP-862) and no wait, and records the fault as a finding.

### Stand-ins for the browser libraries: QC-90

- **CP-860:** This rule covers any unit test the change adds, and any unit test it alters, that stands in for a Selenium or Playwright object. Such a test stands in only with a checked mock built from the pinned library's own class, `create_autospec(<class>, spec_set=True, instance=True)`, and defines no class of its own in its place (NFDR QC-90). It does not use the hand-written stand-ins the base defines: `FakeElement` and `FakeDriver` in `tests/unit/test_e2e_drivers.py`, and `FakeLocator`, `FakePage`, `FakeBrowser`, `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint` in `tests/unit/test_e2e_webkit.py`. A unit test this change leaves as it is keeps its stand-ins (Out of Scope). The layer-6 walk QC-90 asks for, which would catch such a class, does not exist yet. Until it does, `development-design` reviews any change to either module for this, as QC-90's *verified by* says.
- **CP-861:** A test under CP-860 may import its library to build its mocks: `selenium` in `tests/unit/test_e2e_drivers.py`, or `playwright` in `tests/unit/test_e2e_webkit.py`. If one does, the import walk `tests/architecture/test_selenium_imports.py` changes to the allowed set NFDR QC-90's *verified by* states:
  - `selenium` is allowed in `tests/e2e/` and `tests/unit/test_e2e_drivers.py`, and the walk fails on an import of it anywhere else;
  - `playwright` is allowed in `tests/e2e/`, `.behave/` and `tests/unit/test_e2e_webkit.py`, and the walk fails on an import of it anywhere else.

  Each case plants a tree to show the walk can fail. At the base the walk allows neither unit-test module (`tests/architecture/test_selenium_imports.py` lines 98 and 103). If the change adds no such import, the walk stays as at the base.

### What stays as it is

- **CP-862:** The test modules under `tests/e2e/` are unchanged byte for byte: `test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py`, `test_start_command.py` and `test_smoke.py`. No assertion or step is loosened, skipped, marked to fail, run again or made to depend on the browser (NFDR QC-82). `pytest tests/e2e/ --collect-only -q` lists the 50 test ids it lists at the base, and no other: 16 under each of `[chrome]`, `[firefox]` and `[webkit]`, and 2 with no browser id. `pytest tests/` still collects no test under `tests/e2e/`.
- **CP-863:** The change changes no file under `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` or `images/`.
- **CP-864:** These behaviours of the harness stay exactly as at the base:
  - the start press;
  - the release lines, each with its count of launches;
  - the failure lines of a leg that cannot start;
  - the line printed when the run's own tracker does not start;
  - how `open`, `go` and `reload` wait for their page.

  The tests that pin them at the base still pass unchanged: `tests/integration/test_e2e_release_lines.py`, `test_e2e_start_press.py`, `test_e2e_without_runtime.py`, `test_e2e_webkit_absent.py` and `test_e2e_tracker.py`.
- **CP-865:** No test, and nothing the harness gains, skips, is marked as an expected failure, or runs a test again (NFDR QC-82). In the output of `pytest tests/e2e/ -v`, each collected test id appears once, with one outcome. QC-82's walk, `tests/architecture/test_e2e_no_skip.py`, passes on the changed tree.
- **CP-866:** No test, and nothing the harness gains, checks a speed or fails because the tracker or a browser took longer than a limit (NFDR QC-48). The one bound on a wait (CP-854) is a limit on how long the step waits, not a speed requirement. The suite gains no test that loads the machine or reads how loaded it is: a run under load (CP-858 (b)) is evidence recorded outside the suite. QC-48's walk, `tests/architecture/test_harness_timers.py`, passes.
- **CP-867:** No Selenium or Playwright type appears in the port, `BrowserSession` in `tests/e2e/pages.py`, in `tests/e2e/legs.py`, or in any test above the harness (NFDR QC-74). Whatever the wait needs from Selenium lives in `tests/e2e/drivers.py`, and whatever it needs from Playwright lives in `tests/e2e/webkit.py`. Replacing either library still touches only its adapter and that adapter's unit tests (NFDR QC-74; QC-90). `development-design` reviews this, as QC-74's *verified by* says.
- **CP-868:** Each walk below passes on the changed tree. The record behind each is cited:
  - NFDR QC-76, `tests/architecture/test_e2e_no_fetch.py`: nothing the harness gains fetches anything, builds or pulls an image, or runs Playwright's install.
  - NFDR QC-86, `tests/architecture/test_e2e_page_address.py`: nothing writes a web address whose host is not `127.0.0.1`.
  - NFDR QC-88, `tests/architecture/test_e2e_runtime_socket.py`: the harness reaches the container runtime only through the one socket.
  - NFDR QC-72, `tests/architecture/test_copy_stands_alone.py`: nothing imports from tracker17's copy.
  - NFDR QC-11, `tests/architecture/test_trace.py`: every test module the change adds has a docstring naming an SRS requirement or acceptance criterion the SRS states, and holds no `CP-` identifier.
  - NFDR QC-39, `tests/architecture/test_pins.py`: any test dependency the change adds is declared at an exact version and fixed by `uv.lock`.

### The existing tests that may change

- **CP-869:** Some existing tests may change along with the design's way of telling that the answer page is in the browser. They are:
  - `tests/unit/test_e2e_legs.py`'s tests of the loading steps and their helper `recording_session`: `test_click_to_load_calls_mark_document_click_and_document_replaced_in_that_order_with_one_mark`, `test_press_to_load_does_the_same_with_press`, `test_two_loading_steps_use_two_different_marks` and `test_a_load_that_never_finishes_raises_waited_past_bound_naming_a_new_page`;
  - `tests/unit/test_e2e_pages.py`'s port tests: `test_each_new_session_method_raises_not_implemented_on_the_port` and `test_the_port_names_every_new_method_once`.

  Whatever changes, they keep asserting:
  - each loading step makes its press exactly once, through `click` for `click_to_load` and through `press` with its key for `press_to_load`;
  - the step returns only after the session reports the answer page in the browser;
  - two loading steps each wait for their own page;
  - a page that never comes raises `WaitedPastBound`;
  - every method of the bare port raises `NotImplementedError`.

  The `click_to_load` and `press_to_load` cases of `test_a_wait_that_never_holds_names_what_it_waited_for_in_the_change_texts_words` pass unchanged, with the words `a new page to replace this one and load completely` (CP-854).

### The result

- **CP-870:** Run on the owner's Mac, with both images built and the WebKit build installed: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`, typed from the instance root. It exits 0 on each of three runs made one after another. On each run:
  - all 50 collected tests are reported PASSED, so every carried browser test passes under `chrome`, `firefox` and `webkit`, `test_browser_task_markup_title_is_literal_on_task_and_project[chrome]` and `test_browser_edit_title_is_literal_on_task_and_project[chrome]` included;
  - no line reports `SKIPPED`, `XFAIL`, `XPASS` or `RERUN`;
  - the run prints exactly one release line for each of Chrome, Firefox and WebKit, in that order.

  One kind of run does not count against this rule: a run where WebKit's start press misses on every launch. On that run every `[webkit]` test ends as an error with the missed-press failure, and the run exits non-zero. NFDR § 9 records that failure as correct (*The WebKit leg rests on its build delivering a pointer press*). That failure belongs to QC-82, not to the load wait.
- **CP-871:** On the same Mac, the project card's `Test command:` exits 0 on the committed tree. The command runs the Ruff format check, the Ruff check, mypy, `pytest tests/` and `pytest tests/e2e/`.

---

## Examples

| Scenario | Expected behavior | Rule |
|---|---|---|
| `create_project` clicks Create, and the next step fills `#task-title` | The fill finds exactly one `#task-title`, on the project's page, in every leg and on every run | CP-851 |
| `click_to_load` on the link 'Projects', then a click on the link holding 'Alpha' | The click finds exactly one link holding 'Alpha', on the projects page | CP-851 |
| Chrome holds a document between the old page and the answer page, with no mark on it and fully loaded | The loading step does not return while that document is in the browser | CP-851, CP-857 |
| The old page is being torn down, its mark is gone, and it reports itself fully loaded | The loading step does not return | CP-851 |
| A loading step returns after a fixed 2-second sleep, or after `time.sleep` in a loop with no read of the browser | Not allowed: no step gains a sleep, and the page is told by what the browser reports | CP-852 |
| A press answered by a page at the same address as the old page | The step still waits for and accepts the answer page, and does not return on the old page | CP-852 |
| Create is pressed, and the tracker answers `303 See Other` with an empty body, then the project's page | The step returns once the project's page is in the browser and fully loaded, never on anything before it | CP-852 |
| `click_to_load` on Add, then `click_to_load` on 'Projects' | The second step waits for the projects page and never takes the task page for it | CP-853 |
| A press whose page never comes | After 15 seconds the step fails with `This step waited 15 seconds for a new page to replace this one and load completely. When the wait ended, that still wasn't true.` | CP-854 |
| The bound is raised to 30 seconds for loading steps only | Not allowed: the bound stays 15 seconds, the same for every wait | CP-854 |
| While Chrome replaces its document, asking about the document raises a `WebDriverException` | Counted as not yet. The step goes on waiting until the answer page is there or the bound passes | CP-854 |
| The fix waits longer, or checks something extra, only when the browser's name is Chrome | Not allowed: one rule in every leg | CP-855 |
| The fix lives in the Selenium adapter | Allowed. It reaches Chrome and Firefox alike, and the WebKit adapter answers the same port through Playwright | CP-855, CP-867 |
| `click_to_load` clicks by running `arguments[0].click()` in the page | Not allowed: QC-89's walk fails | CP-856 |
| `click_to_load` makes its click twice when the first page does not come | Not allowed: each loading step makes its press exactly once | CP-856 |
| The change folder's records say "probably a transient document" with no command or result | Not enough: the cause is named from recorded evidence | CP-857 |
| The evidence shows the `NotOnPage` at line 96 came from a `#task-title` that went stale on both tries | That is the reading the records give, and the cause is named from it | CP-857 |
| A unit test hands the Selenium adapter a checked mock driver whose script call answers as the cause's document does | The test fails at the base and passes on the changed tree, and counts as the proof | CP-858, CP-860 |
| A Chrome run of the layer under load shows the fault on one of four runs at the base, and on none of four runs on the changed tree | Counts as the proof, with the command, the load, both commits and each run's outcome recorded | CP-858 |
| The changed tree is run under load once, and passes | Not enough: at least four runs on the changed tree, none with the fault | CP-858 |
| The evidence shows the project's page, fully loaded, was sent by the tracker without `#task-title` | The fault is the tracker's. It is recorded as a finding, and no tracker code, test or wait is changed to hide it | CP-859 |
| A new unit test of `Session.document_replaced` uses the existing `FakeDriver` | Not allowed: a stand-in this change adds is a checked mock | CP-860 |
| A new unit test defines `class FakeExecuting:` in place of a WebDriver | Not allowed: no class of its own in its place | CP-860 |
| The change adds `from selenium.webdriver.remote.webdriver import WebDriver` to `tests/unit/test_e2e_drivers.py` | The import walk allows it there, still fails on `selenium` in any other module outside `tests/e2e/`, and has a planted case for each | CP-861 |
| The change adds no library import to a unit test | `tests/architecture/test_selenium_imports.py` stays as at the base | CP-861 |
| `git diff 991d23d7 -- tests/e2e/test_tasks.py tests/e2e/test_first_project.py tests/e2e/test_unreadable_data.py tests/e2e/test_start_command.py tests/e2e/test_smoke.py` | Prints nothing | CP-862 |
| `pytest tests/e2e/ --collect-only -q` after the change | The base's 50 ids, 16 per leg and 2 with no browser id | CP-862 |
| The fix edits `web/pages.py` to add a marker the harness waits for | Not allowed: the tracker's code does not change | CP-863 |
| The release line after the change | Reads as at the base, e.g. `Chrome release: 158.0.8127.36, 1 launch` | CP-864 |
| No container runtime answers at the socket | Chrome and Firefox fail with the base's words, naming the socket and `DOCKER_HOST` | CP-864 |
| A loading step catches `WaitedPastBound` and skips the test | Not allowed: QC-82's walk and CP-865 refuse it | CP-865 |
| `pytest-rerunfailures` is added to run the two Chrome cases again | Not allowed: no test is run again | CP-865 |
| A test asserts that `click_to_load` returns within 1 second | Not allowed: no test checks a speed | CP-866 |
| A unit test starts a CPU-burning process to reproduce the fault | Not allowed in the suite: a run under load is evidence recorded outside it | CP-866 |
| `DrivenBrowser` gains a parameter typed `selenium.webdriver.Remote` | Not allowed: no library type above the adapters | CP-867 |
| A new test module under `tests/unit/` has the docstring "Unit tests of the load wait." with no SRS identifier | Not allowed: QC-11's walk fails | CP-868 |
| The port's `document_replaced` is renamed | `test_e2e_pages.py`'s port tests change with it, and still assert that every port method raises `NotImplementedError` | CP-869 |
| `test_click_to_load_calls_mark_document_click_and_document_replaced_in_that_order_with_one_mark` after a design that asks the session a different question | May change. It still asserts one click, then a wait that returns only once the session reports the answer page | CP-869 |
| Three runs of `pytest tests/e2e/ -v -rs` one after another, after the change | Each exits 0 with 50 PASSED, no `SKIPPED`, `XFAIL`, `XPASS` or `RERUN` line, and three release lines in leg order | CP-870 |
| One of the three runs has WebKit's start press miss on every launch | That run's `[webkit]` tests error with the missed-press failure. This is QC-82's correct failure, not this change's | CP-870 |
| The card's `Test command:` on the owner's Mac after the change | Exits 0 | CP-871 |

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| The base's wait marks the document before the press and waits for the mark to be gone and the document fully loaded, through the port, in both adapters (CP-851, CP-852, CP-855, the request) | Read `tests/e2e/legs.py` lines 208 to 218 and 306 to 312, `tests/e2e/pages.py` lines 111 to 114, `tests/e2e/drivers.py` lines 184 to 191 and `tests/e2e/webkit.py` lines 211 to 218 | Base `991d23d7`: `click_to_load` and `press_to_load` call `_mark()`, the press, then `_wait_for_new_page(mark)`, which waits on `session.document_replaced(mark)`. `MARK_SCRIPT` is `window.__endToEndDocumentMark = arguments[0];`. `REPLACED_SCRIPT` returns `window.__endToEndDocumentMark !== arguments[0] && document.readyState === 'complete'`. The Selenium adapter returns `False` on any `WebDriverException`, and the WebKit adapter on any `PlaywrightError` |
| The Selenium adapter reports a count of 0 both when nothing matches and when the one match went stale on both tries (CP-857) | Read `tests/e2e/drivers.py` lines 237 to 252 | `_on_one` tries twice. On `StaleElementReferenceException` it sets `found = 0` and tries again. After the loop it raises `NotOnPage(target.describe(), found)`, so a match that went stale twice is reported as "the page has none" |
| The two failing steps are a fill of `#task-title` after `create_project` and a click on the link 'Alpha' after a load (CP-851, the request) | Read `tests/e2e/test_tasks.py` lines 27 to 30, 96 and 129 | `create_project` ends with `browser.click_to_load(role("button", "Create"))`. Line 96: `browser.fill(css("#task-title"), MARKUP)`. Line 129: `browser.click_to_load(role("link", "Alpha"))` |
| The tracker answers every form submission with a `303` and an empty body (CP-852) | Read `web/routes.py` lines 1325 to 1326 | `_redirect` returns `_respond(HTTPStatus.SEE_OTHER, b"", ("Location", ...))` |
| Every wait has one bound of 15 seconds, and a `NotOnPage` raised inside a wait counts as not yet (CP-854) | Read `tests/e2e/waiting.py` lines 17 and 33 to 50 | `WAIT_BOUND_SECONDS = 15`. `wait_until` catches `NotOnPage` and tries again until the deadline, then raises `WaitedPastBound(expected, WAIT_BOUND_SECONDS)` |
| A loading step whose page never comes fails in the base's words (CP-854, CP-869) | `uv run --locked pytest -p no:cacheprovider -q` in the change worktree's product root, over `tests/unit/test_e2e_legs.py::test_a_wait_that_never_holds_names_what_it_waited_for_in_the_change_texts_words` and the 13 other named tests and files of the next row | Base `991d23d7`: passed, inside the run of 189. Its `click_to_load` and `press_to_load` cases assert `This step waited 15 seconds for a new page to replace this one and load completely. When the wait ended, that still wasn't true.` (`tests/unit/test_e2e_legs.py` lines 760, 818 to 819 and 840 to 842) |
| What stays as it is holds at the base: the loading steps' order and marks, the port's methods, the release lines, the start press, a leg that cannot start, the collection, and the no-skip, pointer-press, import and timer walks (CP-856, CP-861, CP-862, CP-864 to CP-866, CP-869) | One run of `test_e2e_legs.py`'s four loading-step tests and its wait-words test, `test_e2e_pages.py`'s two port tests, `tests/integration/test_e2e_release_lines.py`, `test_e2e_start_press.py`, `test_e2e_without_runtime.py`, `test_e2e_webkit_absent.py`, `test_e2e_collection.py`, and `tests/architecture/test_e2e_no_skip.py`, `test_e2e_pointer_press.py`, `test_selenium_imports.py`, `test_harness_timers.py` | Base `991d23d7`: 189 passed |
| The harness's other unit and integration tests, the tracker-not-starting line and `open`, `go` and `reload` included, pass at the base (CP-864) | `uv run --locked pytest -p no:cacheprovider -q tests/unit/ tests/integration/ -k e2e`, same worktree | Base `991d23d7`: 399 passed, 3363 deselected |
| Every layer-6 walk passes at the base (CP-856, CP-861, CP-865, CP-866, CP-868) | `uv run --locked pytest -p no:cacheprovider -q tests/architecture/`, same worktree | Base `991d23d7`: 395 passed |
| The collection is 50 ids, 16 of them under `[chrome]` (CP-862) | `uv run --locked pytest -p no:cacheprovider tests/e2e/ --collect-only -q`, piped to `tail -1` and to `grep -c '\[chrome\]'` | Base `991d23d7`: `50 tests collected`; 16 |
| `open` and `reload` wait through the library's own page load, bounded by the one bound (CP-864, Out of Scope) | Read `tests/e2e/drivers.py` lines 95 to 102, 119 to 120 and 199 to 203 | `set_page_load_timeout(WAIT_BOUND_SECONDS)`. `open` and `reload` go through `_load`, which turns a `TimeoutException` into `WaitedPastBound` |
| Both adapters click with their library's own pointer click (CP-856) | Read `tests/e2e/drivers.py` lines 181 to 182 and `tests/e2e/webkit.py` lines 208 to 209 | `self._on_one(target, lambda element: element.click())` and `self._acting(target, lambda locator: locator.click())` |
| At the base the import walk allows neither adapter's unit tests to import its library, and those tests use hand-written stand-ins (CP-860, CP-861, Out of Scope) | Read `tests/architecture/test_selenium_imports.py` lines 1 to 11, 98 and 103, and `tests/unit/test_e2e_drivers.py` lines 1 to 12; `grep -n '^class '` over both adapters' unit-test modules | `selenium` "is allowed in `tests/e2e/` alone"; `playwright` "is allowed in `tests/e2e/` and `.behave/`". `test_e2e_drivers.py` says "no checked mock can be built from its driver class here". Classes: `FakeElement` (line 22) and `FakeDriver` (line 32) in `test_e2e_drivers.py`; `FakeLocator`, `FakePage`, `FakeBrowser`, `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint` (lines 43 to 175) in `test_e2e_webkit.py` |
| QC-11's walk refuses a `CP-` identifier in a test module (CP-868) | Read `tests/architecture/test_trace.py` lines 60 and 463 | `OTHER_UNITS_FORMS` matches `CP-\d+`, and a case asserts `stale_pointers("Rule CP-12 of tracker17's change spec.", RECORDS) == ["CP-12"]` |
| The highest rule number in the project's record is CP-850 (Locked Answers Gap 1) | `grep -rhoE 'CP-[0-9]+'` over `system/projects/tracker18/` and the product folder | CP-850, in the sealed `2026-11-23_webkit-start-press-and-date-field` spec |

That the two Chrome cases fail on one run in four at the base is the request's measurement, on commit `c8a752db` on 2026-11-24. This spec did not rerun it. CP-858 makes the change reproduce it.

No rule pins output that renders a language-level fact. Every output a rule fixes is one the harness chooses: a wait's failure words, the release lines, the test outcomes and the collected ids. So there is no language-rendering row. No line of the Python, JavaScript or Shell packet fixes how any of them is rendered.

---

## Out of Scope

- The page-requests test and the network-off run of SRS AC-2: the seed's `network-off-run` station. QC-76's rule that no test fetches anything still binds this change, as CP-868 states.
- The README's setup text: the seed's `setup-text` station.
- The tests for the new surface, which belong to the seeds that build it.
- How `open`, `go` and `reload` wait for their page. They wait through the library's own page load, bounded by the one bound (Verified Claims), and the request names only the two loading steps. They stay as at the base (CP-864).
- Replacing the hand-written stand-ins the base's adapter unit tests already use (`FakeElement` and `FakeDriver`; `FakeLocator`, `FakePage`, `FakeBrowser`, `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint`) with checked mocks. Also out: the layer-6 walk QC-90 asks for, which fails on a class in an adapter's unit tests that stands in for a library object. NFDR QC-90 says the harness does not meet it yet and that the walk does not exist yet (`tests/unit/test_e2e_drivers.py` lines 22 and 32; `tests/unit/test_e2e_webkit.py` lines 43 to 175). The unit tests this change leaves as they are keep their stand-ins, and the request does not ask to change them. QC-90 still binds every stand-in this change adds or alters, and `development-design` still reviews any change to either module in that walk's place (CP-860, CP-861). This is parked in `deferred_decisions.md` as a record gap.
- WebKit's missed start press. QC-82 and the sealed `2026-11-23_webkit-start-press-and-date-field` unit handle it. A run where it misses on every launch is QC-82's correct failure (CP-870).
- Moving the `selenium` or `playwright` pin, or the images. The request rules out changing `images/`. If evidence shows that a pin move removes the cause, that is a finding for the PM, and CP-868's QC-39 walk binds any test dependency the change adds.
- How the harness tells that the answer page is in the browser, where the proof's test sits, and how a run under load is made. The records fix none of these. They are development-design's, within CP-851 to CP-858.

---

## Locked Answers (the divergence record — self-review 2026-11-24)

- **Gap 1 — the rule numbers start at CP-851 (b):** this spec's rules are CP-851 to CP-871. *Why:* the highest number in the project's record is CP-850, in the sealed `2026-11-23_webkit-start-press-and-date-field` spec (Verified Claims), and the series goes on from it.
- **Gap 2 — "the page the press loads" stated as the answer page (b):** CP-851 defines the page the step waits for as the page the tracker sent in answer to the press, fully loaded. It rules out the old page, the old page being torn down, and any document between the two. *Why:* the request asks the steps to "wait until the page the press loads is the one in the browser", and names two candidate documents that are neither. Defining the page by what the next step can read gives a test something to check: the answer page's elements are found and the old page's are not. That holds whatever the cause turns out to be.
- **Gap 3 — the same address and the redirect (b):** CP-852 has the step tell an answer page at the old page's address apart from the old page, and wait past whatever comes before a redirect's page. *Why:* the request leaves both open. Every form submission is answered with a `303` (Verified Claims), and both failing cases follow a submission or a link, so a fix that only works when the address changes, or that accepts what comes before the redirect's page, could pass the two cases and still fail elsewhere. Covering both is the conservative choice, and it can be undone.
- **Gap 4 — the bound and the words stay (b):** CP-854 keeps the bound at 15 seconds and keeps `WaitedPastBound`'s words for a page that never comes. *Why:* the request says "the wait bound stays as it is" and does not mention the words. CONTENT governs only the three line forms UX-S12 names, not a step's failure words, so no record fixes them. They are asserted word for word at the base (Verified Claims), and keeping them is the conservative choice.
- **Gap 5 — an error while the document is replaced means "not yet" (b):** CP-854 keeps the base's rule that an error the browser reports while it replaces its document does not fail the step before the bound. *Why:* the request names this rule as the adapter's today, and does not say it is the cause. Failing early on such an error would turn a load that succeeds into a failure. If the evidence shows the cause lies in this rule, CP-851 still decides what the step must return on.
- **Gap 6 — the proof's counts (b):** CP-858 (b) needs the fault at the base on at least one run, and on none of at least four runs on the changed tree, made the same way. *Why:* the request allows a run under load as the proof and gives no counts. The fault showed in one of four runs on 2026-11-24, so a single clean run after the change would show nothing. Four matches the count in which it was seen. The number can be raised, and a test under (a) needs no count.
- **Gap 7 — the proof covers both cases (b):** CP-858 has the proof cover both failing cases, or say why one cause accounts for both. *Why:* the request names two cases, one after a form submission answered by a redirect and one after a plain link. A cause shown for one need not be the cause of the other.
- **Gap 8 — "the page held no …" is a reading, not a fact (b):** CP-857 has the evidence settle what the base's `NotOnPage` meant. *Why:* the request reads the two failures as "the page held no `#task-title`" and "the page held no such link". At the base the Selenium adapter reports "none" also when the one match went stale on both tries (Verified Claims). That reading would point to the document changing after the wait returned, not to a page that lacked the element. The spec does not choose between the two. It makes the change's evidence choose, so the design does not start from an unchecked premise.
- **Gap 9 — a fault in the tracker is surfaced (b):** CP-859 covers the case where the evidence shows the tracker sent a page without the elements. *Why:* the request assumes the harness is at fault, and keeps the tracker's code out. The station's guardrail says a carried test that fails because the tracker is wrong is surfaced, not fixed here. Stating it in advance stops a wait from being bent to hide a tracker fault.
- **Gap 10 — the test modules unchanged byte for byte, and the collection at 50 (b):** CP-862 keeps every module under `tests/e2e/test_*.py` as at the base, and the collection at its 50 ids. *Why:* the request keeps what the tests assert and puts the fix in the two loading steps, so no test module needs to change. The station's bar 1 compares the carried files' test names with tracker17's, and bar 3 counts the ids per leg. A new end-to-end test would be a test beyond tracker17's set, so the proof's test (CP-858 (a)) sits outside `tests/e2e/`.
- **Gap 11 — the suite gains no test that loads the machine (b):** CP-866 keeps a run under load out of the suite. *Why:* such a test would pass or fail with how busy the machine is that day, which QC-48 keeps out of the suite for the timed run, and the request offers the run under load as evidence, not as a test.
- **Gap 12 — the records' checks over the changed tree (e):** CP-856, CP-865, CP-866, CP-867 and CP-868 state the checks of NFDR QC-89, QC-82, QC-48, QC-74, QC-76, QC-86, QC-88, QC-72, QC-11 and QC-39, each citing its record. *Why:* each record requires its check of every file the change adds or alters under `tests/e2e/` or `tests/`, or of every test dependency. The request names QC-82 and QC-89 and is silent on the rest. All of them run in the same `Test command:` or the same `development-design` review, and would fail the change just as surely.
- **Gap 13 — QC-90 for the stand-ins this change adds (e):** CP-860 and CP-861 state NFDR QC-90 for every unit test the change adds or alters that stands in for a Selenium or Playwright object, and the import walk QC-90 describes wherever such a test imports its library. *Why:* the request is silent on QC-90, which NFDR version 29 added on 2026-11-24. The request offers "a test that holds the adapter" as a proof. That is a unit test of an adapter, which is QC-90's subject, so QC-90 binds it even though the harness meets QC-90 nowhere yet. The stand-ins this change leaves as they are bind nothing this change adds or alters, and are handed on (Out of Scope). The import walk changes only with an import that needs it, because at the base nothing needs it.
- **Gap 14 — the tests of the loading steps may change (f):** CP-869 names `test_e2e_legs.py`'s loading-step tests and `test_e2e_pages.py`'s port tests as free to change with the design, with what each keeps asserting. *Why:* those tests assert the base's way of telling the pages apart: a mark, then the press, then asking whether the mark is gone (Verified Claims). If the cause lies in that way, the fix may change the question the step asks the session. What the tests protect — one press, a wait that returns only on the answer page, a separate page per step, and the failure when nothing comes — stays asserted.
- **Gap 15 — what stays as it is was run, not assumed (g, checked; nothing restated):** every behaviour CP-854, CP-856, CP-861, CP-862 and CP-864 to CP-866 keep was run at the base `991d23d7` (Verified Claims), and each held. So no rule is restated as what the base does.
- **Gap 16 — `errors.py` among the tracker's files left alone (b):** CP-863 adds `errors.py` to the request's list of the tracker's own code. *Why:* it holds the product's single base error, from which the harness's failures derive, and the card's mypy line names it with the other four. Leaving it free to change would let a harness need reach into the tracker.

---

**Records read:** `products/tracker18/docs/fdr.md` (version 6, Settled; its header), `SRS.md` (version 5, Settled; its header), `nfdr.md` (version 29, Settled; its header, the carry rule, §§ 1.4, 2's QC-76 and QC-86, 5's QC-48, 7's QC-82, 9 and 10), `SDD.md` (version 9, Settled; § 4 TS-1, searched for the load wait), `CONTENT.md` (version 6, Settled; § Scope, searched for a step's wait words), and under `adr/` the index and ADR-0009 (Accepted; searched for the load wait). No companion is on disk beside any of them. The station `system/projects/tracker18/journey/shukuba/2026-11-22_carried-e2e-through-browsers.md`. The sealed unit `2026-11-23_webkit-start-press-and-date-field`: its `change_spec.md`.
