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
