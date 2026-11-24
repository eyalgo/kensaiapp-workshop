# Change Design — every leg checks its pointer press at the start, WebKit's emptied date field submits, and `test_tasks.py` names QC-36

**Date:** 2026-11-24
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** yes — the end-to-end run's release line for each browser that started, which now ends with its number of launches; the line for a browser whose pointer press missed on every launch; and the number of launches added to a browser's failure line when a launch fails after an earlier launch's press missed
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build runs across eight harness modules and three test layers, and the port, the release lines and the failures must land before the start module and the legs that use them, with one pair that has no green point between them.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened; Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened

---

## 1. Change Summary

Every end-to-end leg now starts in two steps: its library launches the browser, and the harness then makes one pointer press on a bare page and checks that the page's one button received it (CP-827 to CP-829). A launch whose press misses is closed, and the leg launches again, up to one fixed limit, `LAUNCH_LIMIT = 5`, the same for every leg (CP-830). A leg that starts records its release with the number of launches it took, and its release line ends with that count (CP-831). A leg whose press misses on every launch fails at its start with a new failure that names the missed press, the count, the release and the step that clears it (CP-832). A failure the base already names keeps its words, and gains the count only when it comes after a missed launch (CP-833). The start press lives in one new harness module, `tests/e2e/starting.py`, which both kinds of leg call from `tests/e2e/legs.py`. It goes through the port's one click act, and two new port acts write the bare page and read whether its button was pressed. Both adapters implement those two acts with the scripts `tests/e2e/pages.py` holds. The WebKit adapter's `fill` now runs the same fill script the Selenium adapter runs, so an emptied date field stays valid and its form submits (CP-839, CP-840). Two layer-6 walks change: the no-skip walk also refuses a rerun (CP-835), and a new walk holds every click to a library pointer press (CP-838). `tests/e2e/test_tasks.py` changes in three docstrings only (CP-841, CP-842). The tracker's own code is not touched (CP-843). Paths below are relative to the product root, `products/tracker18/`.

---

## 2. Blast Radius

The parts table, `docs/SDD.md` § 3, places the tracker's code. Every piece of logic this change adds is end-to-end harness or test code under `tests/`, which no part's `Owns` covers. The root unit's frame places `tests/` (§ 3, *The units*), and NFDR QC-74 and SDD § 4 TS-1 place the harness under `tests/e2e/` behind its one port. So the table lists the six parts as unchanged and the harness and test modules by file (Architect Review Notes, kind (e)).

| Module | Status | What changes |
|---|---|---|
| `domain/`, `application/`, `persistence/`, `web/` (and `web/surface/`), `main.py`, `errors.py` | Unchanged | — (CP-843) |
| `images/` | Unchanged | — (CP-843) |
| `tests/e2e/pages.py` (the port) | Modified | `BrowserSession` gains two acts, `hold_bare_page` and `start_press_reached`. The module gains the bare page's two script bodies, `BARE_PAGE_SCRIPT` and `START_PRESS_SCRIPT`, and the start press's target, `START_BUTTON`. |
| `tests/e2e/releases.py` | Modified | `ReleaseLines.record` takes the number of launches. Each line ends with it, after the version and after WebKit's bracket. New `launch_count` gives the count's words, which both the release line and the failures use. Module docstring: the line's shape. |
| `tests/e2e/failures.py` | Modified | New `StartPressMissed(LegDidNotStart)`: every launch missed. New `LaunchFailedAfterMiss(LegDidNotStart)`: a named failure after a missed launch, with the base's words kept whole and the count added. Words come from `change_text.md`. |
| `tests/e2e/starting.py` | **New** | The start press and the relaunch: `LAUNCH_LIMIT`, the value `Started`, and `start_pressed`, which launches until a press reaches the button or the limit is reached. |
| `tests/e2e/legs.py` | Modified | `drive_in_container` and `drive_webkit` start their browser through `start_pressed`, and `_driving` records the release with its count. Their signatures are unchanged. A container leg's launch is one WebDriver session in the leg's one container. A WebKit launch is one `WebKit.start()`. Module docstring: the start press. |
| `tests/e2e/drivers.py` (Selenium adapter) | Modified | `Session` implements `hold_bare_page` and `start_press_reached` by running the two shared scripts. `click` and `fill` are unchanged. |
| `tests/e2e/webkit.py` (WebKit adapter) | Modified | `WebKitSession` implements the two acts with the shared scripts. `fill` runs the shared `FILL_SCRIPT` on the one match in place of the library's `fill`. `click` is unchanged. |
| `tests/e2e/conftest.py` | Unchanged | It already hands each leg the clock, the drivers and the WebKit adapter, and `start_pressed` needs nothing more. |
| `tests/e2e/test_tasks.py` | Modified (docstrings only) | Lines 5, 94 and 117 name NFDR QC-36 in place of NFR-4 and NFR-5. Nothing outside the three docstrings changes (CP-841, CP-842). |
| `tests/e2e/test_first_project.py`, `test_smoke.py`, `test_start_command.py`, `test_unreadable_data.py` | Unchanged | — (CP-842) |
| `tests/architecture/test_e2e_no_skip.py` | Modified | The walk also refuses the six rerun kinds of CP-835, each with a planted case. Module docstring: the rerun rule. |
| `tests/architecture/test_e2e_pointer_press.py` | **New** | NFDR QC-89's walk of `tests/e2e/` (CP-838). |
| `tests/architecture/test_e2e_walk_reader.py` | Modified (docstring only) | Its docstring counts and names the walks that share the reader. QC-89's walk joins them. |
| `tests/unit/test_e2e_pages.py`, `test_e2e_releases.py`, `test_e2e_failures.py`, `test_e2e_legs.py`, `test_e2e_webkit.py` | Modified | § 5. |
| `tests/unit/test_e2e_starting.py`, `tests/unit/test_e2e_drivers.py` | **New** | § 5. |
| `tests/integration/test_e2e_release_lines.py` | Modified | § 5 (CP-848). |
| `tests/integration/test_e2e_start_press.py` | **New** | § 5, the harness test QC-82's *verified by* names (CP-836). |
| `tests/integration/test_e2e_without_runtime.py`, `test_e2e_webkit_absent.py`, `test_e2e_collection.py` | Unchanged | They pass as they stand (CP-846, CP-848). |
| `pyproject.toml`, `uv.lock` | Unchanged | No dependency is added (CP-834, CP-847). |

