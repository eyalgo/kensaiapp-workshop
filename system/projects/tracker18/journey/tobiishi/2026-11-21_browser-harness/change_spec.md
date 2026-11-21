# Change Spec — the end-to-end browser harness, its checks, and the card's end-to-end run

**Date:** 2026-11-21
**Category:** nfdr
**Behaviour:** changing
**Request:** the **Request** of `change_request.md` in this folder, read whole. It gives tracker18 one end-to-end fixture under `products/tracker18/tests/e2e/` that starts the tracker and drives Chrome and Firefox from the images `images/build.sh` built and Safari through macOS's own `safaridriver`; the runtime reached through one socket; a leg that cannot start failing and naming the missing step; one release line per browser; one smoke test per browser; four layer-6 walks, a `pytest` test of the `DOCKER_HOST` reading and a `pytester` test of the release lines; and the card's `Test command:` ending again with the end-to-end run. It names the station `tracker18 · shukuba · 2026-11-21_browser-harness` and its eight reached-when bars as the change's acceptance.
**Language resolution:** Python — step 1, `project.md` `Languages:` — `languages/python/README.md`; JavaScript — step 1, `project.md` `Languages:` — `languages/javascript/README.md`; Shell — step 1, `project.md` `Languages:` — `languages/shell/README.md`

**Review folded:** 72774831c7afa921

---

## Change Summary

`tests/e2e/` holds nothing today but a `.gitkeep`, so the card cannot run the end-to-end layer: pytest
exits 5 on a folder with no test. This change adds the harness that starts a tracker and drives each
supported browser at it, the failures that say why a browser could not start, the release line each
browser prints, a smoke test per browser, and the checks NFDR QC-76, QC-82, QC-86 and QC-88 name. It
puts `pytest products/tracker18/tests/e2e/` back at the end of the card's `Test command:`. Nothing in
the tracker itself changes.

---

## Rules

### The legs — what one end-to-end run drives

- **CP-716:** `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` runs
  every end-to-end test once in Chrome and once in Firefox on every machine, and once in Safari where
  the machine runs macOS (SDD § 4 TS-1; ADR-0008 § Decision, *Every browser, every test*). Each
  collected end-to-end test's id names the browser it runs in, so on this Mac
  `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ --collect-only -q`
  lists at least one test for each of Chrome, Firefox and Safari.
- **CP-717:** The tracker a run drives is started by `main` with the listener and the request check it
  ships with, on `127.0.0.1`, on a port of the run's own, and with its saved data in a folder of the
  run's own temporary space (SDD § 4 TS-1, "a tracker started by `main` on a location and a port of the
  test's own"; NFDR QC-86). A run neither uses nor disturbs a tracker the operator has running at
  `127.0.0.1:8018`, and leaves the operator's saved data under the product's `data/` folder unchanged.
- **CP-718:** Every page a leg opens is addressed at `http://127.0.0.1:<port>`, `<port>` being the
  port of the tracker CP-717 started (NFDR QC-86). No test hands `main` or `web` a host, a listener or
  a request check of its own to make the tracker reachable from a container (NFDR QC-86).
- **CP-719:** The Chrome leg and the Firefox leg each start their browser from the image whose name
  is the value on the one `# tracker18-image:` line of `images/chrome/Dockerfile` and
  `images/firefox/Dockerfile` respectively, read from that line when the run starts. Nothing under
  `tests/e2e/` writes either image name a second time, and
  `grep -rn 'tracker18-image' products/tracker18/tests/e2e --include='*.py'` matches in the module that
  starts a browser container. The image is found when the runtime lists it under any of three forms
  of that name: the bare name, the name under `localhost/` (Podman, as the request says), and the name
  under `docker.io/library/` (Podman Engine 6.1.3 on this Mac, § Verified Claims). These three are the
  set this rule fixes. Where a runtime lists a locally built image under any other form, it is outside
  this rule, and there the leg fails as CP-726 says.
- **CP-720:** A run never builds, pulls or fetches anything: it starts each browser container only
  from an image already in the runtime's store, and refuses to pull one (NFDR QC-76; ADR-0008 § Decision,
  *A run never builds or pulls*).
- **CP-721:** The Safari leg drives Safari through macOS's own driver, started at a driver path the
  harness names, `/usr/bin/safaridriver`, so Selenium's driver manager does not run (NFDR QC-76;
  ADR-0008 § Decision). The Safari leg runs alone and in order: at no moment does a run hold two
  Safari sessions (SDD § 11 R-5).
