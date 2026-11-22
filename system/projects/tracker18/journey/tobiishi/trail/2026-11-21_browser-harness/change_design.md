# Change Design — the end-to-end browser harness, its checks, and the card's end-to-end run

**Date:** 2026-11-22
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** yes — the end-to-end run's lines in the terminal: the release line each browser prints; the message when the Chrome or Firefox leg cannot start because the setting that names the runtime's socket holds a value in neither form, because no container runtime answers at the socket, because the browser's image is not built, or because the image's build definition names no image or more than one; the message when Safari's driver cannot start a session; the message when a browser cannot start for any other reason; and the message when the run's own tracker does not start
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build spans eleven sub-jobs across the harness's modules, its own tests at layers 1, 2 and 6, the shared walk reader and the project card, with ordering edges between them that a plan has to sequence.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, every concern file it routes read, with `testing_python.md` and `testing_doctrine.md` for its testing concern; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, and no JavaScript file changes, so its concern files were not read (Architect Review Notes, *Packets read*); Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, and no shell file changes, so its concern files were not read (same note)

Every path below is written from the product root, `products/tracker18/`, as the spec writes it,
except the project card, `system/projects/tracker18/project.md`, which is written from the instance
root.

---

## 1. Change Summary

The product's test tree gains its end-to-end harness under `tests/e2e/`, nine modules and one smoke
test. Nothing in the tracker changes: `main.py`, `errors.py`, `domain/`, `application/`,
`persistence/`, `web/` and `images/` are untouched (CP-744).

A run starts its own tracker as a child process, `main.start(("127.0.0.1", 0), <run's temporary
folder>/data)`, and reads the port from the ready line, so it never uses `127.0.0.1:8018` or the
operator's `data/`. It then drives one browser at a time, in the order Chrome, Firefox, and Safari
where the machine runs macOS.

**Chrome and Firefox** each run from their built image. The harness reads the image name from the one
`# tracker18-image:` line of the image's build definition. It looks the name up in the runtime's image
list under exactly three tag forms, and creates the container from the image ID the list gave, so no
runtime can pull for it. The container runs the driver the image carries, with its port published on
`127.0.0.1`, and Selenium's `Remote` connects to it.

**The way across** is a small forwarding proxy the harness runs on the machine's loopback. The
browser in the container is told to send every request, loopback included, through that proxy, at the
runtime's name for the host. So the browser opens `http://127.0.0.1:<port>/`, and the tracker receives
that request from `127.0.0.1`, with `Host: 127.0.0.1:<port>`, through its own listener and its own
request check. The proxy forwards only to that one address and refuses every other target.

**Safari** is driven on a Mac through `webdriver.Safari`, with the driver path
`/usr/bin/safaridriver` given, so Selenium's driver manager never runs.

The runtime is reached through one socket, the path read from `DOCKER_HOST` as `images/build.sh`
reads it. The harness sends HTTP/1.1 over an `AF_UNIX` socket from the standard library, so it uses
no client program and adds no dependency. Every way a leg can fail to start raises a named harness
failure, which pytest reports as an error at the setup of each of that leg's tests, never as a skip.

Each browser whose session started gets one release line, `<Browser> release: <version>`, in the run's
terminal summary. The smoke test opens `/` and passes when a page-verdict function finds the page
served and the driver names a release.

Four layer-6 walks under `tests/architecture/` hold QC-86, QC-88, QC-82 and QC-76 over `tests/e2e/`,
reading through one shared end-to-end walk reader added to `tests/conftest.py`. The harness's own
tests sit at layers 1 and 2 under `tests/unit/` and `tests/integration/`, the two `pytester` tests of
QC-82 and QC-88 among them. Two architecture docstrings stop saying "four browsers". The card's
`Test command:` gains the end-to-end run at its end.

---

## 2. Blast Radius

`docs/SDD.md` § 3's parts table has no part that owns test code: its six parts are the tracker's, and
the root unit's frame places `tests/` without giving it a part. So no new piece of logic here has an
owning part, and each is placed where NFDR § 9's layer-5 row and QC-74 put the harness, `tests/e2e/`
(Architect Review Notes, *No part owns the harness*). `docs/nfdr.md` § 1.2's module set names
only the tracker's parts, and none of them changes.

| Module | Status | What changes |
|---|---|---|
| `domain/`, `application/`, `persistence/`, `web/` (with `web/surface/`), `main.py`, `errors.py` | Unchanged | — (CP-744). The harness imports `main` (only in the child entry point) and `errors` (the base of its failures), and both stay as they are. |
| `images/` (both build definitions, `images/build.sh`) | Unchanged | — (CP-744). The harness reads the two definitions' name lines and changes neither. |
| `tests/e2e/` | New | Nine harness modules, the end-to-end `conftest.py` and the smoke test: `failures.py`, `runtime.py`, `containers.py`, `way_across.py`, `tracker.py`, `tracker_child.py`, `releases.py`, `pages.py`, `drivers.py`, `legs.py`, `conftest.py`, `test_smoke.py`. `.gitkeep` may go once the folder holds modules. |
| `tests/conftest.py` | Modified | It gains the end-to-end walk reader that the four new walks share, which fails when the folder it reads holds no Python module (CP-737). It also turns on pytest's own `pytester` plugin for the suite. The collection rule, the launch condition and both existing walks stay as they are (CP-742). |
| `tests/architecture/` | Modified | Four new walks: `test_e2e_page_address.py` (QC-86), `test_e2e_runtime_socket.py` (QC-88, plus a separate check that no harness module starts the `docker` client, CP-724), `test_e2e_no_skip.py` (QC-82) and `test_e2e_no_fetch.py` (QC-76, plus a separate check on how each driver is created, CP-747). The docstrings of `test_selenium_imports.py` (line 3) and `test_image_definitions.py` (line 4) say three browsers in place of four, and nothing else in either file changes (CP-746). |
| `tests/unit/` | Modified | New layer-1 modules for the harness's pure logic and its handed-in collaborators (§ 5). |
| `tests/integration/` | Modified | New layer-2 modules: the socket adapter against real `AF_UNIX` sockets, the proxy and the run's tracker against real loopback processes, and the three `pytester` tests (§ 5). |
| `system/projects/tracker18/project.md` | Modified | `Test command:` gains ` && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` at its end. Nothing else on the card changes (CP-743). |

No transitive blast radius: no public interface of a tracker part changes, so no importing module
is affected. Every new module lives in the test tree, which no part imports.

---

## 3. Sub-jobs

