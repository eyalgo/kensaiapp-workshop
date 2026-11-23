# Change Design — the end-to-end harness's third leg drives headless WebKit through Playwright, not Safari

**Date:** 2026-11-23
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** yes — the end-to-end run's lines in the terminal: the WebKit release line at the end of a run, which names the WebKit version and the Playwright release; the message when the WebKit leg cannot start because its build is not in Playwright's browser folder, in its two forms, the folder chosen by `PLAYWRIGHT_BROWSERS_PATH` and Playwright's default folder; and the message when the WebKit leg's browser does not start for any other reason, which is the existing "didn't start" message that Chrome and Firefox already print, now printed for WebKit too
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build spans thirteen sub-jobs across the pin, the harness's modules, its walks and its tests at layers 1, 2 and 6, with ordering edges and one atomic landing between them, and three tests must each be shown red on the branch before they are green.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, and every concern file it routes read (`toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md`), with `testing_doctrine.md` for its testing concern; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, and no JavaScript file changes, so its concern files were not read (Architect Review Notes, *Packets read*); Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, and no shell file changes, so its concern files were not read (same note)

Every path below is written from the product root, `products/tracker18/`, as the spec writes it,
except the project card, `system/projects/tracker18/project.md`, which is written from the instance
root.

---

## 1. Change Summary

The end-to-end harness under `tests/e2e/` gets a second library adapter, `tests/e2e/webkit.py`, which
is the only module that imports `playwright`. It starts the WebKit build that the pinned
`playwright==1.65.2` bundles, as a headless process on the machine. The harness's third leg becomes
`WebKit` (test id `webkit`) on every machine, in place of the released Safari on a Mac only. The
Safari code leaves `drivers.py`, `legs.py`, `conftest.py` and `failures.py`.

The two adapters now sit behind one port, `BrowserSession`. It is a plain class, added to
`tests/e2e/pages.py` beside the `PageReport` it returns, and both adapter session classes subclass
it. The legs and `DrivenBrowser` are typed against that port, so no Selenium or Playwright type
reaches them. The composition root reads `PLAYWRIGHT_BROWSERS_PATH` and stops reading the platform.
It builds the WebKit adapter from Playwright's entry point, which it takes from the adapter, and from
the installed library's release, the existence check and whether the setting was set.

A missing build fails the leg in the `browser` fixture's setup with a new `WebKitNotInstalled`. That
failure names both setup commands, the browser folder Playwright resolved and the setting that chose
it. Any other start failure is the existing `BrowserDidNotStart`, now raised for `"WebKit"` too.
The WebKit release line reads `WebKit release: <version> (playwright <release>)`.
`releases.py` composes it and orders the legs Chrome, Firefox, WebKit.

Four checks follow the change:

- the pins test names the five-entry `dev` group;
- the import walk holds `playwright` to `selenium`'s rule, with `.behave/` allowed;
- the QC-76 walk drops its Safari clauses and gains a closed, three-member Playwright-install
  finding;
- the QC-82 walk loses its Safari exception.

Nothing in the tracker changes. `main.py`, `errors.py`, `domain/`, `application/`, `persistence/` and
`web/` are untouched, and so are `test_smoke.py`, `containers.py`, `runtime.py`, `way_across.py`,
`tracker.py`, `tracker_child.py`, `images/` and `.behave/` (CP-751, CP-761, CP-781).

---

## 2. Blast Radius

No row of `docs/SDD.md` § 3 owns test code, so no new piece of logic here has an owning part to
place it in (Architect Review Notes, kind (e)). `docs/nfdr.md` § 1.2's module set is the tracker's
six parts, none of which this change touches. Every module below is in the test tree or the
product's manifest. The table lists them by file, because § 1.2 does not divide the test tree.

