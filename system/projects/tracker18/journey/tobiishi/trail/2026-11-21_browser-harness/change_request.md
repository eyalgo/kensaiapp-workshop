# Change request — 2026-11-21_browser-harness

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain
(`core/launchers/change/launcher.sh <project>` → `core/tools/chain_development.py`) carries
through the pipeline. Lives at `system/projects/<name>/journey/tobiishi/<key>/change_request.md` (`<key>` =
`<YYYY-MM-DD>_<slug>`). The PM writes this when opening the Tobiishi, through `tobiishi-open`; `development-specs`
reads it as the pipeline's first input — it does **not** coin the key or scan a queue. **No `Project:`
field** — the project is implied by which project's `journey/tobiishi/` this sits in.*

---

**Request:** Give tracker18 its end-to-end browser harness, so that the card's end-to-end run has something to collect and every later browser test has one place to get a driven browser from. Opened from the station `tracker18 · shukuba · 2026-11-21_browser-harness` (item 4, `browser-harness`, of the seed `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`); the station's eight reached-when bars are this change's acceptance, and this request names them rather than restating them.

What to build, under `products/tracker18/tests/e2e/` (empty today, since `browser-images` removed the driver fetch):

- **One fixture** that starts the tracker and yields a driven browser for each of Chrome, Firefox and Safari. Chrome and Firefox each run from the image `images/build.sh` already built, found by the name on its definition's one `# tracker18-image:` line (`images/chrome/Dockerfile`, `images/firefox/Dockerfile`), read from that line and not typed a second time; on Podman the runtime lists the image with a `localhost/` prefix, and the harness must find it either way. Safari runs on a Mac through macOS's own `safaridriver`, at a driver path the harness names. Every page is opened at `127.0.0.1` and the tracker's own port (NFDR QC-86).
- **The runtime is reached through one socket only**: the one `DOCKER_HOST` names, else `/var/run/docker.sock`. An empty `DOCKER_HOST` reads as not set, and its two forms read the way `images/build.sh` reads them, so the harness and the build command reach the same runtime (QC-88).
- **A leg that cannot start fails and names the missing step** — no runtime socket names `DOCKER_HOST`, an image not in the store names the build command, Safari's driver not turned on names `safaridriver --enable`. It never skips (QC-82), Safari off a Mac being the one exception.
- **Each browser prints one release line**, naming the release read from its driver.
- **One smoke test per browser** that opens the tracker's first page and checks that the page opens and the driver names a release, so `pytest tests/e2e/ --collect-only` lists at least one test per browser.
- **The checks that hold it**, each shown failing against a planted temporary copy and passing on the committed tree: the layer-6 walks of `tests/e2e/` under `tests/architecture/` for QC-86 (page host other than `127.0.0.1`; a host, listener or request check handed to `main` or `web`), QC-88 (any other socket path; `DOCKER_CONTEXT`, `DOCKER_CONFIG`, `CONTAINER_HOST`; `.docker`, `config.json`, `containers.conf`; a start of `podman`), QC-82 (a `skip`, `skipif` or `xfail` keyed to a browser, Safari off a Mac excepted) and QC-76 (the container-starting module naming no refusal to pull; any call that builds an image; the Safari driver given no driver path; an import of `fetch_drivers.py`); a `pytest` test of the harness's `DOCKER_HOST` reading; and a `pytester` test that fails when a run's summary lacks a release line for a browser it drove.
- **The card**: `Test command:` in `system/projects/tracker18/project.md` again ends with `&& uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`, after the `pytest products/tracker18/tests/` it holds today, and the whole command exits 0.

What must not be weakened (the station's guardrail): the tracker's own code under `main.py`, `domain`, `application`, `persistence` and `web` stays untouched, and its listener and `Host` check stay as tight as they are (QC-86). No test builds, pulls or starts an image the harness did not find already built, and `images/` and its build command stay as they are (QC-76, QC-87). The harness reaches the runtime through no client of the machine's and no path under the home, and the gate tool's empty home stays as it is (QC-88). The smoke tests check no tracker behaviour and no speed (QC-48). Turning on Safari's driver asks for the owner's password (SDD § 11 R-5), so the harness names that step when it fails and never skips it; running it is the owner's.

Out of this change, each on its own station of the same seed: the carried end-to-end tests and their run in each browser (`carried-e2e-through-browsers`), the page-requests test (`network-off-run`), and the README's setup text (`setup-text`).

**Sizing (`pm_right_size.md`):** the acceptance boundary is one system responsibility, "the suite can drive the running tracker in each supported browser, or fail saying why", sourced from SDD § 6 `first-board`, § 4 RT-4 and TS-1, ADR-0008 and NFDR QC-76, QC-82, QC-86, QC-88. The fixture, its error paths, the release lines, the four walks, the two harness tests, the smoke tests and the card line are that one capability's implementation, diagnostics and proof, and they stand or fall together: the card's line cannot pass until the fixture and a test are there, and the walks have nothing to walk before the fixture exists. It is one change, the whole station. Case turned green that is red at open: none on `main` today. The card's end-to-end run is not in the card now (cut in 3ccd947 because pytest exits 5 on an empty `tests/e2e/`), and this change both adds that run back and makes it green.

**Category:** nfdr
**Behaviour:** changing
**Lane:** full
**Classified because:** the station adds test tooling and new checks — four layer-6 walks gain rules and the card's `Test command:` gains the end-to-end run, which changes what the enforcement command reports (change_classification.md § Category notes, `nfdr`); no product behaviour of the tracker moves. Full lane because it is a new module with error paths across three browsers and a container runtime, and the design of the fixture is left for the design to settle.

**Sealed:** 2026-11-22 — sealed with deferrals; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
Deferred: task 10 — the first page opens in Safari: the owner has not turned on Safari's remote automation, which is the owner's setting and not this run's to change — system/projects/tracker18/journey/tobiishi/2026-11-21_browser-harness/tl_instruction.md § Task 10
