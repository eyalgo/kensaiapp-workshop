# Change Design — tracker17's four end-to-end test files, carried into tracker18 and run in Chrome, Firefox and headless WebKit

**Date:** 2026-11-23
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** yes — the end-to-end run's lines in the terminal: the message when a test's own tracker ends or writes no first line in time; the message when no port could be found for a test's own tracker; the message when a test's own tracker does not stop after it is sent the signal Ctrl-C sends; the message when a test step finds no element, or more than one, where it needs exactly one, with the words that say what the step looked for; the message when a test waits past its bound, a new page that never finished loading included; the message when a test asks the browser to open an address that is not a running tracker the run started; and the start-command test's message when it cannot hold the tracker's address
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build spans eighteen sub-jobs across the harness's modules, its two adapters, its own tests at layers 1, 2 and 6 and the four carried files at layer 5, with ordering edges and one atomic landing that a plan has to sequence.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, every concern file it routes read, with `testing_python.md` and `testing_doctrine.md` for its testing concern; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, and no `.js`, `.mjs` or `.cjs` file changes, so its concern files bind nothing here (Architect Review Notes, *Packets read*); Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, and no `.sh` file changes (same note)

Every path below is written from the product root, `products/tracker18/`, as the spec writes it.
"tracker17's file" and "tracker17's test" mean what the spec's Change Summary says they mean. A
*leg*, its *id* and the *base* (`6f234969`) are the spec's.

---

## 1. Change Summary

The end-to-end layer gains the four carried files, `tests/e2e/test_first_project.py` (10 tests),
`test_tasks.py` (5), `test_unreadable_data.py` (1) and `test_start_command.py` (1), and the harness
gains what they need, in all three legs. A test gets a tracker of its own, started by `main.start`
through the harness's child program on a loopback port the harness picks, never 8018 and never one
an earlier test of the run used, over a location the test chooses. A registry of the ports of the
trackers the run started is what the way across now forwards to, so Chrome and Firefox reach each
test's tracker and still nothing else. The harness's one port, `BrowserSession`, gains the steps
the carried tests take, each named in tracker17's terms and none naming Selenium or Playwright:
finding an element by selector, role and name, or label; reading text, values, attributes,
properties, styles, focus, the accessible description and the page's own loads; filling, typing and
pressing keys; clicking; and marking the document so the next page can be told from it. The
Selenium adapter (`drivers.py`) and the WebKit adapter (`webkit.py`) each implement every one of
them, and remain the only modules that import their library. `DrivenBrowser` composes them into the
carried tests' steps and bounded expectations, with one wait loop, one bound and a clock handed in,
so no step or wait differs by leg. The tracker's own code, `images/`, `test_smoke.py`, the run's own
tracker, the legs, the release lines and every existing failure message are unchanged.

---

## 2. Blast Radius

`docs/SDD.md` § 3's parts table places the tracker's code, and no part owns test code: `tests/` sits
in the root unit's frame. Every new piece of logic here is harness logic, placed under `tests/e2e/`
by NFDR QC-74 (Architect Review Notes, *Where the logic goes*). `docs/nfdr.md` § 1.2's import graph
is the product parts', and nothing in it changes.

| Module | Status | What changes |
|---|---|---|
| `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` | Unchanged | — (CP-815) |
| `images/` | Unchanged | — (CP-815) |
| `tests/e2e/tracker_ports.py` | New | `TrackerPorts`, the registry of the ports of the trackers the run started, open or closed; `loopback_port()`, which asks the machine for a free loopback port; `split_address`, the one reading of a loopback tracker address |
| `tests/e2e/way_across.py` | Modified (modified signature) | `way_across(ports)` takes the registry in place of one port, forwards a request for any port open in it when the request arrives, and refuses every other target as today |
| `tests/e2e/tracker_child.py` | Modified | takes an optional port after the location, `0` when absent, so the run's own tracker starts exactly as today |
| `tests/e2e/failures.py` | Modified | six new named failures for a test's own tracker and for a page step (§ 3 D) |
| `tests/e2e/tracker.py` | Modified | `StartedTracker`, one test's tracker, and `Trackers`, which starts them and stops those still running; `RunningTracker`, `running_tracker` and `READY_LINE` unchanged |
| `tests/e2e/targets.py` | New | `Target`, the library-free description of the element a step looks for: a selector, a role and name, or a label, optionally inside another target |
| `tests/e2e/matching.py` | New | the text comparisons of tracker17's checks: the whitespace normalisation its matchers applied, and its non-exact name match |
| `tests/e2e/waiting.py` | New | `Clock`, the plain port and adapter for the time and a pause; `WAIT_BOUND_SECONDS`, the one bound; `wait_until`, the one bounded wait every leg's steps go through |
| `tests/e2e/pages.py` | Modified (modified port) | `BrowserSession`, the harness's one port, gains the step methods of § 3 I; `PageLoads` and `ReportedLoads`, the page's own loads as plain values; the in-page scripts both adapters run. `PROBE`, `PageReport` and `page_opened` unchanged |
| `tests/e2e/drivers.py` | Modified | `Session` implements every new port method through Selenium and bounds page loads; still the only module importing Selenium |
| `tests/e2e/webkit.py` | Modified | `WebKitSession` implements every new port method through Playwright, bounds page loads and records the page's loads from the library's events; still the only module importing Playwright. `WebKit.start` and its failures unchanged |
| `tests/e2e/legs.py` | Modified (modified signature) | `DrivenBrowser` gains the carried tests' steps and bounded expectations, and takes the registry and the clock; `drive_in_container` and `drive_webkit` take both and hand them on |
| `tests/e2e/conftest.py` | Modified | the run's tracker fixture is renamed `runs_tracker` and opens its port in the registry; new fixtures `tracker_ports`, `clock`, `trackers`, `location` and `tracker` |
| `tests/e2e/test_first_project.py` | New | ten of tracker17's eleven tests, all but `test_an_address_with_no_project_shows_the_not_found_page` (CP-805) |
| `tests/e2e/test_tasks.py` | New | tracker17's five tests |
| `tests/e2e/test_unreadable_data.py` | New | tracker17's one test |
| `tests/e2e/test_start_command.py` | New | tracker17's one test, on `127.0.0.1:8018`, run from a copy of the product's code the test makes (CP-811, CP-812) |
| `tests/integration/test_e2e_without_runtime.py` | Modified | `test_neither_leg_is_skipped_when_nothing_listens` counts one error for each Chrome and Firefox test the run collects, in place of exactly 2 (CP-816) |
| `tests/e2e/test_smoke.py` | Unchanged | — (CP-814) |
| `tests/e2e/containers.py`, `runtime.py`, `releases.py` | Unchanged | — |
| `pyproject.toml`, `uv.lock` | Unchanged | no dependency added: every name the two adapters use ships in the pinned `selenium==4.53.0` and `playwright==1.65.2` (CP-823) |

**Transitive blast radius.** `way_across`'s signature has one caller, `legs.drive_in_container`,
and through it the root's `browser` fixture, and two test modules,
`tests/integration/test_e2e_way_across.py` and `tests/unit/test_e2e_legs.py`. `DrivenBrowser`'s
constructor, `drive_in_container` and `drive_webkit` have one caller each outside `legs.py`, the
root, and one test module, `tests/unit/test_e2e_legs.py`. `BrowserSession` gains methods its two
subclasses implement, and `WebKitSession`'s construction now subscribes to the page's events and
sets its timeouts, which `tests/unit/test_e2e_webkit.py`'s stand-ins must answer. All are in § 3
and § 5. The walks under `tests/architecture/` read the new files without change.

---

## 3. Sub-jobs

One sub-job per module (Architect Review Notes, *The cut*). Every signature below names no
Selenium or Playwright type.

### Sub-job A — `tests/e2e/tracker_ports.py` (new)
**Scope:** the registry, the port probe and the address reading, and nothing else.
**Exposes:**
- `class TrackerPorts` — `open(port: int) -> None`, `close(port: int) -> None`,
  `is_open(port: int) -> bool`, `was_used(port: int) -> bool`. A port once opened stays used after it
  is closed. Safe to read from the way across's threads while a test writes it.