The change sits wholly in the test tree, which `docs/nfdr.md` § 1.2's module set does not divide.
So the cut is by file: each sub-job is one harness module, or one tight pair of them, with its own
seam. The ordering edges are the imports between them (Architect Review Notes, *The cut is by
file*).

Every module below follows the Python packet's collaborator rule
(`<CORE>/doctrine/engineering/languages/python/conventions.md` § Constructs). A unit is handed
everything it reaches the world through: the socket, a process, the environment, Selenium's
constructors, a listening server, and a file's text. The one place a concrete one is built is the
end-to-end `conftest.py` (Sub-job I), the harness's composition root. Where a function takes more
than two collaborators it takes them keyword-only, with no default. A plain value, such as the
30-second bound, may carry one.

### Sub-job A — `tests/e2e/failures.py`
**Scope:** The harness's named failures, one per way a leg or the run's tracker can fail to start.
Each composes its own message from the fields it is given. The wording is the Content Editor's, in
`change_text.md`.
**Exposes:**
- `LegDidNotStart(AppError)`, the one harness base, subclassing `errors.py`'s single base.
- `UnreadableDockerHost(value)`: names `DOCKER_HOST`, the value it holds, and the two forms it may take (CP-723).
- `NoRuntime(socket, docker_host_set)`: names `DOCKER_HOST` and the socket path tried (CP-725).
- `ImageNotBuilt(image)`: names the image and `images/build.sh` (CP-726).
- `NoImageName(definition, count)`: the definition names no image, or more than one.
- `SafariDidNotStart(error)`: always names `safaridriver --enable`, and carries the error (CP-727, CP-728).
- `BrowserDidNotStart(browser, error)`: carries the error (CP-728).
- `TrackerDidNotStart(output)`: carries what the child wrote.
**Depends on:** none

### Sub-job B — `tests/e2e/runtime.py`
**Scope:** Reading the socket path from `DOCKER_HOST`, and the one adapter that speaks to the
runtime over it.
**Exposes:**
- `DEFAULT_SOCKET`, `/var/run/docker.sock`.
- `socket_path(docker_host)`, which returns a `Path` or raises `UnreadableDockerHost`:
  - `None` or `""` gives `DEFAULT_SOCKET`;
  - `unix://` followed by an absolute path gives that path;
  - an absolute path gives that path;
  - anything else raises, `unix://` with a relative or empty path among it.
- `Answer`, a frozen value of `status` and `body`, with `json()`.
- `Engine(socket, *, docker_host_set, answer_within=30.0)`, a plain class that is both the port and
  its adapter.
  - `request(method, path, payload=None)` returns an `Answer`. One request goes per connection, with
    `payload` sent as JSON.
  - It raises `NoRuntime` when nothing listens at the path, when the socket refuses the connection,
    when the connect fails in any other way, or when no reply has come `answer_within` seconds after
    the request.
  - `ping()` calls `GET /_ping` and raises `NoRuntime` unless the answer is `OK`.
**Depends on:** Sub-job A (needs `UnreadableDockerHost`, `NoRuntime`)

### Sub-job C — `tests/e2e/containers.py`
**Scope:** The module that starts a browser container. It reads the image name, finds the image, and
runs the container's lifecycle. It holds the one `# tracker18-image:` marker under `tests/e2e/`
(CP-719's grep).
**Exposes:**
- `IMAGE_NAME_MARKER`.
- `image_name(definition_text, definition)` returns the value on the one marker line. With zero
  marker lines, or more than one, it raises `NoImageName`.
- `listed_forms(name)` returns the three forms in this order: `name`, `localhost/<name>`,
  `docker.io/library/<name>`.
- `find_image(engine, name)` returns the ID of the first image in one `GET /images/json` listing
  whose `RepoTags` hold one of the three forms exactly. When none does, it raises `ImageNotBuilt`.
  This raise is the refusal to pull that the QC-76 walk keys on: the module never names the Engine
  API's pull path, `/images/create`, and never builds.
- `browser_container(engine, *, image_id, command, driver_port)` is a context manager that yields a
  `Container(id, driver_address)`, with `driver_address` being `("127.0.0.1", <published port>)`.
  - It creates the container from the image ID and starts it.
  - It removes the container with `force` when anything fails after the create, and again when the
    block exits for any reason (CP-732).
  - A runtime answer outside 2xx raises `BrowserDidNotStart`, carrying the status and the runtime's
    message.
**Depends on:** Sub-job A, Sub-job B (needs `Engine.request`, `Answer`)

### Sub-job D — `tests/e2e/way_across.py`
**Scope:** The forwarding proxy that lets a browser in a container open `http://127.0.0.1:<port>`
on the machine.
**Exposes:**
- `HOST_IN_CONTAINER`, `host.containers.internal`: the runtime's name for the host, the one
  ADR-0008 measured reaching a server bound only to the Mac's loopback.
- `way_across(tracker_port)` is a context manager that yields the proxy's own port on `127.0.0.1`.
  - It forwards a request only when its target is `http://127.0.0.1:<tracker_port>`, and answers any
    other target with a refusal that carries no body. `CONNECT` is a target it refuses.
  - It rewrites the request line from absolute form to origin form, drops `Proxy-Connection`, and
    sets `Connection: close`. It passes every other byte through unchanged, `Host` and
    `Sec-Fetch-Site` included.
  - It closes its listener and every open connection when the block exits.
**Depends on:** none

### Sub-job E — `tests/e2e/tracker.py` and `tests/e2e/tracker_child.py`
**Scope:** The run's own tracker (CP-717).
**Exposes:**
- `tracker_child.py` is an entry point run as `python -m tests.e2e.tracker_child <location>` from
  the product root. Its `main(argv)` returns `main.start(("127.0.0.1", 0), Path(argv[0]))`. It is a
  module, not a `-c` string, so the QC-86 walk reads the call in it.
- `running_tracker(*, launch, python, product_root, location)` is a context manager that yields a
  `RunningTracker(port)`.
  - `launch` is the process-start collaborator, `subprocess.Popen` at the composition root. `python`
    is the interpreter path.
  - It reads the ready line within a bound and takes the port from it. When the child ends, or
    writes no ready line within that bound, it raises `TrackerDidNotStart`, carrying what the child
    wrote.
  - On exit it sends SIGINT, waits within a bound, and kills the child when that bound passes.
**Depends on:** Sub-job A (needs `TrackerDidNotStart`)

### Sub-job F — `tests/e2e/releases.py`
**Scope:** The release lines (CP-729), as a pytest plugin module.
**Exposes:**
- `ReleaseLines` with:
  - `record(browser, version)`: a browser's first record is kept, and a later one is ignored;
  - `lines()`: one `"<Browser> release: <version>"` per recorded browser, in the leg order Chrome,
    Firefox, Safari.
- The fixture `release_lines`, which gives the config's one `ReleaseLines`.
- The hook `pytest_terminal_summary`, which writes `lines()`, each on its own line, into the run's
  output.
- The module loads as a plugin with `-p tests.e2e.releases`. The end-to-end `conftest.py` binds the
  fixture and the hook in its own namespace.
**Depends on:** none

### Sub-job G — `tests/e2e/pages.py`
**Scope:** The served-page verdict (CP-730), with no Selenium in it.
**Exposes:**
- `PROBE`, the one-expression script a session runs. It returns the document's address
  (`document.documentURI`), the navigation entry's response status (0 where the browser reports
  none) and whether the body holds any child node.