| Module | Status | What changes |
|---|---|---|
| `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` | Unchanged | — (CP-781) |
| `pyproject.toml` | Modified | `dev` group gains `playwright==1.65.2` in sorted place, beside `selenium==4.53.0` (CP-748) |
| `uv.lock` | Modified | Regenerated by `uv lock`, so it fixes `playwright` 1.65.2 and what it pulls in (`greenlet`, plus any of its other requirements not already locked) (CP-749) |
| `tests/e2e/pages.py` | Modified | Gains the session port `BrowserSession`, a plain class naming `open`, `report`, `release` and `close`, whose bodies raise `NotImplementedError`. `PROBE`, `PageReport` and `page_opened` are unchanged (CP-754; SDD § 4 TS-1, "one port") |
| `tests/e2e/webkit.py` | New | The Playwright adapter. `WEBKIT = "WebKit"` and `PLAYWRIGHT_DISTRIBUTION = "playwright"`. `sync_playwright` is re-exported for the root. `WebKit`, handed its collaborators, has `start()` → `WebKitSession`, raising `WebKitNotInstalled` or `BrowserDidNotStart(WEBKIT, error)`. `WebKitSession(BrowserSession)` opens, reports through `PROBE`, gives its release and closes (CP-753 to CP-757, CP-766, CP-767, CP-771) |
| `tests/e2e/legs.py` | Modified | `SAFARI` and `legs_for` go. Gains `WEBKIT = Leg("WebKit", "webkit")` and `LEGS = [CHROME, FIREFOX, WEBKIT]`, with no condition. `drive_safari` becomes `drive_webkit(*, webkit, releases, tracker_port)`. `DrivenBrowser` and `_driving` take a `BrowserSession` (a changed annotation only; the bodies are unchanged). Docstring describes WebKit (CP-759, CP-761, CP-762, CP-764, CP-765) |
| `tests/e2e/conftest.py` | Modified | `sys.platform`, `MAC_PLATFORM` and `legs_for` go, and `LEGS` comes from `legs.py`. The `Drivers(...)` call drops `safari=` and `service=`. The non-container branch builds `WebKit` and enters `drive_webkit`. It reads `PLAYWRIGHT_BROWSERS_PATH`. Docstring drops Safari (CP-759, CP-760, CP-765) |
| `tests/e2e/drivers.py` | Modified | `SAFARI_DRIVER`, the `Safari` and Safari `Service` imports and re-exports, the `safari` and `service` constructor parameters and `Drivers.safari` go. **Modified signature:** `Drivers.__init__(self, *, remote, open_url)`. Its callers are `conftest.py` and the `create_autospec(Drivers, …)` stubs in `tests/unit/test_e2e_legs.py`. `Session` subclasses `BrowserSession`, and its four bodies are unchanged. `remote()`, the options and the readiness wait are unchanged. Docstring drops Safari (CP-761, CP-764, CP-765) |
| `tests/e2e/failures.py` | Modified | Gains `WebKitNotInstalled(LegDidNotStart)` with `folder` and `browsers_path_set`. `SafariDidNotStart` goes. `BrowserDidNotStart`'s docstring names WebKit too, and its message is unchanged. Module docstring gains QC-82's WebKit case (CP-764, CP-766, CP-767) |
| `tests/e2e/releases.py` | Modified | `LEG_ORDER = ("Chrome", "Firefox", "WebKit")`. Gains `release_with_library(version, library, release)` → `"<version> (<library> <release>)"`. `ReleaseLines` and the hook are unchanged. Docstring states the WebKit shape (CP-769 to CP-772) |
| `tests/e2e/containers.py`, `runtime.py`, `way_across.py`, `tracker.py`, `tracker_child.py`, `test_smoke.py`; `images/` | Unchanged | — (CP-761, CP-781) |
| `tests/architecture/test_pins.py` | Modified | Dev-group test renamed, with docstring and expected names set to `mypy, playwright, pytest, ruff, selenium`. Its check is factored over a document, so planted copies are checked (CP-750) |
| `tests/architecture/test_selenium_imports.py` | Modified | The walk takes a library and the folders where it is allowed. `selenium` is allowed in `tests/e2e/`, and `playwright` in `tests/e2e/` and `.behave/`. Gains Playwright's real-tree case and its planted cases (CP-758) |
| `tests/architecture/test_e2e_no_fetch.py` | Modified | Safari's clauses go: the constructor tracker, both findings, the planted cases and the harness-copy tests. Gains the closed install finding and its planted cases (CP-773, CP-774) |
| `tests/architecture/test_e2e_no_skip.py` | Modified | The Safari-off-macOS exception goes, and the planted Safari skip becomes a failing case (CP-775) |
| `tests/unit/test_e2e_legs.py` | Modified | The `legs_for` and Safari tests become their WebKit counterparts, and the `drivers.safari` stub goes. Every container-leg test is unchanged (CP-759, CP-761, CP-762) |
| `tests/unit/test_e2e_failures.py` | Modified | The Safari test goes. Gains CP-778's two branches, `WebKitNotInstalled` in the leg-failure list and a WebKit `BrowserDidNotStart` case (CP-767, CP-778, CP-780) |
| `tests/unit/test_e2e_releases.py` | Modified | The Safari data becomes WebKit with its `(playwright <release>)`. Gains a `release_with_library` case (CP-769 to CP-771) |
| `tests/unit/test_e2e_webkit.py` | New | Layer-1 tests of the adapter, with a stand-in for Playwright's entry point and a fake existence check (CP-754 to CP-756, CP-762, CP-766, CP-767, CP-776) |
| `tests/integration/test_e2e_release_lines.py` | Modified | Gains CP-779's three-leg case |
| `tests/integration/test_e2e_collection.py` | Modified | Gains a collect-only case: `test_smoke.py` collects `[chrome]`, `[firefox]` and `[webkit]`, in that order and nothing else (CP-759) |
| `tests/integration/test_e2e_webkit_absent.py` | New | CP-777's subprocess run of the `webkit` leg with an empty browser folder |
| `tests/integration/test_e2e_without_runtime.py`, `tests/architecture/test_e2e_page_address.py`, `test_e2e_runtime_socket.py`, `test_e2e_walk_reader.py`, `test_image_definitions.py`; `tests/unit/test_e2e_pages.py`, `test_e2e_containers.py`, `test_e2e_runtime.py` | Unchanged | — These keep every assertion. The without-runtime run still selects `chrome or firefox`, and `pages.py` only gains a class (CP-756, CP-757, CP-761) |
| `.behave/` | Unchanged | — `playwright==1.65.1` and its lock, byte for byte (CP-751) |
| `system/projects/tracker18/project.md` | Unchanged | — its `Test command:` already runs `pytest tests/` and `pytest tests/e2e/` (CP-784) |

**Transitive radius.** The harness modules that import a changed module are all listed:

- `legs.py` imports `drivers`, `pages`, `releases` and the new `webkit`;
- `conftest.py` imports `drivers`, `legs`, `releases` and `webkit`;
- the unit and integration tests are listed beside their subjects.

The one modified signature, `Drivers.__init__`, has two callers, `conftest.py` and the unit-test
stubs, and both are in the table. `pages.py` only gains a class, so `tests/unit/test_e2e_pages.py`
and `drivers.py`'s existing `PROBE` and `PageReport` imports are unaffected. No module outside
`tests/` imports any harness module.

---

## 3. Sub-jobs

The whole change sits in the test tree and the manifest, which `docs/nfdr.md` § 1.2 does not
divide. So the sub-jobs are files, or a file with the tests that hold it, ordered by their imports.
One file, `failures.py`, carries two sub-jobs, because its addition and its removal land at
different points: E adds the new failure early, and L removes Safari's once nothing imports it. That
cut is below file granularity, and its edge is K → L below (Architect Review Notes, *The cut*).

### Sub-job A — the pin (`pyproject.toml`, `uv.lock`, `tests/architecture/test_pins.py`)
**Scope:** add `playwright==1.65.2` to the `dev` group. Regenerate the lock. Make the dev-group
pins test hold the five names, and have it fail on a planted sixth entry and on a planted copy
missing `playwright`.
**Exposes:** `playwright` 1.65.2 importable in the product's environment, with
`playwright.sync_api.sync_playwright` and `playwright.sync_api.Error`.
**Depends on:** none

### Sub-job B — the Playwright import rule (`tests/architecture/test_selenium_imports.py`)
**Scope:** generalize the walk to a library and its allowed folders. Add Playwright's rule and
cases, and keep Selenium's cases passing unchanged.
**Exposes:** nothing to another sub-job. It passes on the tree before and after the adapter lands.
**Depends on:** none

### Sub-job C — the session port (`tests/e2e/pages.py`)
**Scope:** add `BrowserSession`.
**Exposes:** `class BrowserSession`, a plain class and never `typing.Protocol`, with:
- `open(self, address: str) -> None`;
- `report(self) -> PageReport`;
- `release(self) -> str`;
- `close(self) -> None`.