**Transitive check.** `pages.py`'s port grows by two acts and loses nothing, so every module that imports it keeps working. The adapters are the only implementers, and both implement the two acts. `ReleaseLines.record` gains a required parameter. Its callers are `legs._driving` and the tests that call it, and all of them are in the table. No module outside `tests/` imports any harness module, and NFDR § 1.2's import walks are untouched.

---

## 3. Sub-jobs

The modules are the harness and test files above, one sub-job each.

### Sub-job A — `tests/e2e/pages.py`
**Scope:** The port's two new acts and the bare page's scripts and target.
**Exposes:**
- `BrowserSession.hold_bare_page(self) -> None`: makes the document the browser holds now into the bare page. That page holds one button, the start press's target, and no word. The act opens no address and fetches nothing. Any earlier record of a press is cleared. The base body raises `NotImplementedError`, as every port act does.
- `BrowserSession.start_press_reached(self) -> bool`: `True` once the bare page's button itself has received a trusted pointer press (CP-828). `False` before that, and on any page that is not the bare page. The base body raises `NotImplementedError`.
- `BARE_PAGE_SCRIPT: str` and `START_PRESS_SCRIPT: str`: script bodies that take no element argument, in the form the module's other page scripts take (`MARK_SCRIPT`, `REPLACED_SCRIPT`).
- `START_BUTTON: Target`: a CSS target of the bare page's button, built with `targets.css`.
**Depends on:** none

### Sub-job B — `tests/e2e/releases.py`
**Scope:** The count on the release line.
**Exposes:**
- `launch_count(launches: int) -> str`: the number written as a count and its noun, in `change_text.md`'s words (CONTENT § Message patterns, *The release line*), for example `1 launch` and `2 launches`.
- `ReleaseLines.record(self, browser: str, version: str, launches: int) -> None`: keeps the browser's first record, the version and the count together. A later record for the same browser changes nothing.
- `ReleaseLines.lines() -> list[str]`: as at the base, each line now `"{browser} release: {version}, {launch_count(launches)}"`, so the count sits after WebKit's bracket and never inside it. `LINE_SHAPE` carries that shape.
- `release_with_library`, `RELEASE_LINES_KEY`, the fixture and the summary hook are unchanged.
**Depends on:** none

### Sub-job C — `tests/e2e/failures.py`
**Scope:** The two new failures.
**Exposes:**
- `StartPressMissed(LegDidNotStart)`, built as `StartPressMissed(browser: str, launches: int, release: str)` and keeping each as an attribute. Its message is the line for a browser that did not start (CP-832), in `change_text.md`'s words. It names the browser, and the cause: the pointer press missed the page on every launch the run made. It gives `launch_count(launches)`, and `release`, which for WebKit already reads `<version> (playwright <release>)`. It names the one step that clears the cause: a new end-to-end run, with its command written as the reader types it.
- `LaunchFailedAfterMiss(LegDidNotStart)`, built as `LaunchFailedAfterMiss(error: LegDidNotStart, launches: int)` and keeping both as attributes. Its message is `str(error)` whole and unchanged, followed by `launch_count(launches)` in `change_text.md`'s words for this case (CP-833).
**Depends on:** Sub-job B (`launch_count`)

### Sub-job D — `tests/e2e/drivers.py`
**Scope:** The Selenium session's two new acts.
**Exposes:** `Session.hold_bare_page` and `Session.start_press_reached`, which keep A's contract. `Session`'s constructor, `click` and `fill` are unchanged.
**Depends on:** Sub-job A (the two acts, the two scripts)