- `PageReport(document_address, status, has_content)`, a frozen value.
- `page_opened(report, address)` is true exactly when all three hold:
  - `document_address` equals the address the leg opened, which rules out the browser's own error
    page, since that page has its own address;
  - `status` is 200, or 0;
  - `has_content` is true, which rules out the tracker's refusal, since that carries an empty body.
**Depends on:** none

### Sub-job H — `tests/e2e/drivers.py`
**Scope:** The Selenium adapter. It is the only harness module that imports `selenium`, so
replacing Selenium touches it and nothing above it (QC-74).
**Exposes:**
- `SAFARI_DRIVER`, `/usr/bin/safaridriver`.
- `Drivers`, a plain class that is the port and its adapter. It is built at the composition root
  with Selenium's `Remote`, `Safari` and Safari `Service` constructors handed in.
  - `remote(*, browser, driver_address, proxy_port)` returns a `Session`. `browser` is `"Chrome"` or
    `"Firefox"`. It waits, within a bound, for the driver to report itself ready, then opens a
    headless session whose proxy is `HOST_IN_CONTAINER:<proxy_port>`, with loopback not bypassed. It
    raises `BrowserDidNotStart`, carrying the error, on any `WebDriverException`, on an `OSError`, or
    when the driver is not ready in time.
  - `safari()` returns a `Session` started with `Service(executable_path=SAFARI_DRIVER)`, and raises
    `SafariDidNotStart` on any `WebDriverException` or `OSError`.
- `Session`, which wraps one WebDriver session and exposes no Selenium type:
  - `open(address)`;
  - `report()`, which runs `PROBE` and returns a `PageReport`;
  - `release()`, which returns the session's reported `browserVersion`, unchanged;
  - `close()`.
**Depends on:** Sub-job A, Sub-job D (needs `HOST_IN_CONTAINER`), Sub-job G (needs `PROBE`, `PageReport`)

### Sub-job I — `tests/e2e/legs.py`, `tests/e2e/conftest.py` and `tests/e2e/test_smoke.py`
**Scope:** The legs, the composition root and the one smoke test.
**Exposes:**
- In `legs.py`:
  - `Leg(name, test_id)`; `ContainerLeg(name, test_id, definition, command, driver_port)` for Chrome
    and Firefox, where `definition` is `images/chrome/Dockerfile` or `images/firefox/Dockerfile` and
    `command` is the driver command that image carries; `SAFARI`.
  - `legs_for(on_mac)`: Chrome and Firefox, then Safari only when `on_mac`. Safari off macOS is not
    collected (CP-722).
  - `drive_in_container(leg, *, docker_host, open_engine, definition_text, way_across, drivers,
    releases, tracker_port)` is a context manager that yields a `DrivenBrowser`. Its steps, in order:
    1. resolve the socket (`UnreadableDockerHost` comes before any request);
    2. `open_engine(socket)` and `ping()`;
    3. read the image name and `find_image`;
    4. open the way across;
    5. run `browser_container`;
    6. `drivers.remote`;
    7. record the release;
    8. yield;
    9. close the session; the container and the way across then close.
  - `drive_safari(*, drivers, releases, tracker_port)` is the same, through `drivers.safari()`.
  - `DrivenBrowser`, the one thing a test sees, with:
    - `open(path)`, which opens `http://127.0.0.1:<tracker_port><path>`;
    - `page_opened()`, which gives `page_opened(session.report(), <the address opened>)`;
    - `release`.
- In `conftest.py`:
  - It is the composition root. It reads `DOCKER_HOST` and the platform here, and nowhere else. It
    builds `Engine`, `Drivers` and `subprocess.Popen`, and reads each definition's text when its leg
    starts.
  - It holds the session-scoped `tracker` fixture, with the location in the run's
    `tmp_path_factory` folder.
  - It holds the session-scoped `browser` fixture, parametrized by `legs_for(on_mac)` with ids
    `chrome`, `firefox` and `safari`, so every test id names its browser (CP-716).
  - It binds `releases.py`'s fixture and hook.
- In `test_smoke.py`: one test, `test_the_first_page_opens(browser)`. It opens `/`, then asserts
  `browser.page_opened()` and a non-empty `browser.release`. It names no Selenium type, image or
  runtime (CP-731).
**Depends on:** Sub-jobs A to H (needs every interface above)

### Sub-job J — `tests/conftest.py` and the four walks under `tests/architecture/`
**Scope:** Layer 6 over `tests/e2e/` (CP-733 to CP-737, plus the CP-724 and CP-747 checks), and the
two docstrings (CP-746).
**Exposes:**
- `end_to_end_walk_of(root)`, a fixture in `tests/conftest.py`. It returns the parsed modules under
  `<root>/tests/e2e/`, with `__pycache__` skipped, and fails when it finds none. `root` defaults to
  the product root.
- `pytester`, turned on for the suite.
- Each walk takes a root, so its planted cases read a copy in the test's own temporary folder.
**Depends on:** Sub-job I (each walk's case over the committed tree passes only once the harness
modules exist; its planted cases do not wait on them)

### Sub-job K — `system/projects/tracker18/project.md`
**Scope:** The card's `Test command:` (CP-743).
**Exposes:** nothing to another sub-job.
**Depends on:** Sub-job I (with no test under `tests/e2e/`, the added run exits 5, and the card's
command fails)