Each body raises `NotImplementedError`. Its docstring states the contract both adapters keep:
`close` is best-effort, and a browser already gone is not an error (CP-762).
**Depends on:** none

### Sub-job D — the release lines (`tests/e2e/releases.py`, its unit and integration tests)
**Scope:** set the leg order to Chrome, Firefox, WebKit, and add the shape that carries a library's
release. Covers CP-769 to CP-772 and CP-779.
**Exposes:**
- `LEG_ORDER = ("Chrome", "Firefox", "WebKit")`;
- `release_with_library(version: str, library: str, release: str) -> str`, which returns
  `f"{version} ({library} {release})"`, so a recorded WebKit release
  `"27.2 (playwright 1.65.2)"` prints as `WebKit release: 27.2 (playwright 1.65.2)` through the
  unchanged `LINE_SHAPE`.
**Depends on:** none

### Sub-job E — the missing-build failure (`tests/e2e/failures.py` addition, `tests/unit/test_e2e_failures.py`)
**Scope:** add `WebKitNotInstalled`, whose words come from `change_text.md`. Extend
`BrowserDidNotStart`'s docstring to WebKit.
**Exposes:** `class WebKitNotInstalled(LegDidNotStart)`, built as
`WebKitNotInstalled(folder: Path, browsers_path_set: bool)` and keeping both as attributes. Its
message names:
- both setup commands, `uv run playwright install webkit` and
  `uv run playwright install --with-deps webkit`, for Linux;
- `str(folder)`;
- `PLAYWRIGHT_BROWSERS_PATH`, as what chose the folder when `browsers_path_set` is true, and as
  the setting that chooses another folder when it is false. In that case the message also says the
  folder is Playwright's default.

The message never branches on the operating system (CP-766).
**Depends on:** none

### Sub-job F — the WebKit adapter (`tests/e2e/webkit.py`, `tests/unit/test_e2e_webkit.py`)
**Scope:** the one module importing `playwright`, which imports nothing from `selenium`.
**Exposes:**
- `WEBKIT = "WebKit"`, `PLAYWRIGHT_DISTRIBUTION = "playwright"`, and `sync_playwright`,
  re-exported for the composition root to hand back in (CP-760);
- `class WebKit`, built as `WebKit(*, start_playwright: Callable[[], Any], build_present:
  Callable[[Path], bool], library_release: str, browsers_path_set: bool)`. All four parameters are
  keyword-only, with no default.
- `WebKit.start() -> WebKitSession`, which:
  - launches the bundled build with `headless=True`;
  - raises `WebKitNotInstalled(<browser folder Playwright resolved>, browsers_path_set)` when the
    executable Playwright names is not present;
  - raises `BrowserDidNotStart(WEBKIT, error)`, carrying the library's error, when the library or
    the build does not start;
  - leaves no library process running after either raise.
- `class WebKitSession(BrowserSession)`, the four port methods. `release()` returns
  `release_with_library(<build's version>, PLAYWRIGHT_DISTRIBUTION, library_release)`.

No Playwright type appears in any signature above, and `start` returns a `WebKitSession` whose
methods take and return only `str`, `PageReport` and `None` (CP-754).
**Depends on:** A (`playwright` importable), C (`BrowserSession`), D (`release_with_library`),
E (`WebKitNotInstalled`)

### Sub-job G — the no-fetch walk (`tests/architecture/test_e2e_no_fetch.py`)
**Scope:** remove Safari's clauses, add the install finding, and plant the four failing cases and
the one passing case (CP-773, CP-774).
**Exposes:** nothing to another sub-job.
**Depends on:** none. Its Safari harness-copy tests read `drivers.py`'s Safari driver-path argument,
so G must land before K removes it (the ordering edge G → K).

### Sub-job H — the no-skip walk (`tests/architecture/test_e2e_no_skip.py`)
**Scope:** remove the exception, and turn the planted Safari-off-macOS skip into a failing case
(CP-775).
**Exposes:** nothing to another sub-job.
**Depends on:** none

### Sub-job I — the legs (`tests/e2e/legs.py`, `tests/unit/test_e2e_legs.py`)
**Scope:** add the WebKit leg and its start, remove Safari's, and type the seam against the port.
**Exposes:**
- `WEBKIT: Leg` (name `"WebKit"`, id `"webkit"`), and `LEGS: list[Leg] = [CHROME, FIREFOX, WEBKIT]`;
- `drive_webkit(*, webkit: WebKit, releases: ReleaseLines, tracker_port: int)`, a context
  manager yielding `DrivenBrowser`. It calls `webkit.start()` once, then runs through the unchanged
  `_driving`, so the release is recorded once after the start and the session is closed however
  the body ends.
- `DrivenBrowser(session: BrowserSession, *, tracker_port: int, release: str)`.
**Depends on:** C (`BrowserSession`), F (`WebKit`, `WEBKIT`)

### Sub-job J — the composition root (`tests/e2e/conftest.py`)
**Scope:** collect `LEGS` with no machine condition. Build `Drivers(remote=Remote,
open_url=urllib.request.urlopen)`. For the WebKit leg, build `WebKit` and enter `drive_webkit`.
**Exposes:** the `browser` fixture, unchanged in shape: session-scoped, with params `LEGS` and ids
`chrome`, `firefox`, `webkit`.
**Depends on:** F (`WebKit`, `sync_playwright`, `PLAYWRIGHT_DISTRIBUTION`), I (`LEGS`, `drive_webkit`)

### Sub-job K — Safari leaves the Selenium adapter (`tests/e2e/drivers.py`)
**Scope:** remove Safari's constant, imports, re-exports, parameters and method. `Session`
subclasses `BrowserSession`.
**Exposes:** `Drivers(*, remote, open_url)`, the modified signature, and `__all__` =
`CHROME, FIREFOX, Drivers, Remote, Session`.
**Depends on:** C (`BrowserSession`), G (the Safari harness-copy tests gone)

### Sub-job L — Safari's failure leaves (`tests/e2e/failures.py` removal, its Safari unit test)
**Scope:** remove `SafariDidNotStart` and `test_a_safari_failure_always_names_safaridriver_enable_and_carries_the_error`.
After L, `grep -rn safaridriver tests/e2e` prints nothing (CP-764).
**Exposes:** nothing.
**Depends on:** K (`drivers.py` no longer imports `SafariDidNotStart`)