- `loopback_port() -> int` — a port the machine reports free on `127.0.0.1` at the moment asked.
- `split_address(address: str) -> tuple[int, str] | None` — the port of an address that begins
  `http://127.0.0.1:`, then digits, then nothing or `/…` or `?…`, with what follows the origin; `None`
  for any other address, a port above 65535 included.
- `OPERATORS_PORT = 8018`, the port no test tracker takes, and `LOOPBACK = "127.0.0.1"`.
**Depends on:** none

### Sub-job B — `tests/e2e/way_across.py`
**Scope:** what the proxy forwards to. The request-line rewrite, the dropped headers, `Connection:
close`, the refusal's bytes, the relay and the block's cleanup stay as they are.
**Exposes:** `way_across(ports: TrackerPorts) -> Iterator[int]`, a context manager yielding the
proxy's own port. A request whose target `split_address` reads, at a port `ports.is_open` when the
request's head has arrived, is forwarded to `127.0.0.1:<port>` in origin form. Every other target is
answered with today's refusal.
**Depends on:** Sub-job A (`TrackerPorts.is_open`, `split_address`)

### Sub-job C — `tests/e2e/tracker_child.py`
**Scope:** the optional port.
**Exposes:** `python -B -m tests.e2e.tracker_child <location> [<port>]` starts `main.start` on
`("127.0.0.1", <port>)`, `<port>` `0` when absent, at the location.
**Depends on:** none

### Sub-job D — `tests/e2e/failures.py`
**Scope:** six new failures, each deriving from `errors.AppError` directly (none is a leg that could
not start, so none derives from `LegDidNotStart`), each composing its message from its fields in the
words `change_text.md` gives. The existing failures, their words and their bases are unchanged.
**Exposes:**
- `TrackerWroteNoFirstLine(output: str)` — a test's own tracker ended, or wrote no whole first line
  within the bound; `output` is what it wrote on both streams.
- `NoPortForTracker()` — every port the probe offered within its tries was 8018 or one the run had
  used; no tracker was started.
- `TrackerDidNotStop(address: str, seconds: float)` — a test's own tracker was still running when the
  bound after its SIGINT passed, and was killed.
- `NotOnPage(target: str, count: int)` — a step that reads or acts on one element found `count` for
  the target described, `0` or more than one.
- `WaitedPastBound(expected: str, seconds: float)` — a wait whose condition did not hold within its
  bound; `expected` says what was waited for, a new page after a step and a page load included.
- `NotATrackerAddress(address: str)` — a test asked the browser to open an address that is not at
  `127.0.0.1` and the port of a tracker open in the registry.
**Depends on:** none

### Sub-job E — `tests/e2e/tracker.py`
**Scope:** a test's own tracker. `RunningTracker`, `running_tracker`, `READY_LINE` and the run's
tracker's command line stay as they are (CP-814).
**Exposes:**
- `class StartedTracker` — `host: str` (always `"127.0.0.1"`), `port: int`, `location: Path`,
  `first_line: str` (the first line the tracker wrote to standard output, without its line break,
  whatever it says); `address` (`http://127.0.0.1:<port>`, no trailing `/`); `saved_file`
  (`location / "tracker.json"`); `stop() -> tuple[int, str]`, which sends SIGINT and returns the exit
  status and everything the tracker wrote to its error stream, closes its port in the registry
  however the tracker ended, and raises `TrackerDidNotStop` past the bound, after the kill.
- `class Trackers` — `Trackers(*, launch, python, product_root, ports, probe_port)`, each required
  and none defaulted; `start(location: Path) -> StartedTracker`, which picks a port with
  `probe_port` that is neither `OPERATORS_PORT` nor `ports.was_used`, starts the child on it, reads the
  first line within the bound, opens the port in the registry, and raises `TrackerWroteNoFirstLine`
  when no whole first line comes, or `NoPortForTracker`, with no child started, when the tries run
  out; `stop_all() -> None`, which stops every tracker it started that is still running.
**Depends on:** Sub-job A (`TrackerPorts`, `OPERATORS_PORT`), Sub-job C (the port argument), Sub-job
D (`TrackerWroteNoFirstLine`, `NoPortForTracker`, `TrackerDidNotStop`)

### Sub-job F — `tests/e2e/targets.py` (new)
**Scope:** the description of an element a step looks for. No lookup happens here.
**Exposes:** a frozen `Target` with `kind`, `text`, `role` and `scope`, built only by
`css(selector: str)`, `role(role: str, name: str)` (for `button` and `link`, the two roles the
carried tests look up; any other raises `ValueError`) and `label(text: str)`;
`Target.within(scope: Target) -> Target`; `Target.candidates -> tuple[str, ...]`, the selectors of
the elements that can be the target before a browser narrows them; `Target.describe() -> str`, the
target in the words `change_text.md` gives for a failure message, its scope read outward; the kind
constants `CSS`, `ROLE`, `LABEL`.
**Depends on:** none

### Sub-job G — `tests/e2e/matching.py` (new)
**Scope:** pure text comparisons, no browser.
**Exposes:** `normalized(text: str) -> str`; `has_text(actual: str, expected: str) -> bool` (equal
once both are normalised); `contains_text(actual: str, expected: str) -> bool` (contains, once both
are normalised); `name_matches(name: str, wanted: str) -> bool` (contains, once both are normalised
and case is ignored).
**Depends on:** none

### Sub-job H — `tests/e2e/waiting.py` (new)
**Scope:** the one bound, the one wait loop and the clock it reads.
**Exposes:**
- `WAIT_BOUND_SECONDS = 15` and `WAIT_POLL_SECONDS`, the pause between two tries.
- `class Clock` — a plain class, port by its methods and adapter by its bodies:
  `now() -> float` (a monotonic reading, in seconds) and `sleep(seconds: float) -> None`.
- `wait_until(condition: Callable[[], bool], expected: str, *, clock: Clock) -> None` — returns as
  soon as `condition()` is true; a `NotOnPage` raised by `condition()` counts as not yet, and any
  other error propagates; raises `WaitedPastBound(expected, WAIT_BOUND_SECONDS)` once the clock has
  passed the bound with the condition still not true.
**Depends on:** Sub-job D (`NotOnPage`, `WaitedPastBound`)