**Build sequence:**
```
Parallel start: A, D, F, G
After A: B, E          [parallel]
After B: C
After A + D + G: H
After C + E + F + H: I
After I: J (its committed-tree cases), K   [parallel]
J's planted cases, and every layer-1 and layer-2 test of § 5, are written with the sub-job they
check, before its code.
```

No atomic-landing edge: every sub-job lands on a green suite. Until K lands, the card does not run
`tests/e2e/`. Each walk's case over the committed tree lands after I.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `failures.py` | None. Each class composes its message from its fields. The words come verbatim from `change_text.md`. |
| B — `runtime.py` | `socket_path` mirrors the `case` in `images/build.sh`, line for line: empty, `unix:///*`, `/*`, and everything else refused. `Engine` subclasses `http.client.HTTPConnection`, and its `connect` opens an `AF_UNIX` socket with `settimeout(answer_within)` before connecting to the path. The `Host` header is a fixed bare name: the module writes no `http://` URL other than one at `127.0.0.1`, because the QC-86 walk reads every such literal. `FileNotFoundError`, `ConnectionRefusedError` and any other `OSError` from the connect, and `TimeoutError` while reading, each become `NoRuntime`, raised `from` the caught error. Both platforms cap an `AF_UNIX` path near 104 bytes, and an over-long path is one more connect `OSError`. |
| C — `containers.py` | Match `RepoTags` exactly against `listed_forms`, never by asking the runtime to resolve a name: a lookup by name may resolve a short name through a registry search, and that would find the `registry.example/…` image the spec says must fail. The create call: `POST /containers/create`, with `Image` set to the ID, `Cmd` set to the driver command, the driver port in `ExposedPorts`, and `HostConfig.PortBindings` binding it to `127.0.0.1` with an empty host port, so the runtime picks one. `HostConfig.ShmSize` is a few hundred megabytes, because a browser needs more shared memory than the default. Then `POST /containers/<id>/start`, and read the published port from `GET /containers/<id>/json` at `NetworkSettings.Ports`. Remove with `DELETE /containers/<id>?force=true`, registered the moment the create answers, so that a failed start, a failed session and a failing test all remove it. |
| D — `way_across.py` | A `socketserver.ThreadingTCPServer` on `("127.0.0.1", 0)`, with daemon threads, and every socket operation bounded by a timeout so that a stalled browser cannot hang teardown. Per connection: read the head up to the blank line, check the absolute-form target against the one allowed origin, rewrite the head, then relay bytes both ways until either side closes. Chrome and Firefox send absolute-form request lines to a proxy, and the tracker's router reads only origin form. One request per connection, by `Connection: close`, means no later request on the same connection goes un-rewritten. |
| E — `tracker.py`, `tracker_child.py` | Follow `tests/integration/test_ready_start.py`: the same ready-line pattern, `select` on the child's output with a deadline, SIGINT and then kill. The child's working folder is the product root, and `-m` puts it on the import path, so nothing changes `sys.path` (QC-72). |
| F — `releases.py` | Keep the one `ReleaseLines` on the config through `config.stash`, not in a module-level global. The in-process `pytester` run of § 5 must not share lines with the outer run. |
| G — `pages.py` | None. |
| H — `drivers.py` | **Chrome:** headless; the proxy as `--proxy-server=<HOST_IN_CONTAINER>:<port>`, with no scheme, so no non-loopback `http://` literal appears; `--proxy-bypass-list=<-loopback>`, because Chrome sends loopback addresses past a proxy by default; and `--no-sandbox`, because Chrome refuses to start as root in a container without it. **Firefox:** `-headless`; the preferences `network.proxy.type` set to 1, `network.proxy.http` and `network.proxy.http_port` set to the proxy, and `network.proxy.allow_hijacking_localhost` set to true, because Firefox never proxies loopback without it. Add no flag that changes how a page is fetched, parsed or drawn: ADR-0008 rules out `--single-process` and `--no-zygote` for that reason. **The driver:** the container's command makes it listen on every container interface and accept the published port's connections, through chromedriver's allowed-IPs option, and through geckodriver's host and allowed-hosts options. Wait for `GET /status` to report it ready before the session opens. **Connections:** `Remote` connects at `http://127.0.0.1:<published port>`. `Safari` gets `service=Service(executable_path=SAFARI_DRIVER)`: with a path given, Selenium's driver finder never starts `selenium-manager` (CP-747). The release is `capabilities["browserVersion"]`. `close()` is best-effort, and says so in its docstring. |
| I — `legs.py`, `conftest.py`, `test_smoke.py` | `browser` is one session-scoped fixture with three params. pytest groups a session-scoped parametrized fixture's tests by param, and finishes one param's instance before it sets up the next. That gives one browser at a time, and Safari alone and in order (CP-721), with no lock. A leg that cannot start raises in that fixture's setup. pytest caches the raise for that param, so each of its tests errors with the same message, and the next param starts fresh. Let every unexpected error propagate unchanged. pytest prints it, which meets CP-728, and nothing catches it into a skip. Record the release before the yield, so a leg whose test then fails keeps its line. The smoke test passes no Selenium type, and catches nothing. |
| J — the walk reader and the four walks | Read every module as a syntax tree, as `tests/architecture/test_selenium_imports.py` does, from a root handed in. **QC-86:** <br>• every string literal, or f-string head, under `tests/e2e/` that begins `http://` or `https://` names host `127.0.0.1`; <br>• no module there imports `web`, or anything from it; <br>• every call of `main`'s `start` hands a tuple whose host is the literal `"127.0.0.1"`; <br>• nothing assigns or `setattr`s onto `main`. <br>**QC-88:** <br>• a string ending `.sock` other than `/var/run/docker.sock`, or `unix://` followed by anything; <br>• the three variable names; <br>• the three settings names; <br>• a string whose first word is `podman`. <br>The `docker` client check is its own test function, with the walk's list left as QC-88 sets it. **QC-82:** <br>• every `skip`, `skipif` or `xfail` marker or call, and every `pytest.param(…, marks=…)`, unless its condition names Safari and a check that the platform is not macOS. <br>**QC-76:** <br>• the module that names `/containers/create` raises no `ImageNotBuilt`; <br>• a string naming the Engine API's `/build` or `/images/create` path; <br>• a process-starting call whose arguments name `build.sh`; <br>• a `Safari(…)` call with no `service=`, in a module where no `Service(executable_path=…)` call appears; <br>• any import of `fetch_drivers` from any module under `tests/`. <br>The CP-747 check is its own test function: no `webdriver.Chrome(` or `webdriver.Firefox(` local driver, and `Safari` only with the path. **CP-737:** each walk fails through the shared reader when the folder holds no module. **The pointer test** (`tests/architecture/test_trace.py`), which every new module must pass: <br>• no docstring or comment writes the path of a file that does not exist, so write the module name `fetch_drivers` and never its file name; <br>• none cites this spec's `CP-` numbers, since the sweep refuses that form; <br>• every identifier a docstring cites is one the records state; <br>• every new test module's docstring names an SRS requirement or acceptance criterion. <br>**The fakes walk** (`tests/architecture/test_contract_fakes.py`): no harness class defines a method named like a contract method of `application/contracts.py` (`save`, `now`). **`check_test_isolation.py`:** a planted case never writes a home lookup into its copy, because the commit-time check reads the planting test's own lines, and check_test_isolation.py holds the home rule. |
| K — the card | None. Append the one clause exactly as CP-743 gives it. |
| CP-746 — two docstrings | None. |
| Every new test module | Give each a basename no other test module in the suite has. The suite carries no `__init__.py`, so pytest imports test modules by basename, and two with one name collide. Turn `pytester` on in `tests/conftest.py`: pytest ships it off by default, and refuses `pytest_plugins` in a conftest below the root one. |

