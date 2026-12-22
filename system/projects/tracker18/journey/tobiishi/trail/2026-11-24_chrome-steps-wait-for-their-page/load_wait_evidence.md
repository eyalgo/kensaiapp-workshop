# Load-wait evidence — 2026-11-24_chrome-steps-wait-for-their-page

What a step that loads a page returned on, at the base, under load. Made from runs of the
end-to-end layer in a disposable clone of the instance repository checked out at the base
`991d23d7`, with a logging-only diagnostic applied. Nothing was committed to the product.

## Part 1 — the cause, from the base

### The diagnostic

The diagnostic edits one file of the clone, `products/tracker18/tests/e2e/drivers.py`. It logs one line
per event to one file in the clone, `products/tracker18/diag_wait.log`. It replaces the base's
`REPLACED_SCRIPT` call with a script that computes the same verdict (`window.__endToEndDocumentMark !==
arguments[0] && document.readyState === 'complete'`) and returns it with the reading of the document,
so no round trip comes between the verdict and the reading. It changes no verdict, wait, bound or step.
The diff, word for word (`<scratch>` stands for the scratch directory):

```diff
diff --git a/products/tracker18/tests/e2e/drivers.py b/products/tracker18/tests/e2e/drivers.py
index ed65e7b7..a18878f8 100644
--- a/products/tracker18/tests/e2e/drivers.py
+++ b/products/tracker18/tests/e2e/drivers.py
@@ -76,6 +76,7 @@ __all__ = [
     "Session",
 ]
 
+DIAG_LOG = "<scratch>/c/products/tracker18/diag_wait.log"
 CHROME = "Chrome"
 FIREFOX = "Firefox"
 DRIVER_READY_WITHIN_SECONDS = 60
@@ -87,6 +88,22 @@ NO_LOOPBACK_BYPASS = "<-loopback>"
 FIREFOX_PROXY_TYPE_MANUAL = 1
 ENTER = "Enter"
 _Read = TypeVar("_Read")
+_DIAG_READING = (
+    "[document.documentURI, performance.timeOrigin, document.readyState, "
+    "((performance.getEntriesByType('navigation')[0] || {}).loadEventEnd || 0), "
+    "window.__endToEndDocumentMark === %s]"
+)
+_DIAG_MARK_SCRIPT = "window.__endToEndDocumentMark = arguments[0]; return " + _DIAG_READING % "arguments[0]" + ";"
+_DIAG_POLL_SCRIPT = (
+    "const verdict = window.__endToEndDocumentMark !== arguments[0] && document.readyState === 'complete';"
+    " return [verdict].concat(" + _DIAG_READING % "arguments[0]" + ");"
+)
+_DIAG_NOW_SCRIPT = "return " + _DIAG_READING % "window.__endToEndDocumentMark" + ";"
+
+
+def _diag(line: str) -> None:
+    with open(DIAG_LOG, "a") as handle:
+        handle.write(f"{time.monotonic():.3f} {line}\n")
 
 
 class Session(BrowserSession):
@@ -182,12 +199,16 @@ class Session(BrowserSession):
         self._on_one(target, lambda element: element.click())
 
     def mark_document(self, mark: int) -> None:
-        self._driver.execute_script(MARK_SCRIPT, mark)
+        reading = self._driver.execute_script(_DIAG_MARK_SCRIPT, mark)
+        _diag(f"mark mark={mark} reading={reading}")
 
     def document_replaced(self, mark: int) -> bool:
         try:
-            return bool(self._driver.execute_script(REPLACED_SCRIPT, mark))
-        except WebDriverException:
+            answer = self._driver.execute_script(_DIAG_POLL_SCRIPT, mark)
+            _diag(f"poll mark={mark} verdict={bool(answer[0])} reading={answer[1:]}")
+            return bool(answer[0])
+        except WebDriverException as error:
+            _diag(f"poll mark={mark} verdict=False error={type(error).__name__}")
             return False
 
     def hold_bare_page(self) -> None:
@@ -237,18 +258,26 @@ class Session(BrowserSession):
     def _on_one(self, target: Target, act: Callable[[Any], _Read]) -> _Read:
         """Act on the one match; `NotOnPage` unless exactly one matches, even after a retry."""
         found = 0
+        branch = "stale-on-both-tries"
         for _ in range(2):
             try:
                 elements = self._elements(target)
                 found = len(elements)
                 if found != 1:
+                    branch = f"nothing-matched-or-many found={found}"
                     break
                 return act(elements[0])
             except StaleElementReferenceException:
                 found = 0
             except NoSuchElementException:
                 found = 0
+                branch = "no-such-element"
                 break
+        try:
+            reading = self._driver.execute_script(_DIAG_NOW_SCRIPT)
+        except WebDriverException as error:
+            reading = type(error).__name__
+        _diag(f"NotOnPage branch={branch} target={target.describe()} reading={reading}")
         raise NotOnPage(target.describe(), found)
 
     def _run_on_one(self, target: Target, script: str, *values: object) -> Any:
```

