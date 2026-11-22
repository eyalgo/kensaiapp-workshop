# 根回し Nemawashi seed — run the end-to-end suite in the supported browsers, with the network off

## What it is

The SDD names a browser one driver cannot reach as a place the design could be wrong (`first-board`
"Why here in the order"; § 11 R-4 for a driver that stops matching its browser). On 2026-11-20 `products/tracker18/tests/e2e/`
holds only `fetch_drivers.py`, which ADR-0008 leaves with no job (checked: `ls products/tracker18/tests/e2e`). After this seed,
`uv run pytest tests/e2e/` drives the carried tracker through Selenium in the three supported browsers: Chrome and
Firefox from images built on the machine by one setup command, and Safari on a Mac through `safaridriver`.
It prints one line per browser naming its release, passes with the machine's network off, and fails plainly
when a browser cannot start. It is the suite layer of the finish line's first bar, Works, and it lands before
any surface is built so a browser that cannot be reached costs one seed, not three.

Serves the Way `design-to-the-edge`: the showcase has to be shown in every released browser, and this is
where that is first proved; also `show-it-real`, since a stranger can rerun it.

Divergence from the proposal (owner's instruction, 2026-11-17): `four-browser-harness` gains a bar that puts the end-to-end run back into the project card's Test command, which commit 3ccd947 cut because pytest exits 5 on a `tests/e2e/` that holds no test (`docs/findings/2026-11-17_the-card-gates-on-a-test-folder-no-test-has-reached.md`). It sits on that station, not on a station of its own, because that station's release-line bar can only be checked by a run that collects a test in `tests/e2e/`, so it is where the folder first holds one, and a station that only edited the card would deliver nothing on its own.

Divergence from the proposal (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-18_write-setup-instructions`, 2026-11-18): `setup-text` now names every README line that change handed on with no owner — the driver fetch command, the end-to-end command, the network-off run, the driver cache and what the tests need in each browser, with the FDR, SRS and UXD rows that state them. Its old line named only the prerequisites, `safaridriver`, the Linux bound and "the suite commands", so the rest had no station. The change left the README's setup parts in place and its tests hold them, so the station adds and does not rewrite.

Divergence from the proposal (PM, stations-from-seed, 2026-11-19): `SE_OFFLINE` moves from `drivers-and-pins` to `four-browser-harness`, because the harness is the process that sets it and nothing runs in that process before the harness exists; `drivers-and-pins` now names the fetch's own checks, which the proposal left as a list of parts.

Divergence from the proposal (PM, stations-from-seed, 2026-11-19, folding the blind review): `drivers-and-pins` names the three fetched browsers, since Safari's driver is fetched by nothing; `four-browser-harness` names the NFDR QC-82 and QC-76 checks that make a missing browser and `SE_OFFLINE` checkable on a machine where every browser is installed; `network-off-run` names its one new check, the request-recording test, and a loopback-only run a fresh session can make, because the bare network-off run was checkable only by the owner. The review's open readings (§ 6) are left to the owner.

Divergence from the route (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-19_pin-selenium-and-fetch-drivers`, 2026-11-20): the product's documents moved under the route after the owner's ruling of 2026-11-20. Edge is dropped, Chrome and Firefox run from images built on the machine, Safari stays the Mac's own, and the driver fetch, the driver cache and `SE_OFFLINE` leave the design (ADR-0008, Accepted; SDD v4 § 4 RT-4, TS-1, § 6 `first-board`; NFDR v18 QC-76, QC-82, QC-86 to QC-88; FDR v3 R-11, R-136 to R-142, R-200 to R-203). A new station, `browser-images`, comes before the harness. It lands the two image builds and their build command, and it removes the driver fetch that `drivers-and-pins` built, because the SDD's artifact line now says `tests/e2e/` holds no driver fetch and the harness's legs cannot start before an image exists. `four-browser-harness` becomes `browser-harness`, with three legs, the runtime reached through one socket (QC-88), the tracker reached at its own address (QC-86), and no `SE_OFFLINE`. `carried-e2e-through-browsers` runs in every supported browser. `setup-text` takes the README lines FDR v3 now states, in place of the fetch, the cache and the Linux list. The ticked `drivers-and-pins` line stays as it was walked.

Divergence from the route (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-20_browser-images`, 2026-11-21): a station, `timed-run-out-of-the-suite`, is added after `browser-images`. The NFDR at version 20 takes the timed run out of every gate the card runs and says raising the fresh-clone test's 4-second deadline is owed now (QC-48, RN-28), and nothing on any route carried either; the four timing tests halted that unit's seal with nothing wrong in its code. It sits on this seed because every later station here seals through the same gate, and before `browser-harness` because that station's seal runs the whole suite too. `browser-harness` also gains what the images that unit built hand it: the name on each definition's `# tracker18-image:` line, and `DOCKER_HOST` read as the build command reads it, an empty value included, so the two reach one runtime. Both had been handed on to that station with no line carrying them.

Divergence from the route (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-21_browser-harness`, 2026-11-22): `setup-text` also has the legs' no-runtime message name the README's step for making a socket. FDR R-204 and SDD § 4 TS-1 ask the failing legs to name that step, the harness could not because the README holds no such step yet, and the unit parked the work for this review with no owner. The step is `setup-text`'s, so the message that names it lands with it.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `first-board` (*Command*: "Both suites pass, in every
supported browser"; "The run prints one line per browser naming its release"; *Artifact*: the build
definition for each of the two browser images, "`tests/e2e/` holds no driver fetch"), § 4 RT-4 and TS-1,
§ 11 R-4, and
`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`
(Accepted, superseding ADR-0005).
NFDR § 2 (the pinned test set), QC-76, QC-82, QC-86, QC-87, QC-88, QC-39; SRS AC-2, AC-9, AC-10, AC-18, AC-11 (the
request-address check); FDR R-11, R-138 to R-140, R-142, R-200, R-202, R-203. Existing e2e layout to copy from: `products/tracker17/tests/e2e/`.

## Stations — dynamic checklist

**Route:** cut 2026-11-19 — review folded 9c14a1bb0c579bc3 — 8a4fb8a1d4b6cb1d

- [x] drivers-and-pins — `selenium` pinned in the `dev` group and locked (`uv lock --check` exits 0, the lock names it); `uv run python tests/e2e/fetch_drivers.py` exits 0 on a machine with the four browsers and leaves a driver for each of Chrome, Edge and Firefox that is installed under the machine's driver cache (Safari's ships with macOS and is fetched by nothing, SDD § 4 RT-4), a second run fetching nothing
- [x] browser-images — the build definition for the Chrome image and for the Firefox image is committed in the product, each starting from a base image named by an exact tag, and installing the vendor's current Linux release from its signed repository with the matching driver (SDD § 4 RT-4, § 6 `first-board` *Artifact*; ADR-0008); one build command, run with the network on, exits 0 and leaves both images in the store of the runtime answering at `/var/run/docker.sock`; a layer-6 test fails on a build step that turns a signature or certificate check off and when it finds no build definition (NFDR QC-87); `tests/e2e/fetch_drivers.py` and `tests/architecture/test_driver_fetch.py` are gone, so `ls products/tracker18/tests/e2e` lists no driver fetch; `selenium` stays pinned and `uv lock --check` exits 0
- [x] timed-run-out-of-the-suite — no test under `products/tracker18/tests/` but `tests/timed_run.py` calls the harness's `main`, or one of its `measure_` or `timed_` functions, without handing in a timer of its own, so the four tests of `tests/integration/test_timed_run.py` that call `harness.main(tmp_path)` today check the harness's verdict, report and refusals with a timer they hand in (NFDR QC-48); the layer-6 walk QC-48 names fails on such a call, shown by running it against a temporary copy of a test that makes one, and the committed tree passes; `STAND_IN_DEADLINE_SECONDS` in `tests/integration/test_fresh_clone.py` is raised above 4 (NFDR RN-28, version 20); `python3 tests/timed_run.py` still exits 0 when run by hand from `products/tracker18`; the project card's **Test command** exits 0
- [ ] browser-harness — one e2e fixture that starts the tracker and drives Chrome and Firefox each from its built image, started under the name its definition's one `# tracker18-image:` line gives (on Podman the runtime lists it with a `localhost/` prefix), and Safari on a Mac through `safaridriver` at a path the harness names, with every page opened at `127.0.0.1` and the tracker's port and no listener or `Host` check handed to `main` or `web` (NFDR QC-86); the runtime reached only through the socket `DOCKER_HOST` names, else `/var/run/docker.sock`, an empty `DOCKER_HOST` read as not set and its two forms read as `images/build.sh` reads them, so the harness and the build command reach the same runtime, with no path under the home and no runtime client's settings (QC-88); a leg whose browser cannot start (no runtime socket, an image not built, Safari's driver not turned on) fails naming the missing step and never skips, shown by the walk of `tests/e2e/` that fails a `skip`, `skipif` or `xfail` keyed to a browser (Safari off a Mac excepted) and by a `pytester` test of the harness that fails when a run's summary lacks a release line for a browser it drove (QC-82); one release line per browser; the QC-76 walk, which fails when the module that starts a browser container names no refusal to pull, on any call that builds an image, when the Safari driver gets no driver path, and on an import of `fetch_drivers.py`; the project card's **Test command** (`system/projects/tracker18/project.md`) again ends with `&& uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`, and the whole command exits 0 with a test collected in `tests/e2e/`
- [ ] carried-e2e-through-browsers — tracker17's e2e tests that apply (first project, tasks, start command, unreadable data) run in every supported browser and pass
- [ ] network-off-run — a test that records every request each page makes and fails on one to an address other than the tracker's (SRS AC-11), absent today; and the whole suite exits 0 in a run that denies the process all outbound network but loopback (SRS AC-2 asks the owner's run with the machine's network off too)
- [ ] setup-text — README gains the suite's prerequisites and what the tests need in each browser (UXD UX-S1): the three browsers and that nobody installs Chrome or Firefox, a container runtime that runs Linux images for the machine's own architecture and asks for no account, and how a machine whose runtime offers no socket at `DOCKER_HOST` or `/var/run/docker.sock` makes one (ADR-0008; NFDR QC-88), with the Chrome and Firefox legs' no-runtime message (`NoRuntime` in `tests/e2e/failures.py`) then naming that step beside `DOCKER_HOST` (FDR R-204; SDD § 4 TS-1); `safaridriver --enable` and that the Safari leg runs only on a Mac; that the Chrome and Firefox legs run wherever the runtime runs amd64 or arm64 Linux images; the one image build command, run with the network on, and running it again to catch up with a vendor's release; `uv run pytest tests/e2e/`, that each run names the release each leg drove, and the network-off run; with no driver fetch, no driver cache and no Edge named anywhere (SDD § 6 `first-board` *Artifact*; SRS FR-44; FDR R-11, R-138 to R-140, R-142, R-200, R-202, R-203); the README's other parts stay as they are, and `tests/integration/test_start.py`'s check that the README says nothing of drivers, end-to-end tests, themes or the pause keeps only its themes-and-pause half

## Relation to existing work

Needs the running tracker from `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`;
a suite has nothing to drive before it. The two design seeds, `tracker18 · nemawashi ·
2026-11-17_put-the-design-system-on-every-page` and `tracker18 · nemawashi ·
2026-11-17_draw-the-board-as-slabs-on-the-stage`, are checked by it.

## Out (later / elsewhere)

The font-face check (SRS AC-23), the checks on every screen in both themes (§ 4 TS-7) and the 1,000-task
timing — the design seeds, which own the surface they check. The pause, theme and travel tests —
their later slices. Behave scenarios and `.behave/`, which the chain's QA step writes per change
(`products/tracker18/docs/nfdr.md` § 9), not a seed.