### Sub-job M — the absent-build run and the collection (`tests/integration/test_e2e_webkit_absent.py`, `tests/integration/test_e2e_collection.py`)
**Scope:** CP-777's subprocess run, and CP-759's collect-only case.
**Exposes:** nothing.
**Depends on:** J (the `webkit` leg collected through the composition root)

**Build sequence:**
```
Parallel start: A, B, C, D, E, G, H
After A + C + D + E: F
After C + F: I
After F + I: J
After C + G: K
After K: L
After J: M
```

**Atomic-landing edge:** I + J + K — no green point between them: `conftest.py` imports `legs_for`
and `drive_safari`, which I removes, and it calls `Drivers(remote=…, safari=…, service=…)`, whose
keyword-only parameters with no default K removes. So each of the three files, landed alone, breaks
the card's `Test command:` at collection or at the fixture's call.

The red-before-green evidence that CP-776, CP-777 and CP-779 ask for is a property the branch must
hold. For each of those tests there is a commit where it is in the tree and fails, before the
commit where it passes. This design fixes nothing else about how that evidence is laid down.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — pin and re-lock | Run `uv lock` from the product root after the manifest edit, and never hand-edit `uv.lock`. The version, `1.65.2`, is fixed by CP-748 and by this design's QC-40 review (Architect Review Notes). For the pins test, factor the dev-group name check into a function over a manifest document, the shape `declared_outside_the_dev_group` already has, so the real manifest and two planted copies (a sixth entry, and `playwright` missing) go through one check. |
| B — the Playwright import rule | One walk function takes the library's top-level name and the folders it is allowed under, each a path prefix from the root. `selenium` is allowed under `tests/e2e/`, and `playwright` under `tests/e2e/` and `.behave/`. The skips stay as they are, because once `uv sync` runs, the root `.venv/` holds Playwright's own modules. Each finding is `<path>:<line>: imports <library>`, so Selenium's planted cases pass unchanged and CP-758's example reads `domain/model.py:1: imports playwright`. |
| C — the session port | None |
| D — the release lines | None |
| E — the missing-build failure | None. The two folder branches turn on `browsers_path_set` alone. The root reads an empty value as not set (row J), so the failure never sees the raw setting. |
| F — the WebKit adapter | **Start order.** `start_playwright().start()` gives the running library. Playwright's sync entry point returns a manager whose `start()` is the non-`with` form, which this needs because the session outlives the call. Then read `webkit.executable_path` and check `build_present(Path(...))`. Then call `webkit.launch(headless=True)`, with `headless` written explicitly and never left to the default, then `new_page()`. Once the library is running, any failure stops it before the raise.<br>**Errors.** Catch `(playwright.sync_api.Error, OSError)` around the library start and the launch, and raise `BrowserDidNotStart(WEBKIT, error) from error`. A missing build is decided by `build_present` before the launch, never by matching Playwright's text. Measured 2026-11-23 on 1.65.2, a launch with no build raises Playwright's `Error`, whose text begins `BrowserType.launch: Executable doesn't exist at …`.<br>**The folder.** The browser folder is the parent of the executable path's ancestor whose name begins `webkit-`, the build's revision folder. Find it by walking the path's parents, never by a fixed count of levels, and never resolve or rewrite it. Where no ancestor carries the prefix, name the executable's own folder. Measured 2026-11-23 on 1.65.2, with the setting at `<scratch>/browsers`, the path read `<scratch>/browsers/webkit-2388/pw_run.sh`. With the setting unset, the path had the same shape under Playwright's default folder. Playwright's own `browsers.json` overrides the revision on macOS 14 (`2251`), which is why the walk keys on the prefix.<br>**The report.** `PROBE` is a WebDriver script body, `return [...]`, and `page.evaluate` takes an expression or a function. Wrap `PROBE` as the body of an arrow function with no parameters: Playwright invokes a string that evaluates to a function. Hand the returned list to `PageReport.from_probe`. The response `goto` returns is ignored (CP-754).<br>**The release.** Read `browser.version` once at start, and compose it with `release_with_library`.<br>**Close.** Close the browser, then stop the library in a `finally`, each best-effort under the same two error types, so a failed close still stops the library.<br>**Nothing read directly.** The adapter reads no setting, file or metadata itself. Each arrives from the root (the Python packet's `conventions.md`, *A module is given its collaborators*). |
| G — the no-fetch walk | **What starts a process.** For the install finding, resolve the call's target through the module's own imports to `subprocess.<f>` or `os.<f>`, never by a bare last name. `<f>` is one of a fixed set: `subprocess`'s `run`, `call`, `check_call`, `check_output`, `Popen`, `getoutput` and `getstatusoutput`, and `os`'s `system`, `popen` and its exact `exec*` and `spawn*` function names. A prefix match would catch `execute_script`. The build-script finding keeps its own `PROCESS_CALLS` as it is.<br>**The argument list.** Read the items of every positional argument and of the `args` keyword, in order. Flatten list and tuple literals. Resolve a `Name` to a list, tuple or string literal assigned to it anywhere in the same module. Member 1 holds when an item equal to `playwright` has a later item equal to `install` or `install-deps`. Member 2 holds when a string argument contains `playwright install`, which `playwright install-deps` also contains.<br>**Member 3.** It is a call of a name bound by `from playwright.__main__ import main [as n]`, or `m.main(...)` and `playwright.__main__.main(...)` after `import playwright.__main__ [as m]`, whatever the arguments. Measured 2026-11-23, 1.65.2's `playwright/__main__.py` defines one function, `main()`, which runs the driver's command line with `sys.argv[1:]`.<br>**Safari's removal.** `SafariConstructor`, `safari_constructor`, `_safari_calls_without_a_service`, `_names_a_driver_service` and the `SAFARI` and `SERVICE` constants go with the two Safari findings. |
| H — the no-skip walk | None. The allow set and its three helpers go, so every `skip`, `skipif`, `xfail` and `importorskip` attribute or name, and every marked `param`, is a finding. |
| I — the legs | None. `drive_webkit` has `drive_safari`'s shape, and the leg list is a constant. |
| J — the composition root | Build `WebKit` inside the non-container branch, so the library release is read only when the WebKit leg starts. Take `sync_playwright` and `PLAYWRIGHT_DISTRIBUTION` from `webkit.py`. Read the release with `importlib.metadata.version`. Pass `Path.exists` as the existence check. Read `bool(os.environ.get("PLAYWRIGHT_BROWSERS_PATH"))`, so an empty value reads as not set, as `DOCKER_HOST`'s does (spec gap 9). The setting's name is a root constant beside `DOCKER_HOST_SETTING`. `sys` stays imported, for `sys.executable`. |
| K — Safari leaves the Selenium adapter | None |
| L — Safari's failure leaves | None |
| M — the absent-build run and the collection | CP-777 mirrors `test_e2e_without_runtime.py`. It is a `pytester.run` subprocess of `tests/e2e/` with `-k webkit` and `-p no:cacheprovider`. `PLAYWRIGHT_BROWSERS_PATH` is set by `monkeypatch.setenv` to an empty folder made inside `tmp_path`, and each leg's report is split on ` ERROR at setup of ` as that file does. The collection case is a collect-only `pytester.run` of `tests/e2e/test_smoke.py`, read off its `::` lines in order. |

---

## 5. Test Additions

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `tests/architecture/test_pins.py` | 6 — Architecture | none — the real manifest, and planted documents in memory | Rename `test_the_dev_group_names_exactly_mypy_pytest_ruff_and_selenium` to name the three checking tools and the two browser-driving libraries. `DEV_GROUP_TOOLS` becomes `["mypy", "playwright", "pytest", "ruff", "selenium"]`, and the docstring stops calling a Playwright pin a failure. New cases: a planted sixth entry (`requests==2.0.0`) fails the check, and a planted copy with `playwright` removed fails it. The `==`-only assertion is kept. The other QC-39 pins tests pass unchanged (CP-748 to CP-750) |
| B | `tests/architecture/test_selenium_imports.py` | 6 — Architecture | none — the real tree, and planted trees under `tmp_path` | New: the real tree has no `playwright` importer outside `tests/e2e/` and `.behave/`. Planted cases that fail: `import playwright` under `domain/model.py`, reported as `domain/model.py:1: imports playwright`, and `from playwright.sync_api import Page` under `tests/unit/test_x.py`. Planted cases that pass: the same import under `tests/e2e/` and under `.behave/features/`. The Playwright walk also fails on an unparsable module and on a tree with no module, like Selenium's. Every Selenium case is unchanged (CP-758) |
| C | — | — | — | No test of its own. The port is exercised through I's and F's tests, and `create_autospec(Session, …)` keeps checking the Selenium side |
| D | `tests/unit/test_e2e_releases.py` | 1 — Unit | none | `test_one_line_per_recorded_browser_in_leg_order_with_the_version_unchanged` records `WebKit` with `release_with_library("27.2", "playwright", "1.65.2")` in place of Safari, and asserts the order Chrome, Firefox, WebKit. `test_a_browser_outside_the_three_legs_still_gets_its_line_after_them` records `Opera` then `WebKit`, and asserts the WebKit line first, then `Opera release: 1.0`. New: `release_with_library` gives `<version> (<library> <release>)` with both parts unchanged (CP-769 to CP-772) |
| D | `tests/integration/test_e2e_release_lines.py` | 2 — Integration | none — pytest's own `pytester`, in process, with the release plugin alone | New case (CP-779). A planted run records Chrome, Firefox and WebKit the way the legs record them, WebKit's value composed by `release_with_library`. The case fails unless the summary holds a `Chrome release:`, a `Firefox release:` and a `WebKit release:` line, and the WebKit line ends `(playwright 1.65.2)`. It is shown red before green on the branch |
| E | `tests/unit/test_e2e_failures.py` | 1 — Unit | none — built from its fields | New (CP-778). With `browsers_path_set=True`, the message names `PLAYWRIGHT_BROWSERS_PATH` as what chose the folder. With `False`, it says the folder is the default and names `PLAYWRIGHT_BROWSERS_PATH` as the setting that chooses another, and the two messages differ. In both cases it names `uv run playwright install webkit`, `uv run playwright install --with-deps webkit` and the folder given. New: `BrowserDidNotStart("WebKit", "<two-line error>")` names WebKit and ends with the error (CP-767). Each test asserts facts, never sentences, as the file's docstring says. `WebKitNotInstalled(Path("/f"), True)` joins the parametrized `test_every_harness_failure_is_a_leg_failure_and_an_app_error` (CP-780) |
| F | `tests/unit/test_e2e_webkit.py` | 1 — Unit | A hand-written stand-in for Playwright's entry point, handed to `WebKit(start_playwright=…)`. It is a callable whose `start()` gives a library with `webkit` (an `executable_path` and a recording `launch`) and `stop()`, a browser with `version`, `new_page()` and `close()`, and a page with `goto()` and `evaluate()`. Each records its calls and can raise `OSError` where a case says. A fake existence check is handed to `build_present`. The stand-ins import no Playwright | New:<br>(1) the launch is called with `headless=True`, and the case fails when the adapter passes `headless=False` or leaves it out (CP-776, shown red before green on the branch);<br>(2) `start` makes no call but the library start, the executable read, the existence check, the launch and `new_page`, so no container, socket or way across is reached (CP-755);<br>(3) `open(address)` hands `goto` the address unchanged (CP-756);<br>(4) `report()` hands `evaluate` a function wrapping `PROBE` and returns the `PageReport` of its three values, while `goto`'s response reports a different status that is never read (CP-754);<br>(5) `release()` is `"27.2 (playwright 1.65.2)"` from the stand-in's version and the release handed in (CP-771);<br>(6) `close()` closes the browser and stops the library, and a browser close raising `OSError` still stops it and raises nothing (CP-762);<br>(7) with the build absent, `start` raises `WebKitNotInstalled` whose `folder` is the parent of the `webkit-<n>` folder, with `browsers_path_set` passed through, and the launch is never called and the library is stopped (CP-766);<br>(8) a launch raising `OSError` gives `BrowserDidNotStart`, which names WebKit and ends with the error, and the library is stopped (CP-767);<br>(9) a library start raising `OSError` gives `BrowserDidNotStart` |
| G | `tests/architecture/test_e2e_no_fetch.py` | 6 — Architecture | none — the real harness, and planted modules under `tmp_path` through the shared reader | Remove `test_a_planted_safari_call_with_no_driver_path_fails`, `…_with_a_driver_path_passes`, `SAFARI_DRIVER_PATH_ARGUMENT`, `plant_the_harness_without_safaris_driver_path`, the two harness-copy tests and `test_a_planted_safari_with_no_driver_path_fails_the_driver_manager_check`. New failing cases (CP-774): `subprocess.run(["uv", "run", "playwright", "install", "webkit"])`, the same list with `install-deps`, `os.system("uv run playwright install webkit")`, and a call of `main` imported from `playwright.__main__`. New passing cases: a module whose only naming of `uv run playwright install webkit` is a string no call runs, and a planted `driver = Safari()`, which is no longer a finding (CP-773's example). The real tree still passes, every other existing case is unchanged, and the folder-with-no-module case still raises |
| H | `tests/architecture/test_e2e_no_skip.py` | 6 — Architecture | none — the real harness, and planted modules under `tmp_path` | `test_a_planted_skip_of_safari_off_macos_passes` becomes `…_fails`, asserting findings (CP-775's example). `test_a_planted_skip_that_is_not_safari_off_macos_fails` and `test_a_planted_skip_naming_safari_but_no_platform_check_fails` stay as failing cases, with their names and docstrings dropping the exception they bounded. The module docstring drops "The one thing let through …". The Firefox skip and every other case are unchanged, and the real tree passes |
| I | `tests/unit/test_e2e_legs.py` | 1 — Unit | checked mocks: `create_autospec(WebKit)` handed to `drive_webkit(webkit=…)`; `create_autospec(Session)` as the session it starts; `create_autospec(ReleaseLines)` as `releases` | `test_legs_for_a_mac_…` and `test_legs_for_a_machine_that_is_not_a_mac_…` become one test: `LEGS == [CHROME, FIREFOX, WEBKIT]`, with ids `["chrome", "firefox", "webkit"]`. `test_safari_calls_the_safari_driver_…` becomes `test_webkit_starts_through_its_adapter_and_never_the_engine_or_remote`: `webkit.start` is called once with nothing, and the release is recorded once as `("WebKit", <the session's release>)`. `drive_webkit` is handed no drivers and no engine, so it cannot reach them. New: `webkit.start` raising `WebKitNotInstalled` propagates and records nothing (CP-762's example). New: a failing body still closes the WebKit session once. `drivers_starting` drops its `drivers.safari` stub. Every container-leg test keeps every assertion (CP-761) |
| J | — | — | — | No test of its own: J is the composition root. M's runs exercise it, as the CP-783 run does |
| K | — | — | — | No new test. I's autospec of `Drivers` holds the new constructor, and the container-leg tests and `test_e2e_without_runtime.py` keep Chrome and Firefox as they are (CP-761) |
| L | `tests/unit/test_e2e_failures.py` | 1 — Unit | none | `test_a_safari_failure_always_names_safaridriver_enable_and_carries_the_error` and `SafariDidNotStart` leave the parametrized list (CP-764, CP-780) |
| M | `tests/integration/test_e2e_webkit_absent.py` | 2 — Integration | none — a real subprocess run of `tests/e2e/`, with `PLAYWRIGHT_BROWSERS_PATH` at an empty folder in `tmp_path` | New (CP-777). It fails unless at least one `webkit` test is collected and every one ends as an error at setup, nothing is skipped, xfailed or passed, and the report holds `uv run playwright install webkit`, the folder's absolute path and `PLAYWRIGHT_BROWSERS_PATH`. Chrome and Firefox are not selected. It is shown red before green on the branch |
| M | `tests/integration/test_e2e_collection.py` | 2 — Integration | none — a collect-only subprocess run | New (CP-759): collecting `tests/e2e/test_smoke.py` lists `test_the_first_page_opens[chrome]`, `[firefox]` and `[webkit]`, in that order and nothing else. The run makes no OS check, so it gives the same ids on Linux |