A log line reads `<seconds on a monotonic clock> poll mark=<n> verdict=<the base's verdict> reading=[address,
time origin, readyState, loadEventEnd, holds the mark]`. A `mark` line is the old page's reading at
mark time. A `NotOnPage` line is logged only by the Selenium adapter's `_on_one`; a `NotOnPage` that
the leg raises from its own count (`legs.py`, `_require_one`) is not logged by this diagnostic and is
read from the failure's traceback.

### How the load was made, and the command

Per run: `sysctl -n hw.logicalcpu` busy processes (16), each `yes > /dev/null`, started from a shell
outside the suite before the run and stopped by their process ids after it. The one-minute load average
(the first of the three numbers `sysctl -n vm.loadavg` prints) was read 60 seconds after the run
started and again at the last 5-second sample before the run ended. The suite loads nothing and reads
no load.

Command, typed from the clone's root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`

Commit, every run: base `991d23d7` plus the diagnostic diff above.

### Runs

| Run | Load | Load average after start | Load average before end | Outcome line |
|---|---|---|---|---|
| 1 | 16 busy processes (one per logical CPU) | { 46.50 30.06 20.96 } | { 58.41 35.35 23.37 } | 50 passed in 107.51s (0:01:47) |
| 2 | 16 busy processes (one per logical CPU) | { 56.28 39.50 25.88 } | { 58.69 41.12 26.77 } | 1 failed, 49 passed in 83.67s (0:01:23) |

Before the counted runs, one run was made with no load, to time the suite. It was made with the same
diagnostic, logging to a file outside the clone. It ended `3 failed, 47 passed in 170.79s (0:02:50)`.
Its failing cases were not kept and no load average was read, so it is not counted as evidence of the
fault; it is listed so that no run is missing.

Counted runs: 1 and 2. Both readings of each are 10 or more.

### Run 1

`50 passed`. No `[chrome]` case failed. The log has no `NotOnPage` line.

### Run 2 — the fault

The failing case: `test_browser_task_markup_title_is_literal_on_task_and_project[chrome]`, in
`tests/e2e/test_tasks.py`. It creates the project 'Alpha', fills `#task-title` with the markup title
and clicks the Add button, then reads `main h1`. The failure came as
`NotOnPage: This step needs exactly one element that the selector 'main h1' finds, and the page has none.`
from `legs.py` (`_require_one`, a count of 0).

The log lines from the case's last mark to its `NotOnPage` (the log has no `NotOnPage` line, because
the adapter raised none):

```
527982.038 poll mark=17 verdict=True reading=['http://127.0.0.1:58188/projects/1?created', 1795561375841.6, 'complete', 32.69999998807907, False]
527982.081 mark mark=18 reading=['http://127.0.0.1:58188/projects/1?created', 1795561375841.6, 'complete', 32.69999998807907, True]
527990.395 poll mark=18 verdict=True reading=['chrome-error://chromewebdata/', 1795561376194, 'complete', 8044.699999988079, False]
```