---

## 5. Test Additions

Checked mocks are `create_autospec(<class or function>, spec_set=True, instance=True)` for a
class, and `create_autospec(<function>)` for a function. Each is handed in through the parameter
the composition root wires the real collaborator through (`testing_python.md`; `testing_doctrine.md`
§ *Below end-to-end, a test's double is the language's checked library mock*). The harness ports
keep no state of their own, so no hand-written fake is allowed or written.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `tests/unit/test_e2e_failures.py` | 1 — Unit | none | Each failure's message names what its rule says it must. `UnreadableDockerHost` names `DOCKER_HOST`, the value and both forms. `NoRuntime` names `DOCKER_HOST` and the path. `ImageNotBuilt` names the image and `images/build.sh`. `SafariDidNotStart` names `safaridriver --enable` and carries the error. `BrowserDidNotStart` carries the error. Every one is a `LegDidNotStart` and an `AppError`. |
| B | `tests/unit/test_e2e_runtime.py` | 1 — Unit | none | **CP-738.** Every value gives the socket path, or the refusal, that `images/build.sh` gives it: not set; empty; `unix:///run/user/1000/podman/podman.sock`; `/run/user/1000/podman/podman.sock`; `tcp://127.0.0.1:2375`; `unix://relative.sock`; `relative.sock`; and `unix://` alone. |
| B | `tests/integration/test_e2e_engine.py` | 2 — Integration | none — real `AF_UNIX` sockets in a folder the test makes with `tempfile.mkdtemp`, short enough for the path cap | **CP-725.** Each of these raises `NoRuntime`, naming `DOCKER_HOST` and that path: a path where nothing listens; a socket that is bound and not listening, which refuses; a socket that accepts and never replies, with `answer_within` handed in small, which raises after that bound. `Engine` defaults `answer_within` to 30. `ping()` against a server that answers `OK` passes, and against one that answers anything else raises. |
| C | `tests/unit/test_e2e_containers.py` | 1 — Unit | a checked mock of `Engine`, handed as the `engine` argument | **CP-719.** <br>• `image_name` reads `tracker18-chrome:e2e`, and reads `tracker18-chrome:next` from a changed line. <br>• Zero marker lines, or two, raise `NoImageName`. <br>• `find_image` finds the image listed under each of the three forms. <br>• **CP-726:** an image listed only as `registry.example/tracker18-chrome:e2e` raises `ImageNotBuilt`, naming `tracker18-chrome:e2e` and `images/build.sh`. <br>• **CP-720:** no request on the mock names `/images/create` or `/build`. <br>• `browser_container` creates the container from the image ID, not the name. <br>• **CP-732:** the container is removed with `force` when the block raises, when the start fails after the create, and when the block ends normally. <br>• A non-2xx create raises `BrowserDidNotStart`, carrying the runtime's message. |
| D | `tests/integration/test_e2e_way_across.py` | 2 — Integration | none — a real loopback HTTP server the test starts, and a real client | **CP-718.** <br>• An absolute-form request for the allowed origin reaches the server in origin form, with `Host` and `Sec-Fetch-Site` unchanged and `Connection: close`. <br>• A request for any other host or port, and a `CONNECT`, is refused with no body, and the server sees nothing. |
| E | `tests/integration/test_e2e_tracker.py` | 2 — Integration | none — a real child tracker, in the test's own temporary folder | **CP-717.** <br>• The run's tracker answers on a port that is not 8018. <br>• Its ready line names a saved-data location inside the test's temporary folder. <br>• It stops on exit. <br>• A second start on the same location raises `TrackerDidNotStart`, carrying the child's "another tracker" line. |
| F | `tests/unit/test_e2e_releases.py` | 1 — Unit | none | **CP-729.** <br>• One line per recorded browser, in the leg order, in the shape `<Browser> release: <version>`, with the version unchanged. <br>• A second record for a browser changes nothing. <br>• An unrecorded browser gets no line. |
| F | `tests/integration/test_e2e_release_lines.py` | 2 — Integration | none — pytest's `pytester`, in-process, with `-p tests.e2e.releases` | **CP-739.** <br>• A run whose test records Firefox, and whose output lacks `Firefox release: <version>`, fails this test. <br>• Two tests recording Firefox give one line. <br>• A failing test that recorded Firefox still gives its line. <br>• A run that records no Chrome gives no `Chrome release:` line. |
| G | `tests/unit/test_e2e_pages.py` | 1 — Unit | none | **CP-730.** <br>• Opened: a 200 report at the opened address with content; and a report with status 0, at that address, with content. <br>• Not opened: a 403 with no content; Chrome's own error page address (`chrome-error://chromewebdata/`); Firefox's (`about:neterror?…`); a report at another address; a 200 with no content. |
| H | — | 5 — End-to-End | none | The Selenium adapter is checked at the layer of its real resource, by the smoke run in each browser (row I below). Its creation of the Safari driver with a path, and of no local Chrome or Firefox driver, is held at layer 6 by row J's QC-76 and CP-747 checks. That it turns every Safari start error into `SafariDidNotStart` is code integrity's to read. A run with Safari's driver turned off is the owner's, because turning the driver off and on asks for the owner's password (Architect Review Notes, *Safari's failures*). |
| I | `tests/unit/test_e2e_legs.py` | 1 — Unit | checked mocks of `Engine` (as the return of a checked mock of the `open_engine` factory), `Drivers`, `ReleaseLines` and the `way_across` function, each handed through `drive_in_container`'s or `drive_safari`'s keyword | <br>• **CP-716, CP-722:** `legs_for(True)` gives the ids chrome, firefox, safari, and `legs_for(False)` gives chrome, firefox. <br>• **CP-723:** `tcp://…` raises `UnreadableDockerHost` before `open_engine` is called. <br>• **CP-725:** `NoRuntime` from `ping` propagates unchanged. <br>• **CP-726:** a listing without the image raises `ImageNotBuilt`, and `drivers.remote` is never called. <br>• **CP-728:** `BrowserDidNotStart` from `drivers.remote` propagates, and the container is removed. <br>• **CP-718:** Chrome and Firefox call `drivers.remote` with the container's driver address and the way-across port, and the way across is opened for the tracker's port. <br>• **CP-721, CP-747:** Safari calls `drivers.safari` and never the engine or `remote`. <br>• **CP-729:** the release is recorded once, before the yield, and not at all when the start fails. <br>• `DrivenBrowser.open("/")` opens `http://127.0.0.1:<tracker port>/`. |
| I | `tests/e2e/test_smoke.py` | 5 — End-to-End | none | **CP-716, CP-730, CP-731.** `test_the_first_page_opens`, once per leg. At implementation, on this Mac, with both images built and Safari's driver on, it is run as CP-716's `--collect-only -q` command, which lists it three times, and as the card's whole `Test command:` (CP-743), whose output holds one release line each for Chrome, Firefox and Safari, and which exits 0. |
| I | `tests/integration/test_e2e_without_runtime.py` | 2 — Integration | none — pytest's `pytester`, as a subprocess run of `tests/e2e/` with `-k "chrome or firefox"` and `-p no:cacheprovider`, so it writes no cache into the product | **CP-740.** With `DOCKER_HOST` set to a path in the test's temporary folder where nothing listens, the Chrome and Firefox legs each end in an error that names `DOCKER_HOST`. Nothing is skipped, and Safari is not selected, so the test needs no browser. |
| J | `tests/architecture/test_e2e_page_address.py` | 6 — Architecture | none — planted copies in the test's temporary folder | **CP-733, CP-737.** <br>• The committed tree passes. <br>• It fails on a planted `http://localhost:<port>/`. <br>• It fails on a planted `main.start(("0.0.0.0", 0), …)`. <br>• It fails on a planted import from `web`, and on a planted assignment to `main.ADDRESS`. <br>• It fails on a folder with no module. |
| J | `tests/architecture/test_e2e_runtime_socket.py` | 6 — Architecture | as above | **CP-734, CP-724, CP-737.** <br>• The committed tree passes. <br>• It fails on each of: `/tmp/other.sock`; `unix:///tmp/x.sock`; `DOCKER_CONTEXT`; `DOCKER_CONFIG`; `CONTAINER_HOST`; `.docker`; `config.json`; `containers.conf`; a start of `podman`. <br>• Its own test function fails on a start of `docker`. <br>• It fails on a folder with no module. |
| J | `tests/architecture/test_e2e_no_skip.py` | 6 — Architecture | as above | **CP-735, CP-737.** <br>• The committed tree passes. <br>• It fails on a planted `pytest.mark.skipif` keyed to Firefox, a planted `pytest.skip(…)` and a planted `xfail`. <br>• It lets through a planted skip of Safari's leg off macOS. <br>• It fails on a folder with no module. |
| J | `tests/architecture/test_e2e_no_fetch.py` | 6 — Architecture | as above | **CP-736, CP-737, CP-747.** <br>• The committed tree passes. <br>• It fails on a container-starting module that raises no `ImageNotBuilt`; on a `/build` path; on a `/images/create` path; on a `Safari(…)` with no driver path; and on an import of `fetch_drivers`. <br>• Its own test function fails on `webdriver.Chrome(` or `webdriver.Firefox(`. <br>• It fails on a folder with no module. |
| J | `tests/integration/test_e2e_collection.py` | 2 — Integration | none — pytest's `pytester`, as a subprocess `--collect-only -q` run of `tests/` with `-p no:cacheprovider` | **CP-742.** No collected id lies under `tests/e2e/`. |
| J | `tests/architecture/test_selenium_imports.py`, `tests/architecture/test_image_definitions.py` | 6 — Architecture | — | **CP-746.** Each docstring line says three browsers, Chrome, Firefox and Safari. `grep -n 'four browsers' products/tracker18/tests/architecture/*.py` finds nothing. |
| — | the existing walks | 6 — Architecture | — | **CP-741.** No addition. `test_copy_stands_alone.py`, `test_selenium_imports.py`, `test_harness_timers.py` and `test_trace.py` already read every module this change adds (§ Verified Claims of the spec). Each new file under `tests/` also passes `check_test_isolation.py` at commit. |
| K | — | — | — | **CP-743.** The card's text ends as CP-743 gives it, and the whole command exits 0 on this Mac (row I, the smoke test, at implementation). |