**What the change stops proving.**
- *Safari is left out off a Mac* (`test_legs_for_a_machine_that_is_not_a_mac_leave_out_safari`) — the
  clause is gone. No leg is conditional on the machine (TS-1), and I's `LEGS` test and M's
  collection case prove the opposite.
- *Safari starts through its driver and never the engine or Remote* — I's
  `test_webkit_starts_through_its_adapter_…` re-proves it for the third leg, and F's case (2) proves
  that the start reaches no container.
- *A Safari failure names `safaridriver --enable`* — the clause is gone (CP-764). E's tests and F's
  cases (7) and (8) prove what the WebKit failures name.
- *The QC-76 walk fails on a Safari with no driver path*, in both its findings and the
  driver-manager check — the clause is gone (CP-773). Its replacement is the install finding (G).
- *The QC-82 walk lets a Safari-off-macOS skip through* — the clause is reversed (CP-775), and H's
  case now asserts that it fails.
- *The release lines order Safari third* — D re-proves the order with WebKit third.
- *The dev group holds exactly four names* — A re-proves the rule with five.

**Spec Examples, mapped.**
- CP-748 and CP-750: A. CP-749: `uv lock --check` from the product root, at implementation and at
  the seal. CP-751: `git diff --quiet main -- .behave` at the seal. CP-752: `development-security`'s
  `uv audit --locked`.