Mark 18 is the project page, `http://127.0.0.1:58188/projects/1?created`, time origin 1795561375841.6.
The poll for mark 18 returned `True` on a document with these five values:
`address` = `chrome-error://chromewebdata/`, `time_origin` = 1795561376194, `complete` = `True`,
`load_ended` = `True` (its load event ended at 8044.7 ms), `holds_mark` = `False`.

### The cause

The base's wait returned on the browser's own error document: `address` `chrome-error://chromewebdata/`,
`time_origin` different from the marked document's, `complete` true, `load_ended` true, `holds_mark`
false. The base reads only `holds_mark` false and `complete` true, so it accepted that document as the
answer page. The error document is at no tracker address, and it has no `main h1`.

Which `NotOnPage` branch fired: the Selenium adapter's `_on_one` raised none, on either of its two
branches (nothing matched, or the one match went stale on both tries). The `NotOnPage` came from the
leg's own count of `main h1` on the accepted document, which found none.

Both cases the request names. The fill of `#task-title` after Create, and the step that follows the add,
is the case this run shows. The click on 'Alpha' after 'Projects' did not fail in either counted run, so
this record shows no reading for it. One cause accounts for it all the same: both steps end in the same
wait, which accepts any complete document that lacks the mark, whatever its address, so the step that
follows is left on whichever document the browser holds first.

### Outcome

**Outcome 1.** The accepted document is one the new rule rejects: the browser's error document, at an
address with another scheme and network location than the tracker page. Tasks 2 to 4 exist.

## Part 2 — the proof, on the changed tree

### The diagnostic adapted to the changed adapter