### Sub-job E — `tests/e2e/webkit.py`
**Scope:** The WebKit session's two new acts, and its `fill`.
**Exposes:** `WebKitSession.hold_bare_page` and `WebKitSession.start_press_reached`, which keep A's contract. `WebKitSession.fill(target, value)` keeps the port's contract: the one field holds exactly the value, the empty value included. It now does this by running `FILL_SCRIPT` on the one match, as the Selenium session does (CP-839, CP-840). `click` is unchanged.
**Depends on:** Sub-job A (the two acts, the two scripts)

### Sub-job F — `tests/e2e/starting.py` (new)
**Scope:** Launching a leg's browser until its start press reaches the button.
**Exposes:**
- `LAUNCH_LIMIT: int = 5`: the one fixed number of launches, for every leg, run and machine (CP-830).
- `@dataclass(frozen=True) class Started` with `session: BrowserSession` and `launches: int`.
- `start_pressed(launch: Callable[[], BrowserSession], *, browser: str, clock: Clock) -> Started`. Its contract, for each launch `n` from 1 to `LAUNCH_LIMIT`:
  1. `launch()` makes the session. A `LegDidNotStart` it raises propagates as the same object when no launch has missed yet, which is `n == 1` (CP-833, word for word with no count). When `n > 1` it is raised as `LaunchFailedAfterMiss(error, n)`, chained from the error.
  2. The start press runs on that session in this order: `hold_bare_page()`; `click(START_BUTTON)`, the port's one click act (CP-837); then `wait_until(session.start_press_reached, …, clock=clock)`, under the one bound. A `WaitedPastBound` from the click or from the wait is a miss (CP-828), not an error.
  3. When the press reaches the button, the result is `Started(session, n)`. The session stays open for the leg.
  4. On a miss, the session's `release()` is read and kept, and the session is closed before the next launch begins (CP-830).
  5. Any other error raised by the start press closes the session and propagates unchanged.
  After `LAUNCH_LIMIT` misses it raises `StartPressMissed(browser, LAUNCH_LIMIT, <the last release read>)`. Every session a missed launch made is closed by then. `browser` names the leg in a failure and nothing else: no wait, step or limit depends on it (CP-844).
**Depends on:** Sub-job A (`START_BUTTON`, the two acts), Sub-job C (the two failures)