- CP-753: F's module is the one importer. Checked by `grep -rlE '^\s*(import|from) playwright'
  tests/e2e` at the seal, and held from outside by B.
- CP-754: I and F (4). CP-755's window row: F (1) and the CP-783 run. CP-756: F (3), the existing
  `test_opening_the_root_path_…` and the QC-86 walk.
- CP-757's planted `HOME` row: the commit-time `<CORE>/tools/check_test_isolation.py`, whose pattern
  the spec verified. The QC-88 walk runs on the tree.
- CP-758: B. CP-759: M, plus the CP-759 `grep` at the seal. CP-760: J, read with `grep -n
  'selenium\|playwright' tests/e2e/conftest.py`, which may only match the names taken from
  `drivers.py` and `webkit.py`.
- CP-761: the seal's `git diff`, and the unchanged container-leg tests.
- CP-762: I and F (6). CP-763's "Chrome's image is not built" row is covered by
  `test_e2e_without_runtime.py`, which shows a container leg erroring at setup. The next leg
  starting fresh holds by the session-scoped fixture's one instance per param, and M shows the
  WebKit leg's own setup error.
- CP-764: L and the `grep` at the seal. CP-765: the architect's diff review.
- CP-766: E, F (7) and M. CP-767: E and F (8). CP-768: G and the network-off station.
- CP-769 to CP-772: D. CP-773 to CP-775: G and H. CP-776: F (1). CP-777: M. CP-778: E. CP-779: D.
  CP-780: E and L.
- CP-781: the seal's `git diff`. CP-782: G, H, the CP-759 `grep`, and the two diff reviews.
- CP-783: the owner's run at `development-implementation` and at the close. CP-784: the card.

**Rule-implied edges.**
- *An empty `PLAYWRIGHT_BROWSERS_PATH`* — E's `False` branch covers it, and J's read is what makes
  empty read as not set. The read sits in the composition root, which no unit test drives. It is
  checked by the code-integrity review and by the CP-783 run with the setting unset.
- *A build that is present but does not start* — F (8).
- *A library that does not start at all* — F (9).
- *A close of a browser already gone* — F (6).
- *A recorded browser outside the three legs* — D's `Opera` case.
- *A second record for one browser* — `test_a_second_record_for_a_browser_changes_nothing`,
  unchanged.
- *A module the Playwright walk cannot parse, and a walk that reads nothing* — B.

---

## Testing the change from outside the code

- The pin, the WebKit adapter, the three legs, the WebKit failures, the release lines, the
  re-aimed walks and the card's end-to-end run — reached through the browser way in that NFDR § 9
  records (`docs/nfdr.md`, `**Behave way in:** browser`): none of it. Every one of these behaviours
  lives in pytest's collection, output and exit status over the product's own test tree, in its
  manifest and in its lock, and none lives in a page the tracker serves. The browser way in opens the
  tracker's pages in headless Chromium through `.behave/`'s own Playwright, never through the
  harness's WebKit leg, and NFDR § 9 records that a Behave scenario is no evidence for the
  end-to-end layer's browsers. QA's record for this change reaches the same verdict
  (`qa_record.md`, *No reach*). So this change adds no scenario and asks QA for none.

---

## Records this change makes false

- `docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md`,
  § Consequences, the bullet "The harness, as read on 2026-11-23, does not meet this record yet."
  It says the `dev` group pins no `playwright`, that `tests/e2e/drivers.py` starts Safari through
  `/usr/bin/safaridriver`, and that `tests/e2e/legs.py` adds that leg on a Mac only. Once this change
  lands, the harness meets the record: `playwright==1.65.2` is pinned, `tests/e2e/webkit.py` drives
  the WebKit leg, and no Safari code remains. The bullet should record that the change
  `2026-11-23_webkit-leg` brought the harness to this record. The dated reading can stay as the
  record of what was read.

Read for this list:
- `docs/adr/`: the README, and ADR-0009 in full;
- `docs/nfdr.md`: § 1.2, QC-39, QC-40, QC-48, QC-74, QC-76, QC-82, QC-86, QC-87, QC-88, the § 9
  way-in line and § 10's table and its note;
- `docs/SDD.md`: § 3's heading and § 4 TS-1, with RN-33's paragraph on the harness;
- `docs/fdr.md`: through the spec's record gap, R-138 to R-140 and R-205 to R-208.

Nothing else in them goes false:
- NFDR version 26's *Inputs read* line, and SDD RN-33's "read 2026-11-23 in `tests/e2e/drivers.py`",
  are dated readings, and they stay true as the record of what was read.
- The FDR's instruction requirements bind the README, which the spec's record gap already hands
  on.

---

## Architect Review Notes

- **No part owns the harness (e):** No row of `docs/SDD.md` § 3 owns test code. The adapter, the
  port and the failure go in `tests/e2e/`, where NFDR § 9's layer-5 row, QC-74 and SDD § 4 TS-1 put
  the harness. The walks go in `tests/architecture/`, where § 9 puts layer 6. No § 1.2 import needs
  allowing. `failures.py` still imports `errors` for its single base, and nothing new imports a
  tracker part.
- **The cut (d):** Step 3 cuts one sub-job per affected module of § 1.2, and the test tree is not
  divided there. So the sub-jobs are files, each with the tests that hold it. `failures.py` carries
  two of them, E and L, because its addition lands early and its Safari removal waits on K. That
  cut is below file granularity, and the edge K → L is the one that forced it.
- **The port is a plain class in `pages.py`, and both session classes subclass it (b):** SDD § 4
  TS-1 and ADR-0009 put the two libraries "behind one port of the harness", and leave its form to
  this stage. The Python packet's `conventions.md` makes a port a plain class, never
  `typing.Protocol`, where no gate type-checks the code. The card's mypy reads only the tracker's
  six parts, not `tests/`. In a package of several modules, the class that touches the machine
  subclasses the port. The port sits in `pages.py` because both adapters already import
  `PageReport` from there, so subclassing adds no import edge and no cycle. Putting it in
  `legs.py` would cycle, because `legs.py` imports both adapters. The only seam lines that change
  are the `DrivenBrowser` and `_driving` annotations, and the WebKit leg's session goes through
  both (CP-761's measure).
- **`BrowserDidNotStart` is reused for WebKit's other start failures (b):** CP-767 asks for a
  failure that names WebKit, carries the library's error after a line of its own and derives from
  `LegDidNotStart`. The existing `BrowserDidNotStart(browser, error)` says exactly that, in words
  the Content Editor already wrote, so a second class would repeat it. CP-780's "the new failures"
  is then one class, `WebKitNotInstalled`, joining a list that already holds `BrowserDidNotStart`.
  Only that class's docstring widens.
- **The missing build is decided before the launch, from the path Playwright names (b):** CP-766
  needs the folder "as Playwright resolved it for this run". `webkit.executable_path` is the
  library's own resolution, after `PLAYWRIGHT_BROWSERS_PATH` or its default is applied. The browser
  folder is read off it by its `webkit-<revision>` ancestor (§ 4, F). That realizes CP-757's "never
  a path the harness writes" by construction, keeps the home-folder literals out of the harness,
  and never matches Playwright's error text. The existence check is handed in, because a unit may
  not reach the filesystem itself (`conventions.md`).
- **The WebKit line's shape lives in `releases.py` (b):** CP-771 fixes the line. `releases.py`
  owns the release lines' shapes, so it gains `release_with_library`, and the adapter composes its
  release with it. `ReleaseLines` and its hook stay as they are, and `DrivenBrowser.release` for
  WebKit carries the composed string, which `test_smoke.py`'s unchanged `assert browser.release`
  reads. CP-779's case then records WebKit the way the leg does, so the case goes red where the
  shape is missing.
- **The entry point passes through the composition root (a):** CP-754 keeps every value whose
  type comes from Playwright out of `conftest.py`. CP-760 has the root hand the adapter
  "Playwright's own entry point, which it takes from the adapter". The design follows CP-760, the
  narrower rule, as the root already does with Selenium's `Remote`. `sync_playwright` is named in
  the root and handed straight back. No Playwright type or value reaches `legs.py` or a test, and
  nothing in the root calls it.
- **A navigation failure in WebKit propagates (b):** Playwright's `goto` raises on a network
  failure, where Selenium's `get` leaves the browser on its error page. The adapter does not catch
  it. The smoke test then fails under `[webkit]` with the library's error, which CP-782 asks for: a
  differing WebKit behaviour is surfaced as a failure, not hidden. It is not turned into a
  `page_opened()` of `False`, which would also fail but would hide the cause.
- **The install finding resolves its process calls through the module's imports (b):** CP-774
  closes "a call that starts a process" to named standard-library functions. Matching them by last
  name, as the build-script finding does, would make `execute_script` an `exec*` call. So the
  install finding resolves each call to `subprocess.<f>` or `os.<f>` first, which realizes the
  closed set by construction. The build-script finding keeps its own wider set unchanged, so
  nothing it fails on today changes (CP-773).
- **The adapter's unit test uses hand-written stand-ins (b):** a checked mock needs the class it
  checks, and `create_autospec` on Playwright's classes would import `playwright` into
  `tests/unit/`, which CP-758 and CP-754 forbid. So F's test hands in a stand-in that imports
  nothing from the library. The Playwright-`Error` half of the caught pair is the same `except`
  clause the `OSError` cases go through. Whether the pair names Playwright's `Error` is read in the
  diff, because no unit test may name that type.
- **QC-74 — the review this stage owns, performed (verdict: holds):** After this change, every
  route by which a test could reach a browser library is closed:
  - Playwright is imported by `tests/e2e/webkit.py` alone, and Selenium by `tests/e2e/drivers.py`
    alone. B's walk holds both from outside, and CP-753's `grep` holds the one-module half.
  - The legs see a `BrowserSession`, and a test sees only a `DrivenBrowser` from the `browser`
    fixture.
  - No signature on either adapter's surface names a library type.

  Replacing Playwright touches `webkit.py` and the two names the composition root takes from it,
  and nothing above it. Replacing Selenium is as it was. `test_smoke.py` names none of them. A
  planted test that imports `playwright.sync_api` and drives its own page breaks this review, and
  it is a code-integrity finding.
- **QC-40 — the version choice and every review (verdict: holds; the package-feed moment still
  owed; the vendors' posts not read):**
  - **The version.** PyPI on 2026-11-23 listed `playwright` 1.65.2 as the latest release, uploaded
    2026-11-14, not yanked, `requires_python >=3.10`. OSV's query for PyPI `playwright` 1.65.2
    returned no advisory.
  - **The lock and the audit.** In a disposable clone at this branch's tip, with the pin added and
    `uv lock` run, the lock resolved 32 packages and added `greenlet` 3.5.6 and `playwright` 1.65.2.
    `uv lock --check` exited 0. `uv audit --locked` from the product root found no known
    vulnerabilities and no adverse project statuses in 31 packages, and `uv audit --locked
    --project .behave` found the same in 16 packages.
  - **The browser build.** The pin moves the suite's browser build to WebKit 27.2, revision 2388
    (2251 on macOS 14), as read from the release's `browsers.json`. Because 1.65.2 is the newest
    release, no later pin could move it. This review did not read Apple's or WebKit's security
    releases, nor the Chrome and Firefox release lines of a last end-to-end run against each
    vendor's current release. `.behave/`'s pin is unchanged, and RN-20's dated exception for it
    stands.
  - **The package feed.** The repository that holds tracker17 answered the Dependabot alerts
    endpoint with "Dependabot alerts are disabled for this repository" (HTTP 403), and the
    dependency graph was not read. So the feed is down, the moment stays owed, and by tracker17's
    QC-40 no discrepancy is raised.
- **QC-12 — nothing unpaid-for (verdict: holds):** each new module is paid for by a record. The
  adapter is paid for by ADR-0009's Decision and SDD § 4 TS-1, "Each library has one adapter
  module". The port is paid for by TS-1's "one port". The new failure is paid for by QC-82 and
  RT-4. The new tests are paid for by the spec's CP-776 to CP-779 and CP-759. Nothing else is
  added.
- **QC-41 — no secret (verdict: holds):** the adapter asks for no account, key or credential, and
  reads none.
- **QC-60 — Python 3.11 (verdict: holds):** `playwright` 1.65.2 requires Python 3.10 or later, and
  § 4 uses nothing past 3.11's standard library (`importlib.metadata`, `pathlib`).
- **The other reviews delegated to this stage do not apply here:**
  - QC-48's and QC-80's, because no test added here reads the clock or bars the tracker's speed.
    The adapter adds no wait of its own, and Playwright's navigation bound is the library's.
  - QC-87's, and QC-1's review of a change that touches `images/`, because no build definition,
    build command or file under `images/` changes.
  - QC-39's `.behave` lock review, because `.behave/pyproject.toml` and `.behave/uv.lock` do not
    change.
  - QC-27's, QC-23's, QC-70's and QC-73's, because nothing under `web/` changes.
  - QC-25's, QC-26's and QC-46's, because nothing in `persistence` or the saved data changes.
- **Not a records defect — the instructions' WebKit step:** FDR R-138 to R-140 and R-205 to R-208
  have the instructions name the setup step that `WebKitNotInstalled` names. The step is not in the
  README yet, and the request rules the README out. The failure names the command itself
  (CP-766), so nothing this change adds needs the README, and no record contradicts another. The
  spec's record gap in `deferred_decisions.md` stands as written, and this run adds no entry to it.
- **Packets read (d):** Pre-flight reads every concern file each resolved packet routes. The
  JavaScript and Shell routers were opened. Their concern files were not read, because this change
  writes no `.js`, `.mjs`, `.cjs` or shell file. `PROBE` is a string in a Python module, which the
  browser runs, not a file the JavaScript packet claims. The Python packet binds every module here:
  - every collaborator is handed in, and `conftest.py` is the one place one is built;
  - the new failure derives from the single base;
  - several collaborators arrive keyword-only, with no default;
  - the new modules carry no `__version__`, as no test-tree module does.

  No packet line is in conflict with the design, so no packet departure is handed on.
- **QA was not asked:** QA's record for this change found no reach, and wrote no scenarios to change.