**Examples not held by a test, and why.** <br>• CP-744's `git diff` row is checked at the seal. <br>• CP-744's empty-home row is the card's own run through the gate tool. <br>• CP-745's network-off run is the owner's, by the spec. <br>• CP-717's "the operator's tracker keeps serving" row holds by construction: the run's tracker binds port 0, never 8018, and saves only in its own temporary folder (row E). No test starts an operator's tracker. <br>• CP-721's "one Safari session at a time" holds by the `browser` fixture's single session scope (§ 4, I), seen in the smoke run. <br>• CP-731's planted `selenium.webdriver.Chrome` row is the QC-74 review at this stage (Architect Review Notes), and code integrity's after it.

**What this change stops proving.** Nothing. No assertion is retired: no signature moves and no
constant is removed, and the two docstrings carry no assertion.

---

## Testing the change from outside the code

- The harness, its legs, its failures, its release lines, its smoke test, its walks and the card's end-to-end run — reached through the browser way in that NFDR § 9 records: none of it, because every one of these behaviours lives in pytest's collection, output and exit status over the product's own test tree, and none lives in a page the tracker serves. The browser way in opens the tracker's pages in headless Chromium, and NFDR § 9 records that a Behave scenario is no evidence for the end-to-end layer's browsers. QA's record for this change reaches the same verdict (`qa_record.md`, *No reach*), and this design adds no scenario.

---

## Records this change makes false