### Sub-job G — `tests/e2e/legs.py`
**Scope:** Both legs start through `start_pressed`, and the release is recorded with its count.
**Exposes:** `drive_in_container` and `drive_webkit` keep their signatures. `_driving` takes the `Started` value in place of the bare session, records `releases.record(leg.name, session.release(), started.launches)` once its session is up, yields the `DrivenBrowser`, and closes the session however the body ends.
- Container leg: the socket read, the ping, the image lookup, the way across and the container come first, once for the leg, as at the base. Then `start_pressed(launch=<a call of drivers.remote with the container's driver address and the way across's port>, browser=leg.name, clock=clock)`. A failure before the first launch therefore carries no count. A relaunch reaches neither the runtime nor the image, and the container is removed however the leg ends (CP-830, CP-833, CP-847's QC-88).
- WebKit leg: `start_pressed(launch=webkit.start, browser=WEBKIT_BROWSER, clock=clock)`.
**Depends on:** Sub-job B (`record` with the count), Sub-job F (`start_pressed`, `Started`)

### Sub-job H — `tests/architecture/test_e2e_no_skip.py`
**Scope:** The no-skip walk also refuses the six rerun kinds of CP-835, each one reported with its file and line, beside what it already refuses.
**Exposes:** `findings(modules)` keeps its signature, and its findings now include the rerun kinds.
**Depends on:** none

### Sub-job I — `tests/architecture/test_e2e_pointer_press.py` (new)
**Scope:** NFDR QC-89's walk of `tests/e2e/` through the shared reader (`end_to_end_walk_of`). It fails, naming the file and line, on each of CP-838's four kinds. It fails on a folder that holds no module. It passes on the committed tree.
**Exposes:** a module-level `findings(modules: list[Module]) -> list[str]`, in the shape of the other walks.
**Depends on:** none for its own cases. Passing on the committed tree depends on what A and E write. The walk refuses neither `addEventListener('click', …)` nor an `input`/`change` dispatch, so A's and E's scripts must hold neither `.click(` nor a dispatch of a pointer, mouse or click event (§ 4).

### Sub-job J — `tests/e2e/test_tasks.py`
**Scope:** The three docstrings, and nothing else (CP-841, CP-842).
**Exposes:** nothing.
**Depends on:** none

### Sub-job K — `tests/architecture/test_e2e_walk_reader.py`
**Scope:** The module docstring names QC-89 among the walks that share the reader, and its count of them matches.
**Exposes:** nothing.
**Depends on:** none

**Build sequence:**
```
Parallel start: A, B, H, I, J, K
After A: D, E                [parallel]
After B: C
After A + C: F
After B + F: G
```

**Atomic-landing edge:** B + G — no green point between them: once `ReleaseLines.record` requires the count, `legs._driving`'s call without it fails every leg test that records a release, and `_driving` cannot pass a count to a `record` that does not take one.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `pages.py`, the bare page | Build the page with DOM calls on the document the session already holds, which is `about:blank` or `data:,` for a new session. No address is opened, nothing is fetched, and no markup is parsed from a string. Make `document.body` when the document has none. The button has `type="button"`, the id `START_BUTTON` selects, no text, and a fixed box of its own set through its `style`, so the press has an area to land on. The press is recorded on `window` under a property named like `MARK_PROPERTY`. The listener sits on the button itself, for `click`, and records only when `event.isTrusted` and `event.target` is the button. The script clears any earlier record when it writes the page. `START_PRESS_SCRIPT` returns that property `=== true`. Neither script may contain `.click(` or a dispatch of any event, so that Sub-job I's walk passes over them. |
| A — `pages.py`, the two acts | None |
| B — `releases.py` | None |
| C — `failures.py` | None |
| D — `drivers.py` | None. Each act is one `execute_script` of its script, as `mark_document` and `document_replaced` are. |
| E — `webkit.py`, the two acts | Each act is one `page.evaluate` of its script wrapped in `_PAGE_FUNCTION`, as `mark_document` is. |
| E — `webkit.py`, `fill` | Run `FILL_SCRIPT` through `_evaluated(target, FILL_SCRIPT, value)`, the element-and-value wrapper the other element scripts use. It sets the value through the element's own `value` setter and dispatches only `input` and `change`, so the date field is left valid where Playwright's `fill` left it invalid in WebKit (CP-839, the measured cause). The script runs for every fill, not only an empty date field, so WebKit takes the step Chrome and Firefox take, with no branch on the field or the value (CP-844). |
| F — `starting.py` | One loop over `range(1, LAUNCH_LIMIT + 1)`, with a `missed` flag set after the first miss to decide whether a `LegDidNotStart` from `launch()` gains the count. Close a session the press did not start with a `started` flag and a `finally`, as `WebKit.start` closes a failed launch, so no broad `except` is written. Catch `WaitedPastBound` alone as the miss, and `LegDidNotStart` alone at `launch()`. |
| G — `legs.py` | None |
| H — `test_e2e_no_skip.py` | Each kind is read from the syntax tree, never from a run. (1) A `flaky` attribute or name, the shape `SKIPPING_NAMES` already reads. (2) `repeat` only as an attribute of a `mark`, such as `pytest.mark.repeat` or `mark.repeat`, so `itertools.repeat` is no finding. (3) An assignment to `pytest_plugins` whose string elements name either plugin. (4) A `"-p"` string followed, in the same list, tuple or call arguments, by a string naming either plugin, and a single `"-p<name>"` or `"-p <name>"` string. (5) A string that starts with `--reruns`. (6) A string that starts with `--count`. A plugin is named by its distribution, import or entry-point name: `pytest-rerunfailures`, `pytest_rerunfailures` and `rerunfailures`, and `pytest-repeat`, `pytest_repeat` and `repeat`. |
| I — `test_e2e_pointer_press.py` | (1) Any call whose function is an attribute named `dispatch_event`. (2) Any call with the keyword `force` bound to the constant `True`. This is stricter than on a click alone, and the committed tree holds no such keyword: its `?force=true` sits in a string. (3) In every class whose bases name `BrowserSession`, the method `click` may call only the adapter's one-match helper (`self._on_one` or `self._acting`) and a `.click()` taking no arguments and no keywords. Every other call inside it is a finding. (4) Every string a module holds is read as a script. Fold `+` of string constants and the constant parts of an f-string, so that a script split across literals is read whole. A finding is `.click(`, or a `dispatchEvent(` whose event is built by `MouseEvent`, `PointerEvent`, `WheelEvent` or `DragEvent`, or by `Event` or `CustomEvent` with a type of the pointer, mouse or click families: a name starting with `pointer` or `mouse`, or `click`, `dblclick`, `auxclick` or `contextmenu`. Also refuse `initMouseEvent` and `createEvent` of a mouse kind. `input`, `change`, `focus` and keyboard events are no finding. |
| J — `test_tasks.py` | None |
| K — `test_e2e_walk_reader.py` | None |

---

## 5. Test Additions

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `tests/unit/test_e2e_pages.py` | 1 — Unit | none | **Modify:** the test that the port's steps raise `NotImplementedError` covers `hold_bare_page` and `start_press_reached`. **New:** `START_BUTTON` is a CSS target. `BARE_PAGE_SCRIPT` names no address (no `http`, `src` or `href`), no `.click(` and no `dispatchEvent`. `START_PRESS_SCRIPT` reads a strict `=== true`. |
| B | `tests/unit/test_e2e_releases.py` | 1 — Unit | none | **Modify** lines 21 to 23, 31 and 45 to expect each line with its count (CP-848). The clauses they keep are leg order, the first record kept, an unrecorded browser getting no line, and another browser after the three. **New:** `launch_count(1)` and `launch_count(2)` give `change_text.md`'s singular and plural forms. WebKit's count stands after its bracket and never inside it. A second record keeps the first count as well as the first version. No line holds "retried", "again", "flaky" or "unreliable". |
| C | `tests/unit/test_e2e_failures.py` | 1 — Unit | none | **New:** `StartPressMissed` names the browser, the missed press, `launch_count(launches)`, the release, which for WebKit includes `(playwright 1.65.2)`, and the step that clears it. It keeps its three fields. `LaunchFailedAfterMiss`'s message starts with the wrapped failure's message, unchanged, and holds `launch_count(launches)`. **Modify:** the parametrized test that every harness failure is a `LegDidNotStart` and an `AppError` takes both new failures. |
| D | `tests/unit/test_e2e_drivers.py` (new) | 1 — Unit | a checked mock of a WebDriver driver, handed to `Session` | `hold_bare_page` runs `BARE_PAGE_SCRIPT` and `start_press_reached` runs `START_PRESS_SCRIPT` through `execute_script`, and the second answers the script's value as a `bool`. `click` calls the element's `click()` with no argument (QC-89 kept). |
| E | `tests/unit/test_e2e_webkit.py` | 1 — Unit | checked mocks of the page and the locator, as the file already hands them | **New:** `fill` evaluates `FILL_SCRIPT` on the one match with the value, the empty value included, and never calls the locator's `fill` or `click`. The two acts evaluate their scripts in the page. `click` calls the locator's `click()` with no arguments. |
| F | `tests/unit/test_e2e_starting.py` (new) | 1 — Unit | a checked mock of `BrowserSession` per launch, handed out by the `launch` callable; a checked mock of `Clock` whose readings step past the bound | **New**, one test each. (1) A press that reaches on the first launch gives `Started(session, 1)`, makes one launch, calls `hold_bare_page`, then `click(START_BUTTON)`, then `start_press_reached`, in that order, never calls `press`, `open` or `go`, and leaves the session open. (2) A miss, then a reach, gives `launches == 2`, and the first session is closed before the second launch is made. (3) A miss on every launch raises `StartPressMissed` with `LAUNCH_LIMIT` launches and the last release, after exactly `LAUNCH_LIMIT` launches, every session closed. (4) A `WaitedPastBound` from `click` is a miss. (5) A `LegDidNotStart` from the first launch propagates as the same object, with no count. (6) A `BrowserDidNotStart` from a launch after a miss raises `LaunchFailedAfterMiss` carrying it and `launches == 2`, and the earlier session is closed. (7) An error from `hold_bare_page` closes that session and propagates unchanged. (8) `LAUNCH_LIMIT` is an `int` of at least 1. (9) `browser` reaches only the failure: two calls that differ only in `browser` make the same launches, presses and waits. |
| G | `tests/unit/test_e2e_legs.py` | 1 — Unit | checked mocks of `Engine`, `Drivers`, `WebKit`, `BrowserSession`, `Clock` and the way across, as the file hands them now | **Modify:** session mocks report the start press reached, and the clock mock gives readings `wait_until` can add the bound to. `test_the_release_is_recorded_once_before_the_yield_and_not_at_all_when_the_start_fails` asserts the record carries the count (CP-848). It still asserts the record is made once, after the start, and not at all when the start fails. **New:** a container leg whose first press misses asks `drivers.remote` again in the same container. The image is listed, and the container created, once. The engine gets no request between the launches. The container is removed when every launch misses. The release is recorded with `launches == 2`. A WebKit leg whose first press misses calls `webkit.start` again and closes the first session. A `NoRuntime` from the ping and an `ImageNotBuilt` propagate unchanged, with no launch made (the existing tests, kept). |
| B, F, G | `tests/integration/test_e2e_release_lines.py` | 2 — Integration | none; the release plugin in a `pytester` run in this process, as now | **Modify** lines 32, 46, 59, 71 and 97 to 100: each planted `record` passes a count, and each expected line ends with it (CP-848). Line 102's check that WebKit's line ends with its bracket becomes a check that the bracket comes before the count. Lines 65 and 79 keep their checks. |
| C, F, G | `tests/integration/test_e2e_start_press.py` (new) | 2 — Integration | in the planted conftest: a checked-mock WebKit adapter whose `start` hands out checked-mock sessions with their presses scripted, and a checked-mock `Clock`; `drive_webkit` and `ReleaseLines` are the real ones, with `-p tests.e2e.releases` loaded | `pytester` runs of a planted session `browser` fixture that calls the real `drive_webkit`, and two planted tests that use it, one of them clicking. **(1)** Every launch misses: the outcomes are errors only, one per test, with no `passed`, `skipped` or `failed` result. Each error report names the missed press, `launch_count(LAUNCH_LIMIT)` and `27.2 (playwright 1.65.2)`. No `WebKit release:` line is printed. This case fails on a harness that skips, passes, fails without naming the fault, or leaves the count off the failure line. **(2)** A miss, then a reach: `WebKit release: 27.2 (playwright 1.65.2), 2 launches`, read from the release line. **(3)** A reach on the first launch: the line ends with `launch_count(1)`. **(4)** The first `start` raises `WebKitNotInstalled`: its report holds the base's words, and no count. **(5)** The first `start` raises `BrowserDidNotStart`: its report holds the base's words and the library's message, and no count. **(6)** A miss, then a `start` that raises `BrowserDidNotStart`: the report holds the base's words, the library's message and `launch_count(2)`. **(7)** Under `-v`, each collected id is reported once, with one outcome, on a run where a launch missed. The count is read only from the release line and the failure line (CP-836). |
| H | `tests/architecture/test_e2e_no_skip.py` | 6 — Architecture | none; planted copies under `tmp_path` | **New**, one planted case per kind (CP-835): a `flaky` marker on a test, a class and a module (`pytestmark`); a `repeat` marker the same three ways; `pytest_plugins = ["pytest_rerunfailures"]` and one naming pytest-repeat; a `"-p", "rerunfailures"` argument list and a `"-p repeat"` string; a `"--reruns=2"` argument; a `"--count", "3"` argument. One case shows that `itertools.repeat` is no finding. `test_the_harness_as_it_stands_passes` and `test_a_folder_with_no_module_fails` stay. |
| I | `tests/architecture/test_e2e_pointer_press.py` (new) | 6 — Architecture | none; planted copies under `tmp_path` | `findings` is `[]` on the committed tree. Planted cases that fail: `locator.dispatch_event("click")`; `locator.click(force=True)`; an adapter class deriving `BrowserSession` whose `click` runs a script, and one whose `click` presses Enter; a script string holding `arguments[0].click()`; `el.dispatchEvent(new MouseEvent('mousedown'))`; `dispatchEvent(new PointerEvent('pointerdown'))`; `dispatchEvent(new Event('click'))`; a script split across `+` that dispatches `dblclick`. Planted cases that pass: a script dispatching only `input` and `change`; a string ending `?force=true`; `addEventListener('click', …)`. A folder holding no module fails. |
| J | — | — | — | No test is added. CP-841 is held by QC-11's pointer test, `tests/architecture/test_trace.py`, as it stands, and by the command `grep -n -E 'NFR-4|NFR-5' tests/e2e/test_tasks.py`, which prints nothing. CP-842 is held by `git diff db0587f9 -- tests/e2e/test_tasks.py`, docstring text only. |
| K | — | — | — | No test. |
| E (the end-to-end case) | `tests/e2e/test_tasks.py` | 5 — End-to-End | none | No edit. `test_browser_edit_controls_and_keyboard_focus[webkit]` turns green with its steps and assertions as they stand (CP-839). `test_browser_task_title_limit_and_native_date[webkit]` and every other `[webkit]` fill keep passing (CP-840). Shown by the run CP-850 names. |

**The new test modules' docstrings.** Each of `test_e2e_starting.py`, `test_e2e_drivers.py`, `test_e2e_start_press.py` and `test_e2e_pointer_press.py` opens with a docstring naming the SRS requirement and criterion it checks, NFR-11 and AC-2, as its siblings do. None holds a `CP-` identifier (CP-847, NFDR QC-11; `tests/architecture/test_trace.py` as it stands). `starting.py` is no test module, and it opens with the same kind of docstring as the other harness modules.

**What this change stops proving.** `test_e2e_releases.py`'s and `test_e2e_release_lines.py`'s exact lines with no count are replaced by the same assertions with the count. Every clause they proved is re-proved by the modified rows above (CP-848). `test_e2e_legs.py`'s release-record test changes to the counted record and keeps all three of its clauses. No other assertion is retired.

**Every Example in `change_spec.md` mapped:**

| Example (scenario) | Row |
|---|---|
| WebKit starts on its first press, `…, 1 launch` | F (1); integration start press (3); B |
| Chrome gets the start press, `…, 1 launch` | G (container leg through `start_pressed`); B |
| A start press by `button.click()` in the page, or by Enter | I (`arguments[0].click()`); F (1), which calls `click` and never `press` |
| WebKit's press lands on `html` | F (2) and (3): `start_press_reached` stays `False` |
| The bare page loaded from the internet or `localhost:9000` | A (`BARE_PAGE_SCRIPT` names no address); F (1) never calls `open` or `go`; QC-86's walk as it stands |
| The start press creates a project | F (1): no `open` or `go`, so no tracker page is reached |
| Miss, then reach, `…, 2 launches` | F (2); G; integration start press (2) |
| Count inside the bracket | B (after the bracket, never inside) |
| Line saying `(retried)` | B (no such word) |
| 3 launches of WebKit and 1 of Chrome | F (8) and (9): one constant, and nothing depends on the browser; G (both legs call `start_pressed` with no limit of their own) |
| Every launch misses | F (3); integration start press (1); C |
| The failure names no step, or names the install | C (names the new end-to-end run as the step) |
| No container runtime | G (existing `NoRuntime` test, no launch); `test_e2e_without_runtime.py` unchanged |
| WebKit build not in the folder | integration start press (4); `test_e2e_webkit_absent.py` unchanged |
| A miss, then a library error | F (6); integration start press (6); C |
| Chrome's first launch ends in a driver error | F (5); integration start press (5) |
| A test run a second time | integration start press (7); H |
| `pytest_plugins` with rerunfailures, `flaky(reruns=2)` | H |
| The walk refuses `flaky` alone | H (six planted kinds) |
| A release line with no count | B; release lines (modified); integration start press (2) and (3) |
| A missed leg reported as skipped, or with no word of the press | integration start press (1) |
| WebKit-absent line with `, 0 launches` | integration start press (4) |
| Adapter `click` with `dispatch_event` or `force=True` | I |
| `dispatchEvent(new MouseEvent('mousedown'))` | I |
| Fill script `input`/`change`, and `?force=true` | I (committed tree, and the planted passes) |
| QC-89's walk over a folder with no module | I |
| WebKit edit form, emptied due date, Enter on Save | E (end-to-end case); E (unit `fill`) |
| WebKit's fill clicking the clear control | E (unit: never `click`); I |
| `test_browser_task_title_limit_and_native_date[webkit]` | E (end-to-end case) |
| `grep` for NFR-4 and NFR-5 | J (command) |
| The markup-title docstring | J (command; `test_trace.py`) |
| `git diff` of `test_tasks.py` | J (command) |
| `git diff` of the four other files | No sub-job's scope holds them; the command, run at the seal, prints nothing |
| `web/pages.py` edited | Out of every sub-job's scope (CP-843); `git diff db0587f9 --stat` over the tracker's paths at the seal |
| A wait longer in WebKit, or off a Mac | F (9) |
| A test asserting WebKit starts within 5 seconds | No such test is written; `test_harness_timers.py` as it stands; the QC-48 review below |
| `--collect-only` lists the base's 50 | `test_e2e_collection.py` as it stands; no module under `tests/e2e/` named `test_*` is added |
| A relaunch reads `~/.docker/config.json` | G (no engine request between launches); QC-88's walk as it stands |
| `pytest-rerunfailures` added | `test_pins.py` as it stands; H |
| The leg-order test | B (modified leg-order test) |
| The card's `Test command:` exits 0 | the card's run at the seal (CP-849) |
| `pytest tests/e2e/ -v -rs` on a run that reaches | the run CP-850 names |
| The same run when WebKit misses every launch | integration start press (1); NFDR § 9 records the real run's failure as correct |

**Rule-implied edges:** a missed launch closed before the next (F (2)); nothing left running when the leg ends (F (3); G, the container removed after every launch misses); the limit of at least 1 (F (8)); the count every time, 1 included (B; integration start press (3)); no release line for a browser that did not start (integration start press (1)); the start press before any test's step (integration start press (1): the planted test bodies are never reached); an error from the start press closing its session (F (7)).

---

## Testing the change from outside the code

- Every behaviour this change adds or changes is in the product's own end-to-end harness, its tests and their source: the start press, the relaunch, the counts, the new failure, the two walks, the WebKit adapter's fill and the three docstrings. None of it is in a page the tracker serves. It is not reached through the way in the NFDR records, `browser` (`docs/nfdr.md` § 9, `**Behave way in:** browser`). That way in drives headless Chromium through Playwright, opens the tracker's pages, and is "no evidence for SRS NFR-11's browser bar, which layer 5 holds". The tracker's code is unchanged (CP-843), so no scenario through it could fail before this change and pass after it. This agrees with the change's QA record. The harness's `pytester` cases, the layer-6 walks and the card's run show this change.

---

## Records this change makes false

None — read `docs/nfdr.md` (version 28: §§ 1.1 to 1.4, 2, 5, 7, 9 and 10, the rows for QC-74, QC-76, QC-82, QC-86, QC-88 and QC-89), `docs/SDD.md` (§ 3, the parts, units and seams; § 4 TS-1), `docs/CONTENT.md` (§ Message patterns, *The end-to-end run's lines*), `docs/fdr.md`, and `docs/adr/0009-…md` with the ADR index. QC-82 and CONTENT already state the start press, the limit and the counts this change builds. TS-1's "one line per leg naming what it drove" still holds with the count beside the release. § 10 names no walk by file, so the new walk falsifies no row. ADR-0009's *Dependence* and *Binds* gaps are already stated as gaps, in NFDR QC-89 and § 9, and are handed to the next record that supersedes it.

---

## Architect Review Notes

- **The reviews this stage holds (NFDR gates delegated to `development-design`).** *QC-74* (a change that touches `tests/e2e/`'s harness): it holds. Selenium stays in `drivers.py` and Playwright in `webkit.py`. The two new acts are port acts that both adapters implement. `starting.py` and `legs.py` name no library type. Replacing either library still touches its adapter alone. *QC-48* (a change that adds code reading the clock): it holds. The start press waits through `wait_until` with the one bound and the handed-in `Clock`. That is a bound on a wait, not a bar on speed, and the miss it decides is CP-828's. No test compares an elapsed time, and the new unit and integration tests hand in a checked-mock clock. *QC-1* (`images/`), *QC-27* (`web/surface/`), *QC-67*, *QC-70*, *QC-73*, *QC-84*, *QC-87* and the scenario folder's manifest review are not reached: this change touches none of their files.
- **(e) No part owns the harness logic.** The start press, the relaunch, the counts, the failures, the walks and the fill all sit under `tests/`. The parts table's `Owns` covers the tracker's six parts, and no part owns any of this. The root unit's frame places `tests/` (SDD § 3, *The units*), and NFDR QC-74 and SDD § 4 TS-1 place the harness under `tests/e2e/` behind its port. The new logic goes there, by file, and no import of a part changes.
- **(d) Sub-jobs by harness file.** `docs/nfdr.md § 1.2`'s module set is the tracker's parts, and the change touches none of them. The sub-jobs are cut one per harness or test file instead, so no sub-job spans two files.
- **(b) The bare page opens no address.** CP-829 and Locked Answers Gap 8 leave two ways open: a page at `127.0.0.1` and a tracker's port, or a document the leg holds without opening any address. The design takes the second. `hold_bare_page` writes the button into the document a new session already holds. *Reading not taken:* serving the page at a tracker's port. The run's tracker would have to serve it, and the bare page is "no page of the tracker", whose code does not change (CP-843). A server of the harness's own would not be "a tracker the run started" (CP-829, QC-86).
- **(b) How the harness learns the button received the press.** A listener on the button itself records a `click` only when the event is trusted and targets the button. The harness reads that record through `wait_until` under the one bound. A press that lands on `html`, or on nothing, leaves no record. A dispatched or scripted click is not trusted, so it cannot stand in for the press (CP-828, QC-89). A `WaitedPastBound` from the click itself also counts as a miss, because CP-828 decides by what the button received "whatever the library reported".
- **(b) `LAUNCH_LIMIT = 5`.** The records fix no number (Locked Answers Gap 5). NFDR § 9 measured the fault in three of five runs one day and in neither of two later runs. If a launch misses independently at that rate, three launches leave about one leg in five failed, and five leave about one in thirteen. The cost of a miss is bounded: one launch and one bound of 15 seconds, so at most about a minute and a half on a leg that misses every time. Whether the fault is per launch or per run is not measured. A per-run fault fails the leg whatever the limit, which NFDR § 9 records as correct.
- **(b) What one launch is.** For Chrome and Firefox, a launch is one WebDriver session, `drivers.remote`, in the leg's one container. Closing the session quits that browser, and the next session starts a new one. The runtime, the image and the way across are reached once per leg, before the first launch. So a failure there is "before any launch", with no count (CP-833), and a relaunch reaches no runtime (QC-88). For WebKit, a launch is one `WebKit.start()`, the library and the browser together, and closing the session closes both.
- **(b) Which failures gain the count after a miss.** Every `LegDidNotStart` a launch raises after an earlier launch missed is carried in `LaunchFailedAfterMiss`, with its words whole and the count added. That covers the adapters' `BrowserDidNotStart`, the library's start ending in an error, which is CP-833's case. An error that no harness failure names, such as a library error a step of the start press raises on a started session, closes the session and reaches pytest unchanged, as every unnamed error does at the base (`legs.py`'s docstring). It carries no count. *Reading not taken:* wrapping every library error the start press meets in `BrowserDidNotStart` inside each adapter. That needs the Selenium `Session` to learn its browser's name, a constructor change outside CP-833's named failures, and it would wrap the click act, which must stay the one act every test uses (CP-837).
- **(b) WebKit's fill runs the shared fill script for every field.** It does not run only for an empty date field. A branch on the field's type or the value would make WebKit take a step Chrome and Firefox do not take, and the uniform step is the one they already take (CP-844). CP-840 asks every WebKit fill to pass wherever it passed at the base. The Selenium legs pass every carried fill with this same script, so the script meets the port's contract in a page.
- **(b) The no-skip walk reads plugin names and arguments in source.** The walk reads source and runs no test, so the rerun class of CP-835 is met as six named shapes, each matched in the syntax tree. `repeat` is matched only as a marker's attribute, never `itertools.repeat`. The six are a floor, and each has its planted case.
- **(b) QC-89's walk refuses `force=True` on any call.** It does not refuse it only on a click. The committed tree holds no `force` keyword, so the stricter check refuses nothing QC-89 allows, and it cannot miss a forced click spelled through another method. An *adapter* is a class whose bases name `BrowserSession`, so the port's own `click`, which raises `NotImplementedError`, is not read as an adapter's.