### Sub-job I — `tests/e2e/pages.py`
**Scope:** the port's new contract and the library-free values and scripts both adapters share.
`PROBE`, `PageReport`, `page_opened` and the four existing port methods stay as they are.
**Exposes:**
- `BrowserSession` gains, each raising `NotImplementedError` in the port and each implemented by
  both adapters, `t` being a `Target`:
  `reload() -> None`; `address() -> str` (the document's address); `title() -> str`;
  `content() -> str` (the document's markup as the browser serialises it);
  `count(t) -> int`; `texts(t) -> list[str]` (each match's text content, character for character);
  `rendered_texts(t) -> list[str]` (each match's rendered text);
  `dom_properties(t, name: str) -> list[object]` (each match's property);
  `value(t) -> str`; `dom_attribute(t, name: str) -> str | None` (the attribute as the markup wrote
  it); `computed_style(t, name: str) -> str`; `visible(t) -> bool`; `focused(t) -> bool` (the match
  is the document's focused element); `description(t) -> str` (its accessible description);
  `focused_property(name: str) -> object` (`None` when nothing has focus);
  `loads() -> PageLoads`;
  `fill(t, value: str) -> None`; `type_keys(t, text: str) -> None` (each character a key press);
  `press(t, key: str) -> None` (`"Enter"` or one character); `click(t) -> None`;
  `mark_document(mark: int) -> None`; `document_replaced(mark: int) -> bool` (true once the document
  the mark was set on is gone and the one that replaced it has finished loading; false, never an
  error, while the old document is still there or being torn down).
  The multi-element reads return one entry per match in document order. Every other method that
  takes `t` raises `NotOnPage(t.describe(), n)` unless exactly one element matches. `open` and
  `reload` raise `WaitedPastBound` when the page has not loaded within `WAIT_BOUND_SECONDS`.
- A frozen `PageLoads(document_status: int | None, answers: dict[str, int | None], failed:
  list[str])`, built by one pure constructor from what an adapter's browser reported: the
  document's own status, the status of each other load by its full address, the addresses the
  browser reported failed, and the addresses of the stylesheets, scripts and images the document
  names. `None` stands where the browser reported no status. `failed` is every address reported
  failed that has no answer, then every named resource with no load reported, each once.
  `PageLoads.from_probe(values)` builds it from `LOADS_PROBE`'s three lists.
- `class ReportedLoads` — the loads of the current document, fed from a library's events as plain
  values: `navigation_started() -> None` (forgets every earlier load), `answered(address: str,
  status: int, *, is_document: bool) -> None`, `failed(address: str) -> None`, and
  `loads(named: list[str]) -> PageLoads`.
- The in-page scripts, each written once as a script body that reads its element as `arguments[0]`
  and a handed value as `arguments[1]`: `DESCRIPTION_SCRIPT`, `VISIBLE_SCRIPT`, `FILL_SCRIPT`,
  `IS_FOCUSED_SCRIPT`, `FOCUSED_PROPERTY_SCRIPT`, `COMPUTED_STYLE_SCRIPT`, `PROPERTY_SCRIPT`,
  `MARK_SCRIPT`, `REPLACED_SCRIPT`, `LOADS_PROBE` and `NAMED_RESOURCES_SCRIPT`.
**Depends on:** Sub-job F (`Target`, in the port's signatures)

### Sub-job J — `tests/e2e/drivers.py`
**Scope:** `Session` implements every new port method. `Drivers`, the option builders,
`_wait_until_ready`, the exports, `open`, `report`, `release`, `close` and every failure conversion
stay as they are; `open` only gains the page-load bound.
**Exposes:** nothing beyond the port (§ 3 I). Every Selenium exception a new method meets leaves it
as a harness failure, or as `False` from `document_replaced`, so no Selenium type reaches `legs.py`.
**Depends on:** Sub-job D (`NotOnPage`, `WaitedPastBound`), Sub-job F (`Target`, `CSS`, `ROLE`,
`candidates`), Sub-job G (`name_matches`), Sub-job H (`WAIT_BOUND_SECONDS`), Sub-job I (the port,
the scripts, `PageLoads`)

### Sub-job K — `tests/e2e/webkit.py`
**Scope:** `WebKitSession` implements every new port method, bounds the page's waits, and records
the page's loads. `WebKit`, `browser_folder`, `start`'s failures and the order of its cleanup,
`open`, `report`, `release` and `close` stay as they are; `open` only gains the page-load bound.
**Exposes:** nothing beyond the port (§ 3 I). Every Playwright exception a new method meets leaves
it as a harness failure, or as `False` from `document_replaced`, so no Playwright type reaches
`legs.py`.
**Depends on:** Sub-job D, Sub-job F (`Target`, `CSS`, `ROLE`, `LABEL`), Sub-job H
(`WAIT_BOUND_SECONDS`), Sub-job I (the port, the scripts, `ReportedLoads`, `PageLoads`)

### Sub-job L — `tests/e2e/legs.py`
**Scope:** `DrivenBrowser`'s steps and expectations, and handing the registry and the clock
through. `Leg`, `ContainerLeg`, `CHROME`, `FIREFOX`, `WEBKIT`, `LEGS`, `_driving`'s order (release
recorded, then yield, then close) and `drive_in_container`'s order stay as they are.
**Exposes:**
- `DrivenBrowser(session: BrowserSession, *, tracker_port, tracker_ports, clock, release)`.
  `open(path)`, `page_opened()` and `release` are unchanged.
- `go(address)`, which raises `NotATrackerAddress`, opening nothing, for an address `split_address`
  does not read or whose port is not open in the registry, and otherwise opens it.
- Pass-throughs to the session: `reload`, `address`, `title`, `content`, `count`, `texts`, `value`,
  `computed_style`, `focused_property`, `loads`, `fill`, `type_keys` and `press`.
- One-element reads, each raising `NotOnPage` unless exactly one matches: `text(t) -> str` (text
  content), `rendered_text(t) -> str`, `attribute(t, name) -> str | None`, `property_of(t, name) ->
  object`, `is_focused(t) -> bool`; and `properties_of(t, name) -> list[object]`.
- `click_to_load(t)` and `press_to_load(t, key)`: mark the document with a mark no earlier step of
  this browser used, act, then wait through `wait_until` for `document_replaced(mark)`.
- Bounded expectations, each waiting through `wait_until` for tracker17's matcher to hold:
  `expect_text(t, expected)`, `expect_texts(t, expected: list[str])`, `expect_contains_text(t,
  expected)`, `expect_no_text(t, unexpected)`, `expect_count(t, n)`, `expect_value(t, value)`,
  `expect_focused(t)`, `expect_visible(t)` and `expect_description(t, expected)`.
- `drive_in_container(…, tracker_port, tracker_ports, clock)` hands `tracker_ports` to `way_across`
  and both to `DrivenBrowser`; `drive_webkit(*, webkit, releases, tracker_port, tracker_ports,
  clock)` hands both to `DrivenBrowser`.
No method reads the leg, the browser's name or its release.
**Depends on:** Sub-job A (`TrackerPorts`, `split_address`), Sub-job B (`way_across(ports)`), Sub-job
D, Sub-job F, Sub-job G (`has_text`, `contains_text`), Sub-job H (`Clock`, `wait_until`), Sub-job I
(every port method above, `PageLoads`)

### Sub-job M — `tests/e2e/conftest.py`
**Scope:** the fixtures. The legs, `DOCKER_HOST`, `PLAYWRIGHT_BROWSERS_PATH`, the drivers, the
WebKit adapter's construction, the release-line plugin binding and the browser fixture's parameters
and ids stay as they are.
**Exposes:** `tracker_ports` (session); `clock` (session, a `Clock`); `runs_tracker` (session,
today's `tracker`, renamed, opening its port in the registry once it is ready and closing it at the
end); `browser` (session, one parameter per leg, ids `chrome`, `firefox`, `webkit`, as today, now
with the registry and the clock); `trackers` (function: a `Trackers` built with `subprocess.Popen`,
`sys.executable`, `PRODUCT_ROOT`, the registry and `loopback_port`, whose `stop_all` runs when the
test ends, however it ended); `location` (function: `tmp_path / "data"`); `tracker` (function:
`trackers.start(location)`).
**Depends on:** Sub-job A, Sub-job B, Sub-job E (`Trackers`), Sub-job H (`Clock`), Sub-job L
(`drive_in_container`, `drive_webkit` with the registry and the clock)

### Sub-job N — `tests/e2e/test_first_project.py` (new)
**Scope:** tracker17's file of that name, less `test_an_address_with_no_project_shows_the_not_found_page`
(CP-805), with every check kept whole (CP-791 to CP-799) and the docstrings CP-821 asks for.
`test_the_first_output_is_the_ready_message_address_before_location` takes `tracker` alone, so it
runs once with no browser id; the other nine take `browser` and their tracker fixtures.
**Exposes:** nothing.
**Depends on:** Sub-job E, Sub-job F, Sub-job J, Sub-job K, Sub-job L, Sub-job M, Sub-job R

### Sub-job O — `tests/e2e/test_tasks.py` (new)
**Scope:** tracker17's five tests, each taking `browser` and `tracker`; ` - tracker17` becomes
` - tracker18` in the two page-title checks, and `, number 1 on the task list` is kept (CP-799).
**Exposes:** nothing.
**Depends on:** Sub-job E, Sub-job F, Sub-job J, Sub-job K, Sub-job L, Sub-job M, Sub-job R

### Sub-job P — `tests/e2e/test_unreadable_data.py` (new)
**Scope:** tracker17's one test, taking `browser`, `trackers` and `tmp_path`, with the three load
facts of CP-800 read from `browser.loads()`.
**Exposes:** nothing.
**Depends on:** Sub-job E, Sub-job F, Sub-job I (`PageLoads`), Sub-job J, Sub-job K, Sub-job L,
Sub-job M, Sub-job R

### Sub-job Q — `tests/e2e/test_start_command.py` (new)
**Scope:** tracker17's one test, on `127.0.0.1:8018`, with the start run from a copy of the
product's code the test makes, and the copy's `data/` compared before and after (CP-811, CP-812).
It takes no harness fixture but `tmp_path`, so it runs once with no browser id.
**Exposes:** nothing.
**Depends on:** none

### Sub-job R — `tests/integration/test_e2e_without_runtime.py`
**Scope:** `test_neither_leg_is_skipped_when_nothing_listens`'s count (CP-816). The file's other
test, its fixture and `run_the_legs` stay as they are.
**Exposes:** nothing.
**Depends on:** none

**Build sequence:**
```
Parallel start: A, C, D, F, G, Q, R
After A: B
After D: H
After F: I
After A + C + D: E
After D + F + G + H + I: J, K  [parallel]
After A + B + D + F + G + H + I: L
After A + B + E + H + L: M
After E + F + I + J + K + L + M + R: N, O, P  [parallel]
```

R comes before N, O and P because today's count of exactly 2 fails as soon as one more browser test
is in `tests/e2e/`, and R's count, read from the run's own collection, passes before and after them.

**Atomic-landing edge:** `B + L + M` — no green point between them: `way_across`'s one parameter
changes from a port to the registry, its only caller is `legs.drive_in_container`, and that
function's new `tracker_ports` and `clock` parameters, with `drive_webkit`'s and `DrivenBrowser`'s,
are supplied only by the root's `browser` fixture. Each of the three, landed alone, leaves a caller
passing what the callee no longer takes, and the card's end-to-end run fails in its smoke test.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `tracker_ports.py` | One lock guards two sets, the open ports and the ports ever opened. `loopback_port` binds a socket to `("127.0.0.1", 0)`, reads the port the machine gave it, and closes it; it is the adapter, and the root hands it in. `split_address` checks a literal prefix constant beginning `http://127.0.0.1:` and then a full match of digits followed by nothing or by `/` or `?`, so QC-86's walk reads a loopback host. |
| B — `way_across.py` | The allowed-origin test becomes `split_address` on the request target, read once per request when its head has arrived, and the registry's `is_open` on its port; forward to that port. |
| C — `tracker_child.py` | None |
| D — `failures.py` | None |
| E — `tracker.py` | Launch `[python, "-B", "-m", CHILD_MODULE, str(location), str(port)]` from `product_root`, with standard output and the error stream on separate pipes, so `first_line` is standard output's first line and `stop` returns the error stream alone, as tracker17's `stop` did. Reuse today's bounded first-line read, and a shared stop that sends the signal, waits within the bound and kills past it, reporting whether it killed; the run's own tracker keeps calling it as today. Build `address` from a literal beginning `http://127.0.0.1:` and the port, never from `host`: QC-86's walk fails an f-string address whose head is only `http://`. The port choice loops on `probe_port` while the answer is 8018 or already used, with a bounded number of tries. |
| F — `targets.py` | The candidates for `button` are `button`, `input` of type `button`, `submit`, `reset` or `image`, and `[role=button]`; for `link`, `a[href]`, `area[href]` and `[role=link]`; for a label, `input`, `select`, `textarea` and `[role=textbox]`. They are what the Selenium adapter narrows by the browser's computed role and label. |
| G — `matching.py` | `normalized` is Playwright's string-matcher normalisation, the one tracker17's `to_have_text`, `to_contain_text` and `to_have_accessible_description` applied to both sides: drop zero-width spaces, trim, and turn each run of whitespace into one space. `name_matches` is Playwright's non-exact `get_by_role` and `get_by_label` name match: normalised, case ignored, contained. |
| H — `waiting.py` | Read the deadline from the clock once, before the first try; try, then pause `WAIT_POLL_SECONDS`, until the condition holds or the clock has passed the deadline. A try is always made before the bound is judged, so a condition already true never waits. `Clock`'s two bodies are `time.monotonic` and `time.sleep`. |
| I — `pages.py` | **Loads:** `LOADS_PROBE` reads the browser's own Navigation Timing and Resource Timing entries (`performance.getEntriesByType('navigation')` and `('resource')`) with each `responseStatus`, never a second request (CP-800), plus the addresses of every `link[href]`, `script[src]` and `img[src]` the document names; `NAMED_RESOURCES_SCRIPT` is that last list alone. A `responseStatus` the browser does not report is `None`, never `0` and never a pass; a timing entry with status `0` is a reported failure. **Description:** compute it in the page as W3C *Accessible Name and Description Computation 1.2* § 4.3 does for a description, as Playwright's injected script did for tracker17: `aria-describedby`'s referenced elements, each by its text alternative, hidden ones included because they are referenced, joined by a space; else `aria-description`; else `title` when it did not give the name; flattened as that computation flattens it. **Visible:** Playwright's rule, a non-empty bounding box and a computed `visibility` other than `hidden`. **Fill:** focus the element, set its value through the element type's own `value` setter, then dispatch bubbling `input` and `change` events, so the field holds exactly the value given, the empty value included (CP-794). **Mark:** `MARK_SCRIPT` sets one property of the page's global object to the mark; `REPLACED_SCRIPT` is true when that property does not hold the mark and `document.readyState` is `complete`. A new document has a new global object, so the property is gone from it. **Focused property, computed style, property:** read off `document.activeElement` (or `null`), `getComputedStyle(element).getPropertyValue(name)` and `element[name]`. |
| J — `drivers.py` | **Finding:** resolve the `Target` on every call, never keep an element across a step: `css` by `find_elements` with the CSS strategy, inside each match of its scope; `role` and `label` take the target's candidates and keep those the browser displays whose computed role (`aria_role`) equals the role, for `role`, and whose computed label (`accessible_name`) satisfies `name_matches`. A stale element is looked for again once, then counts as none found. **Reading:** text content through the element's `textContent` property and rendered text through `innerText`, both unchanged (CP-792); an attribute through `get_dom_attribute`, never `get_attribute`, which returns a property where one exists; the in-page reads through `execute_script` with the shared scripts. **Typing and keys:** Element Send Keys (`send_keys` on the element) for typed characters and for a key pressed in a field or on a control: it focuses the element, puts the caret at the end of an editable value and sends each character as a key press, so `maxlength` and the form's own Enter act (CP-794); map `"Enter"` to Selenium's Enter key and pass one character through. **Fill:** `FILL_SCRIPT`. **Bound:** set the session's page-load and script timeouts to `WAIT_BOUND_SECONDS` once, when the `Session` is made, and turn a page-load timeout in `open` or `reload` into `WaitedPastBound`. **Replaced:** `document_replaced` runs `REPLACED_SCRIPT`; a script error raised because the document is being torn down reads as `False`. |
| K — `webkit.py` | **Finding:** build a Playwright locator from the `Target` on every call, from the page or from the scope's own locator: `css` by `locator(selector)`, `role` by `get_by_role(role, name=…, exact=False)`, `label` by `get_by_label(text, exact=False)`, both of the last two narrowed to visible elements, which is tracker17's own lookup. A one-element method reads the locator's `count()` first and raises `NotOnPage` unless it is 1, then acts on the locator. **Reading:** `evaluate_all` over the locator for the multi-element reads, and `evaluate` for the one-element in-page reads, each with the shared scripts wrapped as a regular `function () { … }` so the script's `arguments` reaches the element and the handed value; `get_attribute` for the attribute as written; `input_value` for a value. **Typing and keys:** the library's own `fill`, `press_sequentially` and `press`, tracker17's own steps; `click` for a click. **Bound:** set the page's default timeout and default navigation timeout to `WAIT_BOUND_SECONDS` in milliseconds when the session is made, and turn the library's timeout error into `WaitedPastBound`. **Loads:** when the session is made, subscribe to the page's `request`, `response` and `requestfailed` events and feed a `ReportedLoads`: a navigation request of the page's main frame starts a new document, a response is an answer (the document's own when it answers that navigation), a failed request is a reported failure; `loads()` hands it `NAMED_RESOURCES_SCRIPT`'s list. Measured on 2026-11-23 with the build `playwright==1.65.2` bundles (WebKit 27.2): no `responseStatus` on either timing entry type, so the timing entries cannot serve this leg, and a stylesheet answered 404 is reported both as a response with status 404 and as a failed request (Architect Review Notes, *WebKit's loads*). **Replaced:** `document_replaced` evaluates `REPLACED_SCRIPT`; the library's error for an execution context the navigation destroyed reads as `False`. |
| L — `legs.py` | Each `expect_…` hands `wait_until` a condition that re-reads the page through the session and applies tracker17's matcher: `expect_text` is `has_text` on the one match's text content, `expect_texts` the same match count and `has_text` pair by pair in document order, `expect_contains_text` and `expect_no_text` `contains_text` on the one match's text content, `expect_value` exact equality, `expect_description` `has_text`. The mark for `click_to_load` and `press_to_load` is the next value of a counter the `DrivenBrowser` keeps. `go` checks the address with `split_address` and `TrackerPorts.is_open` before opening it. |
| M — `conftest.py` | None |
| N — `test_first_project.py` | Carry each step in tracker17's order. Every tracker17 click or Enter that loads a page becomes `click_to_load` or `press_to_load`, whether or not tracker17 followed it with `wait_for_load_state`, because Playwright's click itself waits for the navigation it starts. `page.goto(address)` becomes `browser.go(address)`. `==` on `text_content()` stays `==` on `text`; `to_have_text` becomes `expect_text`, `to_contain_text` `expect_contains_text`, `inner_text()` `rendered_text`, `evaluate_all` of a property `properties_of`. The hand-built request is a standard-library HTTP connection to `127.0.0.1` and the tracker's port from the test process, with the form URL-encoded in UTF-8, `Content-Type: application/x-www-form-urlencoded`, and the explicit `Host` and `Sec-Fetch-Site: same-origin` headers (an explicit `Host` stops the library adding its own); the library follows no redirect, so the 303 and its `Location` are read as answered (CP-801). Each docstring names the tracker18 SRS requirements and acceptance criteria the test checks, read in tracker18's SRS, and QC-36 and QC-55 where CP-824 names them; no `CP-` identifier, and no gloss tracker18's SRS does not state (CP-821). |
| O — `test_tasks.py` | As N: steps in tracker17's order, the loading steps as `…_to_load`, and the two page-title checks expecting ` - tracker18`. The module docstring's NFR-4 gloss is written as tracker18's SRS states NFR-4, or dropped (CP-821). |
| P — `test_unreadable_data.py` | Read `browser.loads()` once, after `go` has returned for `/`, and make tracker17's checks in tracker17's order: the document's status, the heading, the location, no control, no failed load, `/style.css`'s answer by its full address, the stop, the damaged file's bytes. |
| Q — `test_start_command.py` | Copy `main.py`, `errors.py`, `domain/`, `application/`, `persistence/` and `web/` from the product root into a folder under `tmp_path`, leaving out `__pycache__`; run `[sys.executable, "main.py"]` there with tracker17's capture and timeout, while holding `127.0.0.1:8018` as tracker17's test holds `8017`. The saved-data location the copy's start uses is the copy's own `data/`, because the product works it out from where its code is (`persistence/saved_data.py`'s `DEFAULT_LOCATION`), so the test records that folder before and after. |
| R — `test_e2e_without_runtime.py` | Count the ids a `--collect-only -q` run of the same folder with the same selection lists, through the same `pytester` run shape, and assert the errors equal that count, with no skip and no pass. |

---

## 5. Test Additions

**Retired assertions.** One: `test_neither_leg_is_skipped_when_nothing_listens`'s
`errors == 2`. Its clause, one error for each selected browser test and none skipped or passed, is
re-proved by row T19 with the count read from the run's own collection. The way-across tests and the
legs tests that hand in one port keep every assertion and hand in a registry holding that port. The
clause "the way across forwards to the one tracker and refuses every other target" becomes "forwards
to each open tracker port and refuses every other target"; its refusal half is re-proved by the
existing refusal tests, and row T3 proves the widened half and a closed port's refusal.

| Row | Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|---|
| T1 | A | `tests/unit/test_e2e_tracker_ports.py` (new) | 1 — Unit | none | An opened port is open and used; a closed port is not open and is still used; a port never opened is neither; closing one port leaves another open. `split_address` reads the port and the rest of `http://127.0.0.1:<port>`, `…/`, `…/x?y` and `…?y`, and gives `None` for `localhost`, another host, another scheme, no digits, text straight after the digits and a port above 65535. |
| T2 | A | `tests/integration/test_e2e_tracker_ports.py` (new) | 2 — Integration | none — a real loopback socket | `loopback_port()` returns a port other than 0 that a test can bind on `127.0.0.1`. |
| T3 | B | `tests/integration/test_e2e_way_across.py` | 2 — Integration | none — the real proxy and recording servers on loopback | Modify the existing tests to hand `way_across` a registry holding the recording server's port; assertions unchanged. Add: a request for a second port open in the registry reaches that port's server with the `Host` the browser wrote; a request for a port closed in the registry is refused with no body and its server sees nothing; a port opened after the proxy started is forwarded to. |
| T4 | C, E | `tests/integration/test_e2e_tracker.py` | 2 — Integration | `probe_port`: a checked mock of `loopback_port` (`create_autospec`) where a row says so; `launch`: the real process start, with a program the test wrote for the two rows that need a child other than the tracker; otherwise none — a real child, a location in `tmp_path` | Keep the tests of the run's own tracker unchanged (CP-814). Add for `Trackers`: a started tracker answers at `address` on its own port, not 8018; `first_line` is the ready line, naming `address` before `location`, neither ending in `/`, and `saved_file` is `location/tracker.json`; over a location holding a damaged `tracker.json` the start does not raise and `first_line` is the unreadable-data line; `stop()` returns `(0, "")` and closes the port in the registry; a second tracker starts over the same location after the first stopped; `stop_all()` stops a tracker still running and closes its port; with the probe answering 8018, then a used port, then a free one, the tracker listens on the free one; with the probe answering only 8018, `NoPortForTracker` is raised and no child starts; a child that writes no line raises `TrackerWroteNoFirstLine` carrying what it wrote; a program that prints a first line and ignores SIGINT makes `stop()` raise `TrackerDidNotStop` once the bound has passed, and is no longer running. |
| T5 | D | `tests/unit/test_e2e_failures.py` | 1 — Unit | none | Each new failure derives from `AppError` and not from `LegDidNotStart`, and its message is composed from its fields in `change_text.md`'s words, each of its forms included. |
| T6 | F | `tests/unit/test_e2e_targets.py` (new) | 1 — Unit | none | Each constructor's target; `role` refuses a role other than `button` and `link`; `within` keeps both; `describe` names the selector, the role and name, or the label, and its scope, in `change_text.md`'s words; `candidates` for each kind. |
| T7 | G | `tests/unit/test_e2e_matching.py` (new) | 1 — Unit | none | `normalized` trims, collapses spaces, tabs and line breaks to one space, and drops zero-width spaces; `has_text("  Alpha  ", "Alpha")` holds and `has_text("Alpha", "alpha")` does not; `contains_text` both ways; `name_matches` ignores case and accepts a contained name, and refuses one that is not contained. |
| T8 | H | `tests/unit/test_e2e_waiting.py` (new) | 1 — Unit | `clock`: a checked mock of `Clock` (`create_autospec(Clock, spec_set=True, instance=True)`) whose `now` answers the times the test sets | `wait_until` returns without pausing when the condition is true at once; pauses `WAIT_POLL_SECONDS` between tries until the condition turns true; raises `WaitedPastBound` naming `expected` and `WAIT_BOUND_SECONDS` once `now` has passed the bound, and only after a try; counts a `NotOnPage` from the condition as not yet; lets any other error through on the try that raised it. |
| T9 | H | `tests/integration/test_e2e_waiting.py` (new) | 2 — Integration | none — the real clock | `Clock().now()` has moved on by at least the pause after `Clock().sleep` of a short pause. No assertion bounds how far it moved (QC-48). |
| T10 | I | `tests/unit/test_e2e_pages.py` | 1 — Unit | none | Keep the existing tests. Add: `PageLoads` from reports — statuses kept as reported, an unreported status `None`, a load reported failed with no answer is failed, a load reported failed that was also answered is not (WebKit's 404 stylesheet), a named resource with no load reported is failed, a 404 answer and the document's own 503 are not failed, answers keyed by full address, each failure listed once; `from_probe` reads `LOADS_PROBE`'s three lists, a timing entry with status 0 as a reported failure; `ReportedLoads` keeps only the loads after the last `navigation_started`, takes the document's status from the answer marked as the document's, and gives `None` before any answer. Each new `BrowserSession` method raises `NotImplementedError` on the port. |
| T11 | J | none of its own — the carried files, rows T14 to T17 | 5 — End-to-End | none — the leg's real browser | Every `Session` method in § 3 I is reached by at least one carried test in the Chrome and Firefox legs, and each carried test's pass in a leg is its proof there (Architect Review Notes, *The adapters are proved at layer 5*). |
| T12 | K | `tests/unit/test_e2e_webkit.py`; and the carried files, rows T14 to T17 | 1 — Unit; 5 — End-to-End | the file's hand-written stand-ins for Playwright's entry point, page and browser, which now also answer `on`, `set_default_timeout` and `set_default_navigation_timeout` | Keep every existing test. Add at layer 1: a session sets both timeouts to `WAIT_BOUND_SECONDS` in milliseconds and subscribes to `request`, `response` and `requestfailed` once, when it is made. Every other `WebKitSession` method is proved at layer 5 by the carried tests in the WebKit leg. |
| T13 | L | `tests/unit/test_e2e_legs.py` | 1 — Unit | `session`: a checked mock of `BrowserSession` (`create_autospec(BrowserSession, spec_set=True, instance=True)`), handed to `DrivenBrowser`, returned by a checked mock of `Drivers` and of `WebKit`; `clock`: a checked mock of `Clock`; `way_across`: a checked mock of the function; `TrackerPorts`: the real class, which keeps state in memory and touches nothing | Modify `way_across_giving`, the steps-order test's proxy and every `drive_webkit` call to hand the registry and the clock; assertions unchanged. Add: `drive_in_container` hands `way_across` the registry; `drive_webkit` and `drive_in_container` hand `DrivenBrowser` the registry and the clock; `go` opens an address at an open port and raises `NotATrackerAddress`, opening nothing, for a closed port, another host and `localhost`; each one-element read raises `NotOnPage` on zero and on two matches; `click_to_load` calls `mark_document`, `click` and `document_replaced` in that order with one mark, `press_to_load` the same with `press`, and two loading steps use two different marks; each `expect_…` passes when tracker17's matcher holds and raises `WaitedPastBound` when it never does (`expect_text` passes on `"  Set up CI  "` read for `" Set up CI "` and fails on `"Set up"`; `expect_texts` fails on a different count; `expect_no_text` fails while the text is there). |
| T14 | N | `tests/e2e/test_first_project.py` | 5 — End-to-End | none — a tracker of the test's own, the leg's browser | Ten tests, tracker17's names, every check kept. |
| T15 | O | `tests/e2e/test_tasks.py` | 5 — End-to-End | none | Five tests, tracker17's names, every check kept. |
| T16 | P | `tests/e2e/test_unreadable_data.py` | 5 — End-to-End | none | One test, tracker17's name, every check kept. |
| T17 | Q | `tests/e2e/test_start_command.py` | 5 — End-to-End | none — the product's own code, copied, and the suite's interpreter | One test, tracker17's name, every check kept, on `127.0.0.1:8018`. |
| T18 | M | none of its own — rows T14 to T17 and T21 | 5 — End-to-End | none | The fixtures are proved by the carried tests and the collection counts. |
| T19 | R | `tests/integration/test_e2e_without_runtime.py` | 2 — Integration | none — a real pytest run under `pytester`, with nothing listening at the socket `DOCKER_HOST` names | `test_neither_leg_is_skipped_when_nothing_listens`: the errors equal the number of ids a collection of the same selection lists, 32 once the carried files are in place, with no skip and no pass. The file's other test is unchanged. |
| T20 | all | the walks under `tests/architecture/`: `test_e2e_no_skip.py`, `test_e2e_no_fetch.py`, `test_e2e_page_address.py`, `test_e2e_runtime_socket.py`, `test_selenium_imports.py`, `test_copy_stands_alone.py`, `test_harness_timers.py`, `test_trace.py`, `test_reach.py`, `test_pins.py` | 6 — Architecture | none | Unchanged; each passes over the tree with the new files in place (CP-798, CP-813, CP-817 to CP-823). |
| T21 | all | the station's checks, run on the committed tree, no test file | — | — | `ls tests/e2e`; the sorted `def test_` names of tracker17's four files against tracker18's four; the `grep` of CP-813; `--collect-only -q` (50: 16 per leg, 2 with no id; no file under `tests/e2e/` reads the operating system); one carried test by its own id, then the full run; `pytest tests/e2e/ -v -rs` on the Mac (50 PASSED, no `SKIPPED`, `XFAIL` or `XPASS`, one release line per browser in leg order); the card's `Test command:`. |
| T22 | — | `tests/integration/test_e2e_collection.py`, `test_e2e_release_lines.py`, `test_e2e_engine.py`, `test_e2e_webkit_absent.py`; `tests/unit/test_e2e_containers.py`, `test_e2e_runtime.py`, `test_e2e_releases.py`; `tests/e2e/test_smoke.py` | 1, 2 and 5 | as today | Unchanged and passing (CP-814, CP-816). |

**Every Example of the spec, and where it is covered.**

- The four files listed; the names diff; a sixth test in `test_tasks.py`; the hand-built test
  listed three times and the first-output test once; the collection counts; a harness addition
  reading `sys.platform`; the file reading `from playwright…`; a method only the WebKit adapter has
  (CP-787 to CP-790, CP-813) — T21, with T14 to T17 holding exactly tracker17's names and every
  carried call made on `DrivenBrowser`.
- The case-blind list check; `  Alpha  ` read whole; the Create button found by id; 199 `t` and `uv`;
  the emptied edit form and Enter on Save; a refused name's focus and description; the count read
  after Create; the created line not appearing in its bound; a speed assertion; the markup title's
  page title and `main b`; the link's name ending `on the task list` (CP-791 to CP-799) — T14 and
  T15, with T7 for the matcher, T8 for the bound's failure and T13 for the next-page wait and each
  expectation's condition.
- The unreadable-data page's three facts, a 404 or missing `/style.css`, and a second request
  (CP-800) — T16, with T10 for every way `PageLoads` reads a load.
- A hand-built 201-character name (CP-801) — T14.
- WebKit refusing the 4,000th character, and Firefox reporting focus on `BODY` (CP-802, CP-803) —
  T14 and T15 fail in that leg, unchanged; the finding is the review notes' (Architect Review
  Notes, *Findings the run may report*).
- A helper waiting longer in WebKit or off the Mac (CP-804) — held by construction: every wait goes
  through `wait_until` with one bound, and `DrivenBrowser` holds no leg (T8, T13); the review at code
  integrity reads the diff for it.
- The not-found page gaining controls (CP-805) — T21's names diff.
- Two tests each creating `Alpha`; stop and start; the unreadable-data start and stop; a test
  failing with its tracker running (CP-806 to CP-808) — T4, T14 and T16.
- A page at a tracker no test started (CP-809) — T3 for the way across, T13 for `go`.
- One test alone and in the full run (CP-810) — T21's two runs; held by construction through a fresh
  port per test (T4) and a fresh location per test (M).
- The start-command test's checks, the operator's tracker on 8018, and `data/` not read (CP-811,
  CP-812) — T17.
- `test_smoke.py` byte for byte, three release lines (CP-814) — T22, and `git diff` on the file at
  the seal.
- A wrong word on a page (CP-815) — no row: the tracker's code is not in the diff, and the review
  notes carry the finding.
- The no-runtime run's 32 errors (CP-816) — T19.
- A skip, a WebKit install, `localhost`, `~/.docker/config.json`, a `CP-` identifier, the NFR-4
  gloss, `products/tracker17` on `sys.path`, a floor pin (CP-817 to CP-823) — T20.
- QC-36's markup tests (CP-824) — T14 and T15.
- The card's command and the `-v -rs` run on the Mac (CP-825, CP-826) — T21.

**Rule-implied edges.** An empty or missing first line from a test's tracker, a stop that outlasts
its bound, and no usable port — T4. A lookup that matches two elements — T13. A browser that reports
no status, and an answered load also reported failed — T10. A closed port asked for — T3 and T13. The
hostile location `data<&"` — T16 and T4's damaged-data row. An element missing while a wait runs —
T8.

---

## Testing the change from outside the code

None — the way in recorded is `browser` (`docs/nfdr.md` § 9, *Behave way in*), and nothing this
change adds or changes lives in a page the tracker serves: the carried tests, the harness and the
collection are what pytest collects, runs and reports, and the tracker's pages are unchanged
(CP-815). QA's record for this change says the same, and this design picks no way in.

---

## Records this change makes false

- `docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md`
  § Decision ("every test runs once in each") and `docs/SDD.md` § 4 TS-1 ("`uv run pytest
  tests/e2e/` runs every test once in Chrome, once in Firefox and once in WebKit") — read literally,
  both go false: two carried tests open no page and run once with no browser id (CP-789; spec
  Locked Answers Gap 6, which takes the reading that the sentences are about the tests that drive a
  browser) → "every test that opens a page runs once in Chrome, once in Firefox and once in WebKit;
  a test that opens no page runs once".
- `docs/nfdr.md` § 1.1, QC-11 — "The entry point's opening docstring … names … the test modules that
  check it" goes false for the entry points the carried files check, `domain/projects.py` and
  `domain/tasks.py`, because CP-815 keeps `domain/` unchanged. The record is right as it stands →
  each of those entry points names the carried module that checks it, in a change that may edit
  `domain/`. Already handed on as a record gap in this folder's `deferred_decisions.md` (*The entry
  points naming the carried test modules*); listed here so the plan carries it.

---

## Architect Review Notes

- **Where the logic goes (e):** no part in SDD § 3 owns test code, so every new piece sits under
  `tests/e2e/`, where NFDR QC-74 puts everything that drives a browser: Selenium in `drivers.py` and
  Playwright in `webkit.py` only, and the library-free port, values, comparisons, waits and in-page
  scripts in `pages.py`, `targets.py`, `matching.py` and `waiting.py`, so what can be proved without
  a browser is proved at layer 1.
- **The cut (d):** one sub-job per file, as the previous harness changes cut it. R is a test module
  made a sub-job because the spec names it as changing (CP-816) and it carries an ordering edge; the
  harness's other test modules are § 5 rows.
- **Prior work read, and where this design departs from it (c):** the dropped unit's branch,
  `2026-11-22_carried-e2e-through-browsers`, passed the four files in Chrome and Firefox. This design
  keeps its registry, its test trackers, its targets, its matching, its loads probe for those two
  legs, its in-page scripts and its carried-test strategy. It departs in four places, each below:
  the port is `BrowserSession` with two adapters, because ADR-0009 puts Playwright behind the same
  port; the wait loop leaves the Selenium adapter for `DrivenBrowser`; the next page is told by a
  mark, not by the old root element going stale; and the WebKit leg's loads come from the library's
  events. Nothing that branch did for Safari carries over.
- **One wait loop and one bound for every leg (b):** CP-797 and CP-798 ask for bounded waits, and
  CP-804 forbids a wait that differs by leg. The branch waited through Selenium's `WebDriverWait`
  inside the adapter, and Playwright's synchronous library has no wait on a Python condition, so a
  second loop would have been written inside `webkit.py`, with its own pause and its own reading of
  "not yet". `wait_until` is the one loop, in a library-free module, with the clock handed in as the
  Python packet requires, so CP-804 holds by construction and layer 1 proves the loop. Every wait and
  every page load is bounded at 15 seconds, tracker17's `set_default_timeout(15000)`, and reaching it
  fails the step. The bound also now caps the smoke test's `open`, where Selenium's default was 300
  seconds and Playwright's 30. The smoke test's bytes and what it checks are unchanged; only a page
  slower than 15 seconds fails sooner, and such a page fails today too.
- **The next page told by a mark (b, d):** CP-797 has every check after a loading step read the page
  that step loaded. The branch took the old document's root element and waited for it to go stale,
  which needed Chrome's own words for a node that left the document (its commit `83fefc46`) and has
  no single form in Playwright. A property set on the page's global object is gone once a new
  document replaces it, in every browser, and one script pair reads it through either library. The
  probe below read it working in WebKit.
- **WebKit's loads (b):** on 2026-11-23, a throwaway probe in a scratch folder, through the product's
  own pinned `playwright==1.65.2` and the WebKit 27.2 build it bundles, served a page with two
  stylesheets from a loopback server. WebKit reported no `responseStatus` on the navigation entry or
  on either resource entry. Through the library's events it reported the document's answer, each
  stylesheet's answer (200 and 404), and the 404 stylesheet again as a failed request ("cancelled").
  A second probe served a page answered 503 that links a stylesheet answered 200, the unreadable-data
  page's shape: the events reported the 503 and the 200 and no failure. So CP-800's facts reach this
  leg only through the library's events, which are the browser's own report of the page's loads, not
  a second request. The adapter feeds them to `ReportedLoads`, and the Selenium adapter keeps the
  timing entries, which Chrome and Firefox report statuses through (the branch's measurement of
  2026-11-22). Both build `PageLoads` through the one constructor in `pages.py`.
- **A failed load, by CP-800's definition (b):** CP-800 defines a failed load as one that got no
  answer, and says an answer with any status is not one. WebKit reports an answered 404 as failed
  too, so `PageLoads` counts as failed only a reported failure with no answer, and adds every
  stylesheet, script or image the document names that has no load reported, so a browser that
  records nothing for a load that got no answer still fails the check. That is never looser than
  tracker17's check on the page it makes it on, which loads one stylesheet that answers 200.
- **Finding by role and label, each through its own library (b):** CP-793 has a step find a control
  by its role and accessible name, or a field by its label, and fail where tracker17's step finds
  none. The Selenium adapter keeps the branch's way: the browser's own computed role and label,
  through WebDriver's *Get Computed Role* and *Get Computed Label*. The WebKit adapter uses
  Playwright's `get_by_role` and `get_by_label`, non-exact, which is tracker17's own lookup. Both
  keep only visible matches, both match the name as `name_matches` does, and every one-element step
  requires one match, as Playwright's strict mode did, so a step fails wherever tracker17's did: no
  match, or two.
- **The same in-page scripts in every leg (b):** the accessible description (CP-795), visibility,
  focus (CP-796), the focused element's property and a computed style are read by one script each,
  run through either library, so no leg computes them differently. No WebDriver command reads an
  accessible description, and Playwright exposes its own only as an assertion, so the description
  is the W3C computation written once, as Playwright's injected script computed it for tracker17.
- **Typing, filling, Enter on a control (b):** typed characters and pressed keys are key presses in
  both legs, so the browser's own `maxlength` and implicit submission act (CP-794): Element Send Keys
  in Selenium, and Playwright's `press_sequentially` and `press`, tracker17's own steps, in WebKit. A
  whole-field fill is Playwright's `fill` in WebKit and the shared fill script in Selenium, which has
  no command that sets a date field or an empty value whole; each leaves the field holding exactly
  the value filled.
- **A port the harness picks, not port 0 (b):** each test tracker is started on a port the harness
  picked before the start, as tracker17's factory did. Reading the port from the first line would
  make the first-output test's `tracker.address in line` true by construction, and the
  unreadable-data test's expected line the same, which would pass where tracker17's fails. The port
  is never 8018 and never one used earlier in the run, so each test has an origin of its own in the
  leg's shared browser. That realises CP-806's "a port of its own" and CP-810's independence by
  construction, not by the browser's storage happening to be empty. The run's own tracker keeps port
  0 (CP-814).
- **The way across widened, and every leg held to the started trackers (b):** CP-809's refusal is
  realised for Chrome and Firefox by the way across, which forwards only to a port open in the
  registry when the request arrives, so a stopped tracker's port is refused though it was the run's.
  `DrivenBrowser.go` refuses, in every leg alike, an address that is not at `127.0.0.1` and an open
  tracker port, which keeps QC-86's "every page a leg opens is addressed at `127.0.0.1` and the port
  of the tracker under test" by construction in WebKit too, where nothing else would. CP-809 states
  no refusal for the WebKit leg's browser, and this adds none to the browser: the check is the
  harness's, it is the same step in every leg (CP-804), and no carried test opens any other address.
- **Text read exactly, matched as tracker17 matched (b):** every read of an element's text content is
  the document's text, character for character (CP-792). Each check then applies the comparison
  tracker17's check applied: `==` where tracker17 compared `text_content()` with `==`, and
  Playwright's normalised match where it used `to_have_text`, `to_contain_text` or
  `to_have_accessible_description`. That keeps CP-792's read and CP-791's "same check" both whole. An
  exact comparison where tracker17 normalised would fail today's pages on markup whitespace, a
  failure tracker17's test never had.
- **The start-command test's location and interpreter (b):** CP-812 leaves the way to design. The
  test runs the start command from a copy of the product's code it makes, so the location the start
  uses is the copy's `data/`, and the operator's `data/` is never read. That is the one way the spec
  ran and passed at the base (its Verified Claims). No patching is needed. "As the operator types it,
  `python3 main.py`" is run with the suite's own interpreter and `main.py` as its only argument, as
  tracker17's test ran it; a `python3` looked up on the machine's path is the machine's own tool,
  which `testing_doctrine.md` § *A test reads nothing of the machine it runs on* forbids.
- **The no-runtime count read from the collection (b):** CP-816 asks for one error per Chrome and
  Firefox test the run collects, 32 with the carried files. Counting the ids a collection of the same
  selection lists realises "one for each" by construction and stays true when a later change adds a
  test; a literal 32 would fail that change for nothing it broke. The station's own check reads the
  32 (T21).
- **The run's tracker fixture renamed (d):** the session fixture `tracker` becomes `runs_tracker`,
  so the carried tests take `tracker` and `trackers` under tracker17's names. No test outside
  `tests/e2e/conftest.py` names the fixture. The run's tracker behaves as it does today (CP-814).
- **The adapters are proved at layer 5 (d):** `Session` and `WebKitSession` are the two adapters. A
  layer-1 test of either needs a checked mock built from its library's classes, and
  `test_selenium_imports.py` refuses both libraries outside `tests/e2e/`; hand-written stand-ins for
  the whole Playwright locator surface would be stand-ins with no contract suite, the gap the
  request leaves to the Principal PM. So everything that can be decided without a browser was moved
  out of them and is proved at layer 1: the targets, the matching, the wait, `PageLoads`,
  `ReportedLoads` and `DrivenBrowser`'s conditions and step order. The adapters themselves are proved
  by the carried tests in their legs, and § 3 I adds no port method that no carried test calls.
- **Clock reads (packet reading, no departure):** the one wait loop takes its clock handed in, as
  `Clock`, a plain class whose bodies read the machine's clock, built at the composition root.
  `tracker.py`'s existing bounded reads of a child's pipe read the clock in the body of the module
  that owns the child process, beside the process it waits on, as today; `Trackers` takes `launch`
  and `probe_port` handed in, and its tests are layer 2. No layer-1 test reaches the clock.
- **Delegated reviews:**
  - *QC-74* (a change that touches `tests/e2e/`'s harness): holds. Selenium and Playwright sit behind
    the one port, `BrowserSession`, with one adapter module each; replacing either touches its
    adapter and nothing above it, with `conftest.py` taking each library's entry points from its
    adapter as today. Every new signature is library-free, the shared scripts are page scripts, and
    no carried test names a library type, an image or the runtime.
  - *QC-48* (a change that adds a test reading the clock): holds. Every clock read the change adds is
    a bound on a wait; no assertion compares an elapsed time, T9 asserts only that the clock moved,
    and none calls the timed run's harness.
  - *QC-86* (the way across left to design): holds. Each page is at `127.0.0.1` and a test tracker's
    port; each test tracker is started by `main.start` through `tracker_child.py` on
    `("127.0.0.1", <port>)`, with the shipped listener and request check; nothing is handed to `main`
    or `web`.
  - *QC-40* (at every review): read on 2026-11-23 from the public feeds. Chrome's current Linux
    stable release is 158.0.8127.36 and Firefox's current release 160.0.1, the releases the base's
    last end-to-end run names (spec Verified Claims), so that run met SRS NFR-11. `playwright` 1.65.2
    is the newest release on PyPI, so no Playwright release since carries the WebKit build's
    advisories. OSV's batch query over every package `uv.lock` fixes (31) and every package
    `.behave/uv.lock` fixes (16) returned no advisory. Not read: the base image's publisher's
    advisories for `debian:trixie-20261104-slim`, and the package feed, whose reading stays the one
    QC-40 carries (down, 2026-10-29); those two parts of the moment stay owed. No critical advisory
    blocks the change. `selenium` 4.54.0 is published beside the pinned 4.53.0; the change moves no
    pin and needs none.
  - *QC-82, QC-76 and QC-88*: nothing added skips, fetches, installs, builds, pulls, or reaches the
    runtime.
  - *QC-1, QC-27, QC-80, QC-87 and QC-39's `.behave/` half*: not reached. `images/`, `web/`, the
    manifests and `.behave/` are unchanged, and no test of the board's load time is written.
- **QC-11's entry points are not a records defect:** QC-11's pointer test fails on a named path that
  does not exist, a path in tracker17's copy, an unknown requirement and a landed feature with no
  entry point; it does not fail on an entry point that omits a test module (spec Verified Claims). So
  no check needs a behaviour the spec hands on, and the records do not contradict each other: it is
  neither trigger of *A records defect is raised*, and nothing is raised. The sentence it makes false
  is listed above for the plan.
- **Findings the run may report, stated ahead:** ADR-0001 § *Consequences*' line-break count against
  `maxlength` (tracker17's ADR-0007), in Firefox or WebKit (CP-802); the probe above saw WebKit count
  a typed line break as one character against a textarea's `maxlength`, a data point and not the
  carried test. Focus or description differences between browsers (CP-803). Each is reported, never
  worked around, by CP-803 and CP-815.
- **Packets read:** Python's every concern file, with `testing_python.md` and `testing_doctrine.md`.
  The in-page scripts in `pages.py` are JavaScript held as Python strings; the JavaScript packet's
  registry row claims `.js`, `.mjs` and `.cjs` files, and the change adds none, so its concern files
  bind nothing here. No shell file changes.
- **No ask of QA's step:** no scenario or step definition stands in the design's way. QA's record
  writes none for this change.