- `docs/nfdr.md` § 9, the bullet *The script has no layer 1 to 4 of its own*, its last sentence:
  "Whether any leg catches a parse error or runs green under that empty home has not been measured,
  because `tests/e2e/` holds no test yet and the card's `Test command:` does not run it (§ 10)."
  This goes false: once this change lands, `tests/e2e/` holds the smoke test and the card runs it.
  → It should say that the card's `Test command:` runs `pytest tests/e2e/` under the gate tool's empty
  home, and that whether a leg catches a `motion.js` parse error is still not measured, because no
  test yet relies on the script.
- `docs/nfdr.md` § 9, the bullet *Layer 5 reads the machine in two ways*: "No run under the gate
  tool itself has been measured, because `tests/e2e/` holds no test yet." This goes false: the gate
  runs the end-to-end layer from this change on. → It should name the first gated run, the seal of
  this change, as the measurement.
- `docs/nfdr.md` § 10's opening paragraph: "Until then the card leaves that run out, by the owner's
  call, because a pytest run that collects nothing fails every seal, so no gate yet runs a row whose
  command is `pytest tests/e2e/`." This goes false: the card runs it. → It should say that the card
  runs `pytest tests/e2e/` since this change, and that a row whose command is `pytest tests/e2e/` is
  gated only as far as its layer-5 test exists.
- `docs/nfdr.md` QC-80, *verified by*: "that change also first puts a test in `tests/e2e/`, which
  brings the card's end-to-end run in (§ 10's opening), so a later exclusion would leave the first
  seal after it running the measurement." This goes false: this change, not the one that writes
  `first-board`'s timing test, is the first to put a test in `tests/e2e/` and bring the run in. →
  It should say that the exclusion lands in the change that writes the timing test, because the
  card's end-to-end run, already in the card, would otherwise run the measurement at that change's
  seal. The rule itself does not move.

Read for this list: `docs/adr/` (README and ADR-0001 to ADR-0008, ADR-0008 in full), `docs/nfdr.md`
§§ 1.2 to 1.4, § 2's QC-76 to QC-88, § 5, § 7, § 9 and § 10, `docs/fdr.md` R-204 (through the spec's
record gap), and `docs/SDD.md` § 3 and § 4 RT-3 to RT-12 and TS-1 to TS-7, with § 11 R-5 and R-6.
Nothing else in them goes false. ADR-0008 and SDD § 4 TS-1 leave the way across and the way the
harness speaks to the socket to this stage, and this design decides both without contradicting them.

---

## Architect Review Notes

- **No part owns the harness (e):** No row of `docs/SDD.md` § 3 owns test code. The harness goes
  in `tests/e2e/`, where NFDR § 9's layer-5 row and QC-74 put it, and its walks go in
  `tests/architecture/`, where § 9 puts layer 6. No § 1.2 import needs allowing. The harness
  imports `main` only in its child entry point, and `errors` for its failure base, and neither is
  a tracker part importing another.
- **The cut is by file (d):** Step 3 cuts one sub-job per affected module of `docs/nfdr.md` § 1.2.
  The whole change sits in the test tree, which § 1.2 does not divide, so the sub-jobs are files,
  or tight pairs of them, ordered by their imports. This is the below-module cut, with its seams
  named.
- **The way across is a forwarding proxy on the machine's loopback (b):** ADR-0008 § Consequences
  and SDD § 4 TS-1 leave the way across to this stage. CP-744 leaves the images as they are, so
  nothing can be added inside the container. The design that keeps QC-86 and QC-31 has these
  properties:
  - the browser's address stays `http://127.0.0.1:<port>`;
  - the browser is told to proxy loopback as well;
  - a harness-run proxy, reached at the runtime's name for the host, hands the request to the
    tracker from `127.0.0.1`, with the `Host` the browser wrote.
  Three alternatives were rejected:
  - opening the tracker by the host's name, which QC-31 refuses (ADR-0008, ruled out);
  - host networking, where on a Mac the runtime's machine has its own loopback (ADR-0008, ruled
    out);
  - Chrome's resolver rules, which do not apply to an IP-literal address and have no Firefox
    counterpart.
  The proxy forwards to one address only, so it opens nothing beyond the tracker. It also refuses
  the browsers' own background requests, which keeps a run off the network by construction.
- **The runtime's name for the host is Podman's (b):** `host.containers.internal` is the one name
  ADR-0008 measured reaching a server bound only to the Mac's loopback. Other runtimes use another
  name: Docker Desktop uses `host.docker.internal`. On Linux, a proxy bound to loopback alone may be
  out of reach from a container's bridge network. Neither is owed today: the gate runs on the
  owner's Mac (NFDR § 8), and no Linux run is owed (SDD § 11 R-10). Under such a runtime, the
  smoke test fails visibly, because the page does not open; it is not skipped. A runtime this
  design does not reach is a later change to `way_across.py` and `drivers.py` alone.
- **How the harness speaks to the socket (b):** It sends HTTP/1.1 from the standard library
  (`http.client` over `AF_UNIX`), one request per connection, with each read bounded by CP-725's 30
  seconds. That adds no dependency, so neither lock file nor QC-39 or QC-40 moves, and it uses no
  client program (CP-724).
- **The image is found by listing and created by ID (b):** CP-719 fixes a closed set of three
  forms, and CP-720 forbids a pull. Matching `RepoTags` exactly against the three forms realizes
  the closed set by construction. A name lookup could resolve a short name through a registry
  search, and so find `registry.example/…`. Creating the container from the image ID realizes the
  no-pull rule by construction, because an ID names an image already in the store, and no runtime
  can pull it.
- **The refusal to pull the QC-76 walk keys on (b):** QC-76's walk fails "when the harness module
  that starts a browser container names no refusal to pull". The named form is the `ImageNotBuilt`
  raise in `containers.py`, the module that names `/containers/create`. That raise is where the leg
  fails instead of pulling. The walk also fails on any naming of the pull path.
- **What "the page opens" means, by construction (b):** CP-730 leaves the test to this stage.
  `page_opened` reads three facts the browser reports about its own document, and reads no title,
  string or element the tracker writes:
  - the document's address is the one opened, which rules out the browser's own error page;
  - the navigation status is 200 where the browser reports one;
  - the body is not empty, which rules out the tracker's refusal, sent with an empty body
    (`web/routes.py:313`).
  The negative forms are checked at layer 1 (§ 5, G). No committed test may open a refused page,
  because QC-86 holds every leg to the tracker's own address.