The same logging-only diagnostic, applied to `products/tracker18/tests/e2e/drivers.py` of a fresh
clone of the instance repository checked out at the change's head commit `2cb37f48`
(`<scratch>` stands for the scratch directory). It logs the mark-time reading and every poll's reading
and verdict (the changed `document_replaced`'s own verdict, computed as the change computes it) to
`products/tracker18/diag_wait.log` in the clone, and the reading at any `NotOnPage` the adapter's
`_on_one` raises. It changes no verdict, wait, bound or step.

```diff
diff --git a/products/tracker18/tests/e2e/drivers.py b/products/tracker18/tests/e2e/drivers.py
index d94a6bac..effb5db8 100644
--- a/products/tracker18/tests/e2e/drivers.py
+++ b/products/tracker18/tests/e2e/drivers.py
@@ -77,6 +77,7 @@ __all__ = [
     "Session",
 ]
 
+DIAG_LOG = "<scratch>/c/products/tracker18/diag_wait.log"
 CHROME = "Chrome"
 FIREFOX = "Firefox"
 DRIVER_READY_WITHIN_SECONDS = 60
@@ -90,6 +91,11 @@ ENTER = "Enter"
 _Read = TypeVar("_Read")
 
 
+def _diag(line: str) -> None:
+    with open(DIAG_LOG, "a") as handle:
+        handle.write(f"{time.monotonic():.3f} {line}\n")
+
+
 class Session(BrowserSession):
     """One WebDriver session, seen without any Selenium type."""
 
@@ -186,16 +192,20 @@ class Session(BrowserSession):
     def mark_document(self, mark: int) -> None:
         answer = self._driver.execute_script(MARK_SCRIPT, mark)
         self._marked = (mark, DocumentReading.from_probe(answer))
+        _diag(f"mark mark={mark} reading={answer}")
 
     def document_replaced(self, mark: int) -> bool:
         if self._marked is None or self._marked[0] != mark or self._marked[1] is None:
             return False
         try:
             answer = self._driver.execute_script(READING_SCRIPT, mark)
-        except WebDriverException:
+        except WebDriverException as error:
+            _diag(f"poll mark={mark} verdict=False error={type(error).__name__}")
             return False
         reading = DocumentReading.from_probe(answer)
-        return reading is not None and reading.replaces(self._marked[1])
+        verdict = reading is not None and reading.replaces(self._marked[1])
+        _diag(f"poll mark={mark} verdict={verdict} reading={answer}")
+        return verdict
 
     def hold_bare_page(self) -> None:
         self._driver.execute_script(BARE_PAGE_SCRIPT)
@@ -244,18 +254,26 @@ class Session(BrowserSession):
     def _on_one(self, target: Target, act: Callable[[Any], _Read]) -> _Read:
         """Act on the one match; `NotOnPage` unless exactly one matches, even after a retry."""
         found = 0
+        branch = "stale-on-both-tries"
         for _ in range(2):
             try:
                 elements = self._elements(target)
                 found = len(elements)
                 if found != 1:
+                    branch = f"nothing-matched-or-many found={found}"
                     break
                 return act(elements[0])
             except StaleElementReferenceException:
                 found = 0
             except NoSuchElementException:
                 found = 0
+                branch = "no-such-element"
                 break
+        try:
+            reading = self._driver.execute_script(READING_SCRIPT, 0)
+        except WebDriverException as error:
+            reading = type(error).__name__
+        _diag(f"NotOnPage branch={branch} target={target.describe()} reading={reading}")
         raise NotOnPage(target.describe(), found)
 
     def _run_on_one(self, target: Target, script: str, *values: object) -> Any:
```

### The load proof — four runs

Same command as Part 1, typed from the clone's root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`.
Same load: 16 busy processes (one per logical CPU), each `yes > /dev/null`, started outside the suite
before the run and stopped by their process ids after it. The one-minute load average was read 60
seconds after the run started and at the last 5-second sample before it ended. Commit for each run:
`2cb37f48` plus the diagnostic diff above.

| Run | Load average after start | Load average before end | Outcome line | `NotOnPage` in the log | `[chrome]` case failing with `NotOnPage` |
|---|---|---|---|---|---|
| 1 | { 34.51 31.27 25.14 } | { 57.76 38.94 28.59 } | 50 passed in 133.83s (0:02:13) | 0 | none |
| 2 | { 59.33 42.87 30.82 } | { 60.98 43.49 31.11 } | 50 passed in 65.72s (0:01:05) | 0 | none |
| 3 | { 71.06 49.57 34.29 } | { 71.30 49.98 34.52 } | 50 passed in 69.71s (0:01:09) | 0 | none |
| 4 | { 71.40 53.95 37.14 } | { 72.01 54.37 37.39 } | 50 passed in 68.87s (0:01:08) | 0 | none |

Every reading is 10 or more. None of the four shows the fault.

The reading each loading step returned on, from each run's log. In all four runs there were 62
marks, one for each loading step the Chrome and Firefox sessions take. Every one of them was answered
(a poll with verdict `True`) by a document at the tracker's own address, with the form `/`,
`/projects/<n>…` or `/tasks/<n>…`: 6 on `/`, 36 on `/projects/…` and 20 on `/tasks/…` in each run.
Each such reading had `complete` true, `load_ended` true and `holds_mark` false, and a time origin
other than the marked document's. No poll answered `True` on an `about:blank` document or on a
`chrome-error://` document, and the string `chrome-error` appears in none of the four logs.
Each `False` poll was the old page still holding the mark (`holds_mark` true), 6, 6, 4 and 5 of them in
runs 1 to 4, and all of them the marked document, which the changed judgement does not accept.

Three lines from run 1, as the log has them (`mark` is the old page at mark time; the poll that
follows is the answer page the step returned on):

```
530929.584 mark mark=1 reading=['http://127.0.0.1:59020/', 1795564323202.1, True, True, True]
530930.049 poll mark=1 verdict=True reading=['http://127.0.0.1:59020/projects/1?created', 1795564323823.1, True, True, False]
530933.802 poll mark=4 verdict=False reading=['http://127.0.0.1:59101/', 1795564327422.8, True, True, True]
```

### The result — three runs

Each typed from the instance root on the change's worktree, one after another, with no busy
processes: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`, on the commit `2cb37f48`.

| Run | Exit status | Outcome line | Release lines, in order | `SKIPPED`, `XFAIL`, `XPASS` or `RERUN` lines |
|---|---|---|---|---|
| 1 | 0 | 50 passed in 54.78s | Chrome release: 158.0.8127.36, 1 launch; Firefox release: 160.0.1, 1 launch; WebKit release: 27.2 (playwright 1.65.2), 1 launch | none |
| 2 | 0 | 50 passed in 55.91s | Chrome release: 158.0.8127.36, 1 launch; Firefox release: 160.0.1, 1 launch; WebKit release: 27.2 (playwright 1.65.2), 1 launch | none |
| 3 | 0 | 50 passed in 79.61s (0:01:19) | Chrome release: 158.0.8127.36, 1 launch; Firefox release: 160.0.1, 1 launch; WebKit release: 27.2 (playwright 1.65.2), 1 launch | none |

All three exit 0 with `50 passed`, and every id is PASSED. The result is met.

### The collection

`uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ --collect-only -q` exits 0 and prints `50 tests collected`: 16 ids under each of `[chrome]`, `[firefox]` and `[webkit]`, and 2 with no browser id (`test_the_first_output_is_the_ready_message_address_before_location` and `test_the_real_start_command_with_the_address_held`).

### Checks of what the change left alone

Run in the instance worktree, against the branch's merge base:

- `git diff "$(git merge-base main HEAD)" -- <the five test modules under tests/e2e/>` (`test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py`, `test_start_command.py`, `test_smoke.py`) prints nothing.
- `git diff "$(git merge-base main HEAD)" --name-only -- products/tracker18/main.py products/tracker18/errors.py products/tracker18/domain products/tracker18/application products/tracker18/persistence products/tracker18/web products/tracker18/images` prints nothing.
- `git diff "$(git merge-base main HEAD)" --name-only -- products/tracker18` lists only `tests/architecture/test_selenium_imports.py`, `tests/e2e/drivers.py`, `tests/e2e/pages.py`, `tests/e2e/webkit.py` and the three unit-test modules `tests/unit/test_e2e_drivers.py`, `tests/unit/test_e2e_pages.py` and `tests/unit/test_e2e_webkit.py`.

### The card's `Test command:`

The card's whole `Test command:` was run twice through the gate tool, on the owner's Mac (the product tracks no CI), at the commit `2cb37f48`. Both runs printed `Environment: owners-mac — no CI`.

- **First run: exit 1.** Format check, lint and type check passed. `4198 passed, 2 skipped` in the
  unit, architecture and integration suites. The end-to-end part ended `1 failed, 49 passed in 263.51s`.
  The failing case was `test_the_first_project_lands_on_its_page_with_spaces_line_break_and_created_line[chrome]`,
  the first Chrome case, on its first `browser.go(...)`: the Selenium `driver.get` returned
  `TimeoutException: Timed out receiving message from renderer`, and the adapter's `open` raised
  `WaitedPastBound` after 15 seconds. That is a plain page open, which this change does not touch:
  `document_replaced` is not on its path. A run at the base, made with no load before the counted runs
  of Part 1, ended `3 failed, 47 passed`, with a `WaitedPastBound` raised from `open` in the failure tail that was kept, so the fault is
  at the base too. It is recorded as it came, and the result is not hidden by it.
- **Second run: exit 0.** Format check, lint and type check passed (`Success: no issues found in 28
  source files`), `4198 passed, 2 skipped` and the end-to-end part `50 passed in 154.39s`.

The card's command's exit status, for the last run: **0**.