- **CP-722:** On a machine that does not run macOS, the Safari leg does not run, and that is the only
  leg a run may leave unrun (NFDR QC-82, its walk's one exception; SDD § 4 TS-1). Whether the run
  reports that leg as skipped or does not collect it is not fixed here.
- **CP-747:** No leg runs Selenium's driver manager, the `selenium-manager` program Selenium's package
  carries: not the Safari leg (CP-721), and not the Chrome leg or the Firefox leg, which drive the
  browser and the driver their image carries (ADR-0008 § Decision, the Safari bullet, "Selenium's
  driver manager is not used for it or for anything else"; SDD § 4 RT-4).

### The one socket

- **CP-723:** Every request the harness makes of the container runtime goes to one socket path, read
  from `DOCKER_HOST` the way `images/build.sh` reads it (NFDR QC-88; SDD § 4 RT-4, TS-1):
  - `DOCKER_HOST` not set, or set to the empty string → `/var/run/docker.sock`;
  - `unix://` followed by an absolute path → that path;
  - an absolute path → that path;
  - any other value (`tcp://…`, `unix://` followed by a relative path, a relative path) → no request is
    made, and the Chrome and Firefox legs fail with a message naming `DOCKER_HOST`, the value it holds,
    and the two forms it may take.
- **CP-724:** The harness reaches the runtime through no client program of the machine's and through
  nothing under the home. No file under `tests/e2e/` names a path under the home or looks the home up;
  reads `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`; names `.docker`, `config.json` or
  `containers.conf`; or starts `podman` (NFDR QC-88). No file under `tests/e2e/` starts `docker`
  either: the request says the harness reaches the runtime "through no client of the machine's".

### A leg that cannot start fails, and names the missing step

- **CP-725:** When nothing listens at the socket path CP-723 read, or the socket refuses the
  connection, or it gives no answer, the Chrome leg and the Firefox leg each fail, with a message that
  names `DOCKER_HOST` and the socket path tried. Neither is skipped (NFDR QC-82, QC-88; SDD § 11 R-6).
  A socket that accepted the connection gives no answer when it has sent no reply 30 seconds after
  the harness's request: the leg fails then and waits no longer. That bound is how long the harness
  waits, not a speed bar (NFDR QC-48).
- **CP-726:** When the runtime answers and holds no image under the name CP-719 read, that leg fails,
  with a message that names the image and the build command `images/build.sh`. It is not skipped, and
  nothing is built or pulled (NFDR QC-76, QC-82; ADR-0008 § Decision).
- **CP-727:** On macOS, when Safari's driver is not turned on, the Safari leg fails with a message that
  names `safaridriver --enable`. It is not skipped, and the run does not turn the driver on (NFDR
  QC-82; SDD § 11 R-5).
- **CP-728:** A leg whose browser cannot start for any cause not named in CP-723, CP-725, CP-726 or
  CP-727 fails, with a message that carries the error the start met. The domain this rule spans is
  every way a leg's browser can fail to start; the three named causes are members of it, and the rest
  are not listed here. No leg is skipped, marked `xfail` or left unrun for any cause but CP-722's
  (NFDR QC-82).

### The release lines

- **CP-729:** Every end-to-end run prints, in its output, exactly one line for each browser it drove,
  of the form `<Browser> release: <version>`. `<Browser>` is `Chrome`, `Firefox` or `Safari`.
  `<version>` is the browser version the driver reported for that browser's session, unchanged (SDD § 4
  TS-1, "read from the driver's reported browser version"; NFDR QC-82). A browser gets one line however
  many of its tests ran, and gets it whether its tests passed or failed. A browser whose leg did not
  start gets no line, because the run drove no release of it.

### The smoke tests

- **CP-730:** `tests/e2e/` holds one smoke test, run in each browser per CP-716. In each browser it
  opens `http://127.0.0.1:<port>/` and passes when the page opens and the driver names a release (a
  non-empty browser version). The page opens when the tracker answered the browser's request for that
  address with a page and not with a refusal, and the browser shows that page and not an error page
  of its own. The test reads no title, string or element the tracker writes, and checks no other
  tracker behaviour and no speed (NFDR QC-48; the station's guardrail). How it tells a served page
  from a refusal or an error page is `development-design`'s. A bound on how long it waits for the page
  is not a speed bar (NFDR QC-48).
- **CP-731:** A test under `tests/e2e/` gets its browser only from the harness's fixture, and names no
  Selenium type, no image and no container runtime outside the harness's own fixtures (NFDR QC-74; its
  verification is the review at `development-design` when a change touches the harness).
- **CP-732:** When a run ends, passed, failed or stopped by an error in a leg, no container it started
  is still running.

### The layer-6 walks of `tests/e2e/`

Each walk below is plain pytest under `products/tracker18/tests/architecture/`, collected and run by
`pytest products/tracker18/tests/`. Each passes on the committed tree, and each failure it names is
shown by a case that plants that form in a temporary copy of `tests/e2e/` made in the test's own
temporary folder, never in the product's tree.

- **CP-733:** The QC-86 walk fails on a page address under `tests/e2e/` whose host is not `127.0.0.1`,
  and on a host, a listener or a request check handed to `main` or `web` from a test (NFDR QC-86,
  *verified by*).
- **CP-734:** The QC-88 walk fails on a socket path other than `DOCKER_HOST`'s value and
  `/var/run/docker.sock`; on `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`; on a runtime client's
  settings named by `.docker`, `config.json` or `containers.conf`; and on a start of `podman` (NFDR
  QC-88, *verified by*).
- **CP-735:** The QC-82 walk fails on a `skip`, `skipif` or `xfail` marker or call keyed to a browser,
  and lets through one only where it is keyed to Safari's leg on a machine that does not run macOS
  (NFDR QC-82, *verified by*).
- **CP-736:** The QC-76 walk fails when the module that starts a browser container names no refusal to
  pull; on any call under `tests/e2e/` that builds an image; when the module that creates the Safari
  driver hands it no driver path; and on an import of `tests/e2e/fetch_drivers.py` from any test (NFDR
  QC-76, *verified by*).
- **CP-737:** Each of the four walks fails when `tests/e2e/` holds no Python module to read, so a walk
  that read nothing cannot pass (NFDR § 9, *Layers 6 and 7 are QA-owned*: "every walk fails when the
  directory or file it reads holds nothing").

### The harness's own tests

Each test below is collected and run by `pytest products/tracker18/tests/`, and passes on a machine
with no container runtime and no browser (NFDR § 10, the QC-82 and QC-88 rows, "`pytest tests/` ·
layer 6 and the harness test"; NFDR § 9, "Layers 1 to 4 and 6 need no browser, no container runtime").

- **CP-738:** A `pytest` test of the harness's `DOCKER_HOST` reading fails unless every value CP-723
  lists gives the socket path or the refusal CP-723 states for it: not set, empty,
  `unix:///<absolute path>`, `/<absolute path>`, `tcp://…`, `unix://<relative path>` and a relative
  path among them. These are the verdicts `images/build.sh` gives the same values (§ Verified Claims).
- **CP-739:** A test of the harness, run under pytest's own `pytester`, fails when a run's output lacks
  the CP-729 line for a browser the run drove (NFDR QC-82, *verified by*).
- **CP-740:** A test of the harness, run under pytest's own `pytester`, points `DOCKER_HOST` at a path
  in its own temporary folder where nothing listens, and fails unless the Chrome leg and the Firefox
  leg each fail with a message naming `DOCKER_HOST` (NFDR QC-88, *verified by*).

### The checks that already stand

- **CP-741:** Every module this change adds passes, unchanged, the layer-6 walks that already read
  `tests/`: the QC-72 walk of `tests/architecture/test_copy_stands_alone.py` (no `sys.path` change, no
  module loaded from a file path, no `tracker17` path segment), the QC-74 and QC-19 walk of
  `tests/architecture/test_selenium_imports.py` (only a module under `tests/e2e/` imports `selenium`),
  the QC-48 walk of `tests/architecture/test_harness_timers.py`, and the QC-11 pointer test of
  `tests/architecture/test_trace.py` (every test module's docstring names a requirement or an
  acceptance criterion the SRS accepts, and every path a docstring or comment names exists). Every file
  it adds under `tests/`
  passes the commit-time isolation check NFDR QC-88 names, `<CORE>/tools/check_test_isolation.py`.
- **CP-742:** `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` still
  collects nothing under `tests/e2e/`, and the end-to-end tests run only where the command names
  `tests/e2e/` (`tests/conftest.py`, the collection rule).

### The card

- **CP-743:** The project card's `Test command:` (`system/projects/tracker18/project.md`) is the
  command it holds today with
  ` && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` added at its
  end, after `pytest products/tracker18/tests/`. Nothing else on the card changes. On this Mac, with
  both images built and Safari's driver turned on, the whole command exits 0 and its output holds one
  CP-729 line for each of Chrome, Firefox and Safari.

### What stays as it is

- **CP-744:** `main.py`, `domain/`, `application/`, `persistence/` and `web/` are not changed, and
  the tracker's listener stays on loopback only and its `Host` check refuses every other name, as
  today (NFDR QC-86; QC-30, QC-31). `images/chrome/Dockerfile`, `images/firefox/Dockerfile` and
  `images/build.sh` are not changed (NFDR QC-76, QC-87; the station's guardrail). The gate tool's
  empty home stays as it is: this change asks no change of it, in shared core or anywhere else, and
  the end-to-end run reaches the runtime under it only through CP-723's socket, which ADR-0008
  § Consequences and NFDR § 9, its second layer-5 bullet, record the empty home passing through as it
  stands (NFDR QC-88; the station's guardrail).
- **CP-745:** With both images built, `pytest products/tracker18/tests/e2e/` exits 0 with the
  machine's network turned off (NFDR QC-76, *verified by*, "the network-off run of SRS AC-2"; SDD § 4
  TS-1). That run is the owner's: SRS AC-2 asks for it with the machine's network off, and a run of the
  pipeline cannot turn the network off without cutting its own connection.

### Found while walking

- **CP-746:** The module docstrings of `tests/architecture/test_selenium_imports.py` (line 3) and
  `tests/architecture/test_image_definitions.py` (line 4) stop saying "each of the four browsers"
  and say the three SRS NFR-13 names, Chrome, Firefox and Safari. SRS NFR-11 now points at NFR-13's
  three browsers, and Edge is in no leg (ADR-0008). Nothing else in either file changes.

---

## Examples

| Scenario | Expected behavior | Rule |
|---|---|---|
| This Mac, both images built, Safari's driver on, `pytest tests/e2e/ --collect-only -q` | Lists the smoke test three times, each id naming its browser: Chrome, Firefox, Safari | CP-716 |
| A Linux machine with a runtime and both images built | The smoke test runs in Chrome and in Firefox; no Safari leg runs, and nothing else is skipped | CP-716, CP-722 |
| The operator's tracker18 is running at `127.0.0.1:8018` with saved projects, and the end-to-end run starts | The run passes on its own port and its own saved data; the operator's tracker keeps serving and its saved file is byte for byte as it was | CP-717 |
| The Chrome leg opens the tracker | The browser's address is `http://127.0.0.1:<port>/`, the tracker's own port; the tracker serves the page and does not refuse it, as it refuses another host name with 403 | CP-718, CP-730 |
| The Chrome definition's line reads `# tracker18-image: tracker18-chrome:e2e`, and Podman lists it as `docker.io/library/tracker18-chrome:e2e` | The Chrome leg finds and starts that image | CP-719 |
| The same, with the runtime listing it as `localhost/tracker18-chrome:e2e` | The Chrome leg finds and starts that image | CP-719 |
| The same, with the runtime listing it as `tracker18-chrome:e2e`, the bare name | The Chrome leg finds and starts that image | CP-719 |
| The same, with the runtime listing it only as `registry.example/tracker18-chrome:e2e` | The Chrome leg fails as CP-726 says, naming `tracker18-chrome:e2e` and `images/build.sh` | CP-719, CP-726 |
| The definition's line is changed to `tracker18-chrome:next` and that image is built | The Chrome leg starts `tracker18-chrome:next`; no file under `tests/e2e/` changed | CP-719 |
| The Firefox image is not in the store | The Firefox leg fails, naming `tracker18-firefox:e2e` and `images/build.sh`; nothing is pulled or built; Chrome and Safari still run | CP-720, CP-726 |
| A run on this Mac | Safari is driven through `/usr/bin/safaridriver`; one Safari session at a time | CP-721 |
| A full run on this Mac | Selenium's driver manager is started by none of the three legs | CP-747 |
| `DOCKER_HOST` not set | Requests go to `/var/run/docker.sock` | CP-723 |
| `DOCKER_HOST=""` | Requests go to `/var/run/docker.sock` | CP-723 |
| `DOCKER_HOST=unix:///run/user/1000/podman/podman.sock` | Requests go to `/run/user/1000/podman/podman.sock` | CP-723 |
| `DOCKER_HOST=/run/user/1000/podman/podman.sock` | Requests go to `/run/user/1000/podman/podman.sock` | CP-723 |
| `DOCKER_HOST=tcp://127.0.0.1:2375` | No request is made; Chrome and Firefox fail, naming `DOCKER_HOST`, `tcp://127.0.0.1:2375` and the two forms it may take | CP-723 |
| A planted `tests/e2e/` copy whose module reads `DOCKER_CONTEXT` | The QC-88 walk fails on it | CP-724, CP-734 |
| `DOCKER_HOST` names a path in a temporary folder where nothing listens | Chrome and Firefox each fail, naming `DOCKER_HOST` and that path; neither is skipped | CP-725, CP-740 |
| `DOCKER_HOST` names a socket that accepts the connection and never replies | 30 seconds after the harness's request, Chrome and Firefox each fail, naming `DOCKER_HOST` and that path; neither is skipped | CP-725 |
| On this Mac, Safari's driver was never turned on | The Safari leg fails, naming `safaridriver --enable`; it is not skipped | CP-727 |
| The Chrome container starts and its driver refuses the session | The Chrome leg fails with the driver's error; it is not skipped | CP-728 |
| A full run on this Mac with everything in place | Its output holds `Chrome release: <version>`, `Firefox release: <version>` and `Safari release: <version>`, one line each, the versions as each driver reported them, and it exits 0 | CP-729, CP-743 |
| The Firefox leg's smoke test fails after its session started | Its output still holds `Firefox release: <version>` | CP-729 |
| The Chrome leg could not start | Its output holds no `Chrome release:` line | CP-729 |
| The smoke test in each browser | Passes on a page the tracker served at `http://127.0.0.1:<port>/` with a non-empty version; it reads no title or string of the tracker's, and times nothing | CP-730 |
| The smoke test, where the tracker refused the request, or the browser shows its own error page | Fails | CP-730 |
| A planted test under `tests/e2e/` that imports `selenium.webdriver.Chrome` and builds its own driver | Fails the `development-design` review of QC-74 | CP-731 |
| A run whose Firefox leg fails mid-way | When it ends, no container it started is still running | CP-732 |
| A planted copy that opens `http://localhost:<port>/` | The QC-86 walk fails on it | CP-733 |
| A planted copy that hands `main` a host of its own | The QC-86 walk fails on it | CP-733 |
| A planted copy naming the socket `/tmp/other.sock` | The QC-88 walk fails on it | CP-734 |
| A planted copy that runs `podman` | The QC-88 walk fails on it | CP-734 |
| A planted copy with `pytest.mark.skipif` keyed to Firefox | The QC-82 walk fails on it | CP-735 |
| The committed skip of Safari's leg off macOS, if the design uses one | The QC-82 walk lets it through | CP-735 |
| A planted copy whose container-starting module names no refusal to pull | The QC-76 walk fails on it | CP-736 |
| A planted copy that imports `fetch_drivers` | The QC-76 walk fails on it | CP-736 |
| A planted copy of `tests/e2e/` holding no Python module | Each of the four walks fails | CP-737 |
| The `DOCKER_HOST` reading test, on a machine with no container runtime | Passes, checking each value CP-723 lists | CP-738 |
| A `pytester` run whose harness drove Firefox and whose output lacks `Firefox release:` | The CP-739 test fails | CP-739 |
| A new harness module that does `sys.path.insert(…)` | `test_copy_stands_alone.py` fails | CP-741 |
| A new module under `tests/e2e/` whose docstring names no SRS requirement or acceptance criterion | `test_trace.py` fails | CP-741 |
| `pytest products/tracker18/tests/ --collect-only` after the change | Lists no test under `tests/e2e/` | CP-742 |
| The card's `Test command:` after the change | Its text ends `… pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`, and it exits 0 on this Mac | CP-743 |
| `git diff main -- products/tracker18/main.py products/tracker18/domain products/tracker18/application products/tracker18/persistence products/tracker18/web products/tracker18/images` at the seal | Empty | CP-744 |
| The card's `Test command:` run under the gate tool's empty home, as the gate runs it | The end-to-end run reaches the runtime through CP-723's socket, and nothing about the empty home was changed for it | CP-744, CP-743 |
| The owner runs `pytest tests/e2e/` with the Mac's network turned off, both images built | Exits 0 | CP-745 |
| `grep -n 'four browsers' products/tracker18/tests/architecture/*.py` after the change | Finds nothing | CP-746 |

---

## Verified Claims

Every row was checked on this branch's base, commit `c3d12dea`, in the change worktree or in a
disposable clone of it.

| Claim | Verified by | What came back |
|---|---|---|
| `tests/e2e/` holds no module today, only `.gitkeep` (Change Summary; CP-737) | `ls -A products/tracker18/tests/e2e`; `git ls-files products/tracker18/tests/e2e` | `.gitkeep`, one tracked file |
| pytest exits 5 on today's empty `tests/e2e/` (Change Summary) | in a disposable clone at `c3d12dea`: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -q` | `no tests ran`, exit 5 |
| `pytest products/tracker18/tests/` collects nothing under `tests/e2e/`, and naming the folder collects it (CP-742) | in the same clone, a probe `tests/e2e/test_probe.py` planted, then `pytest products/tracker18/tests/e2e/ --collect-only -q` and `pytest products/tracker18/tests/ --collect-only -q`, counting `e2e/` ids | the e2e run collected `tests/e2e/test_probe.py::test_probe`; the whole-suite run collected 3617 tests and 0 under `e2e/`. Base `c3d12dea`, holds |
| No module names `fetch_drivers` (CP-736) | `grep -rn 'fetch_drivers' products/tracker18 --include='*.py' --exclude-dir=.venv` | nothing, exit 1 |
| Each definition has one `# tracker18-image:` line (CP-719) | `grep -n 'tracker18-image' products/tracker18/images/*/Dockerfile` | `images/chrome/Dockerfile:1:# tracker18-image: tracker18-chrome:e2e`; `images/firefox/Dockerfile:1:# tracker18-image: tracker18-firefox:e2e` |
| `images/build.sh` reads `DOCKER_HOST` as CP-723 states (CP-723, CP-738) | `images/build.sh` run with `BUILD_CURL` set to a stand-in that answers nothing, once per value, its first output line read and its exit status recorded | not set and empty → "No container runtime answered at /var/run/docker.sock"; `unix:///tmp/none/a.sock` → "…at /tmp/none/a.sock"; `/tmp/none/b.sock` → "…at /tmp/none/b.sock"; `tcp://127.0.0.1:2375`, `unix://relative.sock` and `relative.sock` → "DOCKER_HOST is set to '…', which isn't a form the build command reads"; exit 1 on a refusal and on no answer |
| The runtime on this Mac lists the built images under `docker.io/library/`, not `localhost/`, and a lookup by the line's bare name finds them (CP-719) | `curl --unix-socket /var/run/docker.sock` to the Engine API: `/version`, `/images/json`, and `/images/<name>/json` for `tracker18-chrome:e2e`, `tracker18-firefox:e2e` and `localhost/tracker18-chrome:e2e` | Podman Engine 6.1.3, `linux/arm64`; tags `docker.io/library/tracker18-chrome:e2e` and `docker.io/library/tracker18-firefox:e2e`; the two bare names → 200, `localhost/tracker18-chrome:e2e` → 404. `DOCKER_HOST` was not set, and `/var/run/docker.sock` is a link to the Podman machine's socket under the home folder, as NFDR § 9 records |
| macOS's own driver is at `/usr/bin/safaridriver` (CP-721) | `ls -l /usr/bin/safaridriver` | a link, owned by root, into the system's cryptex. Whether it is turned on was not checked: that needs a session start, and turning it on is the owner's |
| `main` takes no argument, and `start(address, location)` starts a tracker on a given address and saved-data location (CP-717) | `main.py:106` and `main.py:197`, read | `def start(address: tuple[str, int], location: Path) -> int`; `def main(argv=None)` returns `start(ADDRESS, DEFAULT_LOCATION)` |
| The first page answers at `127.0.0.1` and its port, and another host name is refused (CP-718, CP-730; the title is recorded as read and is no longer a rule's) | a tracker started at the base with `start(("127.0.0.1", 18977), <scratch>/data)`, then `curl http://127.0.0.1:18977/` and the same with `Host: localhost:18977` | its ready line named `http://127.0.0.1:18977`; the page carried `<title>Projects - tracker18</title>`; the `localhost` request got 403 |
| The listener stays on loopback and the `Host` check refuses other names (CP-744, left unchanged) | `uv run --locked --project products/tracker18 pytest -q products/tracker18/tests/unit/test_address.py::test_the_address_host_is_loopback products/tracker18/tests/integration/test_routes.py::test_a_wrong_host_is_refused` | base `c3d12dea`: 5 passed |
| The card's `Test command:` ends with `pytest products/tracker18/tests/` today, and that part stays (CP-743, left unchanged) | `system/projects/tracker18/project.md` line 10, read; the whole command run at the base in the change worktree | the text ends `… pytest products/tracker18/tests/`. The run's Ruff format, Ruff lint and mypy steps passed, since pytest started after them; pytest reached 67% of the suite with no failure and one skip before this run's 30-minute bound stopped it, while another instance's suite was loading the machine. **Not a full verdict**: the whole command's exit 0 is CP-743's acceptance, run at `development-implementation` |
| The README carries no step for making a socket today (Out of Scope, the instructions' step) | `grep -c -i 'DOCKER_HOST\|socket' products/tracker18/README.md` | 0 |
| The standing walks CP-741 names read `tests/e2e/` (CP-741) | `tests/architecture/test_trace.py:31`, `:295-296` and `:344`, and `tests/architecture/test_copy_stands_alone.py:36`, read | the pointer sweep reads every `*.py` under the product root but `.behave`, `.venv` and `__pycache__`, and its docstring check reads every `tests/**/test_*.py`; the QC-72 walk walks the whole root with `os.walk`. Neither skips `tests/e2e/` |
| The two docstrings name four browsers (CP-746) | `grep -rn -i 'four browsers' products/tracker18/tests --include='*.py'` | `tests/architecture/test_selenium_imports.py:3` and `tests/architecture/test_image_definitions.py:4` |
| Language rendering | No rule pins output that renders a language-level fact. The release line's version is the browser's own value, as the driver reports it; the messages and the line's shape are this product's choices | no rendering row is owed; the three packets decide no rule |

---

## Out of Scope

- **The carried end-to-end tests** (first project, tasks, start command, unreadable data) and their run
  in each browser, `first-board`'s 1,000-slab timing test of NFDR QC-80 among them, with the card's
  exclusion of that test, which QC-80 puts on the change that writes it. That is the station
  `carried-e2e-through-browsers` on the seed
  `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`.
- **The page-requests test** of SRS AC-11, and the loopback-only network-off run a session can make —
  the station `network-off-run`. CP-745 states the owner's network-off run of what this change adds.
- **The README's setup text** — the station `setup-text`.
- **Naming the instructions' step for making a socket in CP-725's message.** This line hands on a
  behaviour of the message, not a test or check a record requires, so it is not the kind of exclusion
  Gap 16 rules out. FDR R-204, its last sentence, SDD § 4 TS-1 and ADR-0008 § Decision, the one-socket
  bullet, have the failing legs name that step as well as `DOCKER_HOST`, with no condition; NFDR QC-88
  names it "once the instructions carry it". The check the records require of the message, QC-88's
  `pytester` test (CP-740), asks for `DOCKER_HOST` alone, and it stays in this change. The step itself
  is the README's, which holds no such step today (`products/tracker18/README.md`, no line naming
  `DOCKER_HOST` or a socket), and the request puts "the README's setup text (`setup-text`)" out of this
  change, so the message has no step to name until `setup-text` writes it. CP-725 names `DOCKER_HOST`
  and the path tried; it states nothing on the step either way. Parked in `deferred_decisions.md` as a
  record gap, which names all four records, so `shukuba-refine` places it.
- **The tracker's own code, its listener and its `Host` check**, the image definitions and
  `images/build.sh`, and the gate tool's empty home: none of them changes (CP-744, its first, second
  and third sentences).
- **How the browser in a container reaches `127.0.0.1` on the machine, and how the harness speaks to
  the socket** — both `development-design`'s (SDD § 4 TS-1; ADR-0008 § Consequences), inside CP-718,
  CP-720, CP-723, CP-724 and CP-744.
- **Edge, Windows and a Linux run.** Edge is in no leg (ADR-0008). Windows is not supported (SDD § 4
  RT-3). No run on Linux is owed (SDD § 11 R-10).
- **The wording of every message**, beyond what CP-723 and CP-725 to CP-728 say each must name.

---

## Locked Answers (the divergence record — self-review 2026-11-21)

- **Gap 1 — the image's listed name (b), correcting the request's premise:** the request says Podman
  lists a built image with a `localhost/` prefix. On this Mac, Podman Engine 6.1.3 lists both images
  under `docker.io/library/`, and a lookup under `localhost/` answers 404 (§ Verified Claims). CP-719
  fixes three forms, the bare name, `localhost/` and `docker.io/library/`, and a leg whose image is
  listed under any other form fails as CP-726 says. *Reason:* a harness keyed only to the bare name or
  to `localhost/` would fail a leg on one of the two runtimes the record shows, and a set left open
  could never be shown met or broken. Each of the three can be tried, and a fourth form a runtime is
  found to use is a later change that adds one, which breaks nothing this change fixes.
- **Gap 2 — the release line's shape (b):** the request and the records say each browser prints one
  line naming its release, and give no shape. CP-729 locks `<Browser> release: <version>`, printed
  once per browser driven, whether its tests passed or failed. *Reason:* CP-739's test, and QC-40's
  review of the last run's release lines, need a line a reader and a test can find by its browser's
  name. The shape is reversible, and adds nothing a later change must undo.
- **Gap 3 — what "the page opens" means (b):** CP-730 passes when the tracker served the page at
  that address, not a refusal, and the browser shows it, not an error page of its own. It reads no
  title, string or element the tracker writes. *Reason:* a page that merely loaded could be the 403 a
  refused request gets or the browser's own error page, and neither is the page opening. A page title
  is a rule of the product's words (CONTENT § Accessibility of text: a page title ends
  " - tracker18"), so checking one would check tracker behaviour, which the request's guardrail rules
  out.
- **Gap 4 — what each failure names (b):** CP-723 and CP-725 add the value `DOCKER_HOST` holds, or
  the socket path tried, to the `DOCKER_HOST` the request names; CP-726 adds the image's name to the
  build command. *Reason:* `images/build.sh` names the path in its own failures, and an operator told
  only "DOCKER_HOST" cannot see which socket was tried. Additive.
- **Gap 5 — an unreadable `DOCKER_HOST` (b):** the request says the harness reads its two forms as
  `images/build.sh` does, and says nothing of a third. CP-723 has a value of any other form fail the
  two container legs before any request. *Reason:* `images/build.sh` refuses such a value (§ Verified
  Claims), and reading it any other way would let the harness and the build command reach different
  runtimes, which QC-88 and SDD § 4 RT-4 rule out.
- **Gap 6 — no `docker` client either (b):** QC-88's walk names `podman`. CP-724 also keeps `docker`
  out, on the request's "through no client of the machine's", and CP-734's walk is not widened to it.
  *Reason:* the request's words cover both clients; the walk's list is QC-88's to set.
- **Gap 7 — other causes a leg cannot start (b):** CP-728 closes the set by domain. *Reason:* QC-82
  says a leg whose browser cannot start fails and never skips, and three named causes do not span
  every way a start can fail.
- **Gap 8 — the run cleans up its containers (b):** CP-732. *Reason:* nothing upstream states it
  (NFDR RN-27 says so); a run that left browser containers running would hold memory on the operator's
  machine after every run, and removing only what the run itself started touches nothing of the
  operator's.
- **Gap 9 — the run's tracker is its own (e):** CP-717 states SDD § 4 TS-1's "a location and a port of
  the test's own", which the request does not name. *Reason:* a record above the change requires it of
  the fixture this change adds.
- **Gap 10 — Safari one session at a time (e):** CP-721's second sentence states SDD § 11 R-5's
  response, "the harness runs Safari's leg alone and in order", which the request does not name.
- **Gap 11 — QC-88's own `pytester` test (e):** CP-740 states the test NFDR QC-88's *verified by*
  names. The request names a `pytest` test of the `DOCKER_HOST` reading (CP-738), which is a different
  test, and does not name this one.
- **Gap 12 — the walks fail on an empty folder (e):** CP-737 states NFDR § 9's "every walk fails when
  the directory or file it reads holds nothing", which the request does not name.
- **Gap 13 — where the harness's tests run (e):** CP-738 to CP-740 run in `pytest tests/` and need no
  runtime and no browser, per NFDR § 10's QC-82 and QC-88 rows and § 9. The request does not say
  where they run.
- **Gap 14 — the checks that already stand (e):** CP-741 names the existing walks of QC-72, QC-74 with
  QC-19, and QC-48, the QC-11 pointer test, and QC-88's commit-time isolation check, which read every file this change adds.
  The request names none of them.
- **Gap 15 — the tests above the harness (e):** CP-731 states NFDR QC-74's second sentence, which
  binds the smoke tests this change adds. Its verification is QC-74's own review at
  `development-design`.
- **Gap 16 — the network-off run (e):** CP-745 states the network-off run of SRS AC-2 that NFDR QC-76's
  *verified by* names, which the request leaves to `network-off-run`. *Reason:* an `## Out of Scope` line
  may not exclude a test or check a record requires. It may hand on a behaviour the request rules out,
  as the line on the socket step does. The rule is the owner's run, because a pipeline run cannot
  turn the machine's network off and keep its own connection. The loopback-only run a session can make
  stays `network-off-run`'s.
- **Gap 17 — two stale docstrings (found while walking):** CP-746 takes "four browsers" out of two
  docstrings. *Reason:* a small defect found on the route is fixed on the branch
  (`<CORE>/doctrine/governance/found_while_walking.md` § The rule, clause 1), and both files sit beside
  the walks this change adds.
- **Gap 18 — the driver manager in no leg (e):** CP-747 states ADR-0008's "Selenium's driver manager
  is not used for it or for anything else" for the Chrome and Firefox legs as well as Safari's. The
  request names only Safari's driver path. *Reason:* a record above the change requires it of every
  leg this change adds.
- **Gap 19 — how long "no answer" waits (b):** CP-725 counts a socket that accepted the connection
  and has sent no reply 30 seconds after the harness's request as giving no answer. The request and
  the records give no bound. *Reason:* with no bound, a harness that waits for ever never fails, so the
  rule could not be seen met or broken. Thirty seconds is far beyond how long a runtime that is up
  takes to answer, so the bound fails no leg that would have passed, and it is reversible.

---

## Review fold

1. Selenium's driver manager is kept out of the Safari leg only — fixed: CP-747 added (the driver manager in no leg, ADR-0008); its Examples row; Locked Answers Gap 18
2. The empty-home guardrail points at a rule that does not name it — fixed: CP-744 gains the sentence that the gate tool's empty home stays as it is; the Out of Scope line on what stays points at that sentence; an Examples row
3. The spec's own rule on Out of Scope lines contradicts its Out of Scope line on the socket step — fixed: Locked Answers Gap 16 now states the rule as a test or check a record requires, which a handed-on behaviour is not; the Out of Scope line on the socket step says it hands on a behaviour, names ADR-0008 beside the FDR, the SDD and QC-88, and keeps QC-88's own check (CP-740) in the change
4. The smoke test's title check rests on a reason a record contradicts — fixed: CP-730 drops the title check and passes on a page the tracker served, not a refusal or the browser's error page, reading no string of the tracker's; Locked Answers Gap 3; the CP-718 and CP-730 Examples rows; the Verified Claims row on the first page
5. CP-719's lookup must span a set of name forms no test can list — fixed: CP-719 fixes three forms, the bare name, `localhost/` and `docker.io/library/`, and any other form fails as CP-726 says; Locked Answers Gap 1; two Examples rows
6. "Gives no answer" has no bound — fixed: CP-725 counts no reply 30 seconds after the harness's request as no answer; Locked Answers Gap 19; an Examples row
7. CP-745's network-off run leaves its result nowhere — stands: naming the step at which the owner makes the run, the place its result is written, or a condition the seal waits on, is a decision about how an owner's run enters the pipeline that this spec has no safe default for, and it needs a parked decision for `shukuba-refine` or a question to the owner, which the fold makes neither of