- **One browser at a time, by the fixture's scope (b):** SDD § 11 R-5 has Safari's leg run alone
  and in order. A single session-scoped `browser` fixture with three params realizes it, because
  pytest finishes one param's instance before it sets up the next. It holds for all three legs,
  with no lock.
- **A leg that cannot start shows as an error, not a skip (b):** A failure raised in the `browser`
  fixture's setup is reported by pytest as an error on each of that leg's tests. That is a failure
  of the run (exit 1), never a skip or an `xfail`, which is what CP-725 to CP-728 ask. An
  unexpected error propagates unchanged, and pytest prints it, which carries the error CP-728
  asks for.
- **Safari off macOS is not collected (b):** CP-722 leaves the choice open. `legs_for(on_mac)`
  leaves Safari out of the params, so there is no committed skip, and the QC-82 walk lets nothing
  through on the committed tree. It still lets a planted Safari-off-macOS skip through, as CP-735
  asks.
- **Every skip under `tests/e2e/` counts as keyed to a browser (b):** CP-735 fails a skip "keyed
  to a browser". Every end-to-end test runs once per leg (CP-716), so any skip there removes a
  leg's run, and the walk reads every `skip`, `skipif` and `xfail` as keyed to one. It lets
  through only the Safari-off-macOS form.
- **Safari's failures (b):** CP-727 asks for `safaridriver --enable` when the driver is not turned
  on. A Safari leg that cannot start always names it and carries the error, which also meets
  CP-728. That way, the harness never matches Apple's message text, which this record cannot read
  (SDD § 11 R-5). The cost is a reminder of the enable step on a Safari failure with another cause,
  next to that failure's own error.
- **"A host handed to `main`" (b):** CP-717 requires the tracker on a port of the run's own, so a
  test hands `main.start` an address. QC-86 forbids handing `main` "another host". So the walk
  fails on a host other than the literal `"127.0.0.1"`, and lets `("127.0.0.1", 0)` through. Port
  0 makes the tracker bind a free port, which its ready line names, so the run's port is never
  8018, by construction. The child program is a module, not a `-c` string, so the walk reads the
  call.
- **The two checks beside the walks (d):** CP-724 keeps the `docker` client out, and CP-747 keeps
  the driver manager out of every leg. The spec keeps QC-88's walk list as QC-88 sets it (Locked
  Answers, Gap 6), and names no walk for CP-747. Each is its own test function, beside the walk it
  sits with, and leaves that walk's failure list unchanged.
- **Release line order (b):** CP-729 fixes one line per browser and its shape, and not the order.
  The lines follow the leg order, Chrome, Firefox, Safari.
- **CP-742 gets a test (b):** The collection rule is kept, not changed, and the spec only probed it.
  A `pytester` collect-only run fixes it as a check, because this change is the first to give
  `tests/e2e/` modules the walks and the run read.
- **Packets read (d):** Pre-flight reads every concern file each resolved packet routes. The
  JavaScript and Shell routers were opened. Their concern files were not read, because this change
  writes no `.js`, `.mjs`, `.cjs` or shell file. `PROBE` is a string in a Python module, run by the
  browser, and no file the JavaScript packet claims. The Python packet binds every module here.
  Every module is handed its collaborators, and the end-to-end `conftest.py` is the one place they
  are built. The harness's failures derive from `errors.py`'s single base
  (`arch_defaults_python.md` § Exception hierarchy). Unit tests use checked mocks. The new modules
  carry no `__version__` marker. They are test-tree modules, like `tests/fakes.py`,
  `tests/timed_run.py` and `tests/conftest.py`, which carry none, and the packet's marker rule is
  stated for non-test modules. This conflicts with no packet line, so no packet departure is
  handed on.
- **QC-74 — the review this stage owns, performed (verdict: holds):** Every route by which a test
  could reach a browser, an image or the runtime is closed, so it can replace each without touching
  a test above the harness:
  - Selenium is imported by `drivers.py` alone.
  - The image names, the image lookup and the container lifecycle are `containers.py`'s alone.
  - The runtime is reached through `runtime.py`'s `Engine` alone.
  - A test reaches a browser only as a `DrivenBrowser` from the `browser` fixture, which exposes no
    Selenium type (CP-731).
  Replacing Selenium touches `drivers.py`. Replacing a browser's image or its build definition
  touches the definition, and the leg's command in `legs.py`. Replacing the way a browser is
  started from the runtime touches `containers.py` and `legs.py`. Each of these sits under
  `tests/e2e/`. The smoke test names none of them. A planted test that imports
  `selenium.webdriver.Chrome` and builds its own driver breaks this review, and is a code-integrity
  finding.
- **QC-48 — the review this stage owns for a change that adds a test reading the clock (verdict:
  holds):** This change adds bounded waits, and no bar on the tracker's speed:
  - the socket's 30-second answer bound (CP-725);
  - the ready-line deadline for the run's tracker;
  - the wait for a driver to report ready;
  - the proxy's per-socket timeouts.
  Each fails a wait that never ends. None fails because the tracker took longer than a bar. The
  smoke test times nothing (CP-730). No harness test calls `tests/timed_run.py`, so the QC-48 walk
  is untouched.
- **QC-40 — the browser half's review (verdict: nothing this change moves):** This change adds no
  dependency, and touches neither lock file, either image, nor the `.behave/` pin, which still reads
  `playwright==1.65.1`. RN-20's dated exception for that pin runs until 2027-01-15. This run did not
  read the vendors' security releases again.
- **The other reviews delegated to this stage do not apply here:** QC-80's, because this change
  writes no `first-board` timing test. QC-87's and QC-39's lock-file review, because no build
  definition, build command or lock file changes. QC-27's, QC-23's and QC-73's, because nothing
  under `web/` changes.
- **Not a records defect — the instructions' socket step:** FDR R-204, SDD § 4 TS-1 and ADR-0008
  have a failing leg name the instructions' step for making a socket. NFDR QC-88 names it "once the
  instructions carry it". These can all hold. The step does not exist yet, so QC-88's condition says
  when the naming falls due, and no statement forbids what this design does. QC-88's own check
  (CP-740) asks for `DOCKER_HOST` alone. The spec's record gap in `deferred_decisions.md` stands as
  written, and this run adds no entry to it.
- **CP-745 is the owner's run (b):** The network-off run needs nothing built beyond what CP-720
  and the proxy's single target already give. Every run stays off the network, so the owner's run
  is the same run with the network off. The spec's standing review item 7, where that run's result
  is recorded, is not this stage's to settle.
