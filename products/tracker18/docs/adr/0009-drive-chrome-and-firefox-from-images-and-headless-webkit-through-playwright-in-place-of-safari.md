# ADR-0009: Drive Chrome and Firefox from images built on the machine through Selenium, and headless WebKit through Playwright in place of the released Safari

**Status:** Accepted — supersedes ADR-0008
**Date:** 2026-11-23

## Context

ADR-0008 had the end-to-end layer's third leg drive the Mac's own Safari through `safaridriver`. On
the owner's Mac that leg passed only while Safari's window stayed in front and nobody touched the
machine: "whenever safari loses focus, the test stops". A leg the gate runs has to run unattended,
and this one could not. The owner was offered three ways: keep the released Safari outside the gate,
run it in a separate macOS session or virtual machine, or drive headless WebKit through a
browser-engine library. The owner ruled on 2026-11-23: "Use WebKit." The owner was told that this
reverses SRS NFR-11's "released browsers", ADR-0008's Safari-on-the-Mac decision and the
alternative ADR-0005 and ADR-0008 ruled out, and that the gate would no longer show ADR-0003's
dependence on Safari not focusing a button on a click. The owner confirmed it.

The PM raised the ruling from downstream on this log's companion and recorded it in the item's
answer slot, quoting the owner (`products/tracker18/docs/trail/architecture/cycle-22.md` § 3.1). The
slot carries neither the owner's-answer mark nor the stand-in mark, so this record cites it as the
owner's ruling as the PM recorded it, the form the PRD, the SRS, the SDD and the FDR cite it in.

The documents above this log folded the ruling first. The PRD at version 5 and the SRS at version 5
set the bar: the released Chrome and Firefox, current on the day, and headless WebKit in place of the
released Safari, driven on every machine the suite runs on, with no particular WebKit release
required (SRS NFR-11, § 5.3, RN-23). The SDD at version 8 decided the four calls the ruling left to
the CTO: the library, how the build is fetched, what the release line names, and how the dependence
ADR-0003 names is checked now (SDD RN-33). This record transcribes those decisions. It decides
nothing of its own.

What ADR-0008 decided for Chrome and Firefox is unchanged, because the ruling says nothing about
them. This record supersedes ADR-0008 whole, because a record supersedes whole. It restates the
Chrome and Firefox half below so that one record in force states all three legs.

## Decision

The end-to-end layer, under `tests/e2e/`, has three legs, and every test runs once in each.

- **Chrome and Firefox, as ADR-0008 decided them.** Each runs from an image built on the machine at
  setup by one command run with the network on. Each build starts from a base image named by an
  exact tag committed in the repository. It installs the vendor's current Linux release from the
  vendor's signed package repository, with the driver of the same release. A build that cannot
  verify a signature or pair the browser with its driver fails and leaves the previous image. A run
  never builds or pulls. The browsers and their drivers stay outside SRS C-8, because NFR-11 asks for
  the current release. The harness reaches the container runtime only through the socket
  `DOCKER_HOST` names, or else `/var/run/docker.sock`, and never through the home. A browser in a
  container opens the tracker at `127.0.0.1` and its port. The two legs run wherever a container
  runtime runs amd64 or arm64 Linux images. They are driven through WebDriver with Selenium's Python
  bindings.
- **The third leg is headless WebKit, through Playwright's Python bindings.** It runs the WebKit
  build that the pinned `playwright` release bundles, with no window, as a process on the machine
  and not in a container. `playwright` is pinned in `pyproject.toml`'s `dev` group beside
  `selenium` and locked in `uv.lock` (SDD § 4 RT-4).
- **The build is fetched once, at setup, and fixed by the pin.** One setup command,
  `uv run playwright install webkit`, run with the network on, fetches it into Playwright's browser
  folder under the home, or into the folder `PLAYWRIGHT_BROWSERS_PATH` names. On Linux the
  instructions give `uv run playwright install --with-deps webkit`, which also installs the system
  libraries the build needs and asks for administrator rights. The folder is the machine's, not the
  copy's. Each Playwright release runs one set of browser builds, so the pin fixes the build and SRS
  C-8 fixes it through that declared dependency. NFR-11 asks for no particular WebKit release, so a
  run never fetches, and the build moves only when a change moves the pin.
- **No leg depends on the machine being a Mac.** The WebKit leg runs wherever the pinned library
  runs. That list is the pin's, and it moves only when the pin moves.
- **A leg that cannot start fails and does not skip.** No container runtime or an image not built
  fails a Chrome or Firefox leg. A WebKit build not in the folder fails the WebKit leg, naming the
  install command, the folder the leg looked in and the setting that chose it.
- **Every run names what each leg drove, in one line per leg.** For Chrome and Firefox the line
  names the release, read from the driver. For WebKit it names the version the build reports through
  the library, with the library's pinned release.
- **The two libraries sit behind one port of the harness.** A test sees a started browser, the page
  it opened and what the browser says about it, and no Selenium or Playwright type. Each library has
  one adapter module.
- **Nothing drives the released Safari.** `safaridriver`, `safaridriver --enable` and the Safari leg
  leave the layer. Safari stays a supported browser on a Mac (SRS NFR-13). The owner's own
  run-throughs and inspections reach it, as SRS § 8's second and third rules allow, and no gate does.
- **Edge stays out**, as ADR-0008 decided.

## Alternatives ruled out

- **Keep the released Safari through `safaridriver` on the Mac, as ADR-0008 decided.** It is the
  browser people use, which SRS NFR-11 asked for until version 5. It lost because the leg stops
  whenever Safari's window loses focus, so it cannot run under a gate, and to the owner's ruling
  (`products/tracker18/docs/trail/architecture/cycle-22.md` § 3.1).
- **Keep the released Safari, outside the gate.** The suite would still drive Safari, by hand. The
  owner was offered it and did not take it (SDD § 10 RC-1).
- **Run the released Safari in a separate macOS session or virtual machine.** It would keep the
  released browser in an unattended run. The owner was offered it and did not take it (SDD § 10
  RC-1).
- **Drive WebKitGTK's own WebDriver, `WebKitWebDriver`, through Selenium in a third container.** It
  would keep one library, one protocol and one shape for all three legs. It lost on three counts:
  WebKitGTK has no headless mode of its own and needs a virtual display; it is WebKit's GTK port, not
  the engine Safari runs; and the ruling names a browser-engine library's headless build (SDD RN-33).
- **Run Playwright's WebKit in a third container.** It would keep one shape for the three legs. It
  lost because on a Mac the build in the container is the Linux one, where Playwright's own page says
  to run WebKit on a Mac "for the closest-to-Safari experience". It also needs a server for the
  library in the container and a connection to it (SDD § 9 TO-9; RN-33).
- **Drive all three legs through Playwright.** It would keep one library. It lost because
  Playwright's Firefox is its own build, not the released Firefox SRS NFR-11 requires, and Playwright
  does not speak to the chromedriver and geckodriver the two images run (SDD RN-33; SDD RN-4). ADR-0005
  and ADR-0008 ruled out tracker17's Playwright because its Firefox and Safari are engine builds.
  That reason still holds for Firefox, and this record takes Playwright for WebKit alone.
- **Run the WebKit leg only where the machine is a Mac**, where the Safari leg ran. It lost because
  SRS NFR-11 at version 5 has every run drive all three legs whatever machine it runs on. The Mac
  condition came from Safari running only on a Mac (SRS RN-23).
- **Fetch a current WebKit build before a run, as the images are rebuilt for a current browser.** It
  lost because NFR-11 asks for no particular WebKit release (SRS RN-23), and because a Playwright
  release runs only the builds it bundles, so a build from outside the pin is one the pinned library
  does not support (SDD § 4 RT-4).

ADR-0008's other alternatives were all about the Chrome and Firefox legs or about Edge. They stand as
that record gives them, because this record carries those legs unchanged.

## Consequences

Easier:

- The third leg runs unattended, so the gate can run every leg.
- The third leg runs on Linux too, so a Linux machine drives three legs, not two.
- The Mac needs no `safaridriver --enable` and no administrator password for the suite (ADR-0008,
  *Consequences*).
- On a Mac, where the gate runs, the leg runs the build Playwright says is closest to Safari.
- The build is fixed by a pin, so the release line names a build any reader can fetch again.
- The WebKit leg asks nothing of shared core. The pinned testing rule reads Playwright's browser
  folder as toolchain on its own ground, and the gate tool's empty home sets
  `PLAYWRIGHT_BROWSERS_PATH` to where the folder resolves
  (`<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test reads nothing of the
  machine it runs on*, its last two paragraphs; `<CORE>/tools/empty_home.py` version 1.2.0). The
  shared-core gap ADR-0008 named stays, for the two image-started legs only (SDD § 11 R-11).

Harder:

- **No automated check shows what only the released Safari does.** Playwright builds its WebKit
  from WebKit's main branch with its own patches. A Safari-only defect reaches the owner's
  run-through first. Two differences are known to matter here: whether a button takes focus on a
  click, and how `backdrop-filter` and `preserve-3d` are drawn (SDD § 11 R-5; FDR OOS-26).
- **Two libraries, two adapters and two protocols sit behind the harness's one port**, and its
  reader reads both (SDD § 9 TO-3).
- **The legs start in two shapes.** Two start in containers through the runtime's socket and the
  way across. One starts as a process from a folder under the home (SDD § 9 TO-9). The install and the
  run read the same setting, so a shell that sets it differently for one of the two fails every
  WebKit test (SDD § 11 R-12; FDR R-207).
- **On Linux, the WebKit leg needs system libraries and administrator rights** at setup, and no run
  on Linux has shown that step (SDD § 11 R-10; FDR R-205).
- **The WebKit build's advisories arrive with Playwright's releases**, and the build moves only when
  a change moves the pin, so it falls under the dependency review rather than a rebuild.
- **ADR-0003's dependence is no longer shown by the gate.** ADR-0003's eighth job exists because
  Safari does not focus a button on a click, and the gate no longer drives Safari. Leaving that
  unchecked is a decision (SDD RN-33). The departing mark is set when the form is submitted and never
  read from focus, so the mechanism does not depend on the behaviour being shown. `slab-travel`'s
  departing-mark test asserts the mark in every leg and records whether the button held focus, so
  the WebKit build's answer is read from that run, not guessed (SDD Open Questions). ADR-0003 is not
  superseded: its decision and its *Dependence* stay true as written.
- **Whether the WebKit build draws cross-document view transitions is open**, as Safari does from
  18.2. A leg that draws none takes Firefox's path (SDD § 4 MO-5; § 11 R-5). ADR-0004's line that a
  test settles it "in Chrome, Edge and Safari" is the record of what was decided then.
- **The harness now meets this record.** As read on 2026-11-23, before the change that brought it
  here, it did not: `pyproject.toml`'s `dev` group pinned `selenium==4.53.0` and no `playwright`,
  `tests/e2e/drivers.py` started Safari through `/usr/bin/safaridriver`, and `tests/e2e/legs.py`
  added that leg on a Mac only (SDD RN-33). Now the `dev` group pins `playwright==1.65.2`,
  `tests/e2e/webkit.py` is the one module that imports it, and the third leg is headless WebKit on
  every machine, with no Safari leg.

Undoing it costs the second adapter and the WebKit setup step. Going back to the released Safari
brings back a leg that cannot run unattended, which the owner ruled out. Moving WebKit into a third
container costs an image, a server for the library, a connection to it, and the Mac build's
closeness to Safari. Dropping the WebKit leg leaves a bar the SRS does not allow. Each is a new
record.

**Dependence:** platforms this product does not control.

- **The six ADR-0008 names for Chrome and Firefox**: Google's Chrome Linux package repository,
  Mozilla's Linux package repository, Chrome for Testing, geckodriver's releases, the base image's
  publisher, and the machine's container runtime. They are carried as ADR-0008's *Dependence* states
  them, as read on 2026-11-20. Apple's `safaridriver` leaves the list.
- **Playwright (Microsoft)**: that each release bundles one WebKit build and its release notes name
  it; that it serves the build from a public source with no account, key or sign-up (SRS C-2); that
  it supports macOS and the Linux systems its "System requirements" list names; and that
  `browser.version` reports the build's version. As read on 2026-11-23, `playwright` 1.65.2 was
  released on 2026-11-14 and the 1.65 notes list WebKit 27.2. The 1.65.2 support list was macOS 14 or
  later, and Debian 12 or 13 or Ubuntu 22.04, 24.04 or 26.04 on x86-64 or arm64 (SDD § 4 RT-4). The
  pin itself is chosen when the leg is built. If Playwright drops a system, the leg's bound moves with
  the next pin. If it drops WebKit, the leg needs a new record.
- **Playwright's browser folder setting**, `PLAYWRIGHT_BROWSERS_PATH`, and its default folders
  (`~/Library/Caches/ms-playwright` on macOS, `~/.cache/ms-playwright` on Linux; SDD § 4 RT-4).
  Shared core's empty home carries them across today. If either moves, the WebKit leg fails under the
  gate.
- **How close Playwright's WebKit stays to Safari.** The leg stands in for Safari only as far as
  Playwright's build tracks what Safari ships. Playwright's page states the closeness on a Mac, and
  nothing here measures it.

## Traces to

- `products/tracker18/docs/trail/architecture/cycle-22.md` § 3.1: the item the PM raised on
  2026-11-23, with the owner's ruling as the PM recorded it. Its slot carries neither mark. The same
  words are in `products/tracker18/docs/trail/prd/cycle-5.md` § 4.1, `trail/srs/cycle-4.md` § 3.1,
  `trail/sdd/cycle-7.md` § 5.1 and `trail/fdr/cycle-5.md` § 3.1, each under
  `products/tracker18/docs/`.
- `products/tracker18/docs/SDD.md`, Settled at version 8: § 4 RT-4, TS-1, MO-4 and MO-5; § 9 TO-3,
  TO-8 and TO-9; § 10 RC-1; § 11 R-1, R-5, R-10, R-11 and R-12; RN-33, which holds the four calls this
  record transcribes and their alternatives; and the Open Questions.
- `products/tracker18/docs/SRS.md`, Settled at version 5: § 4.6 NFR-11, § 4.7 NFR-13 and NFR-16,
  § 3.3 FR-44, § 5.3, § 7 C-2 and C-8, § 8's three rules, AC-2 and RN-23.
- `products/tracker18/docs/fdr.md`, Settled at version 6: R-138 to R-140, R-203, R-205 to R-208,
  PD-9 and OOS-26. `products/tracker18/docs/PRD.md`, Settled at version 5: § Success Metrics, and
  § Out of Scope, "Automated checks in the released Safari".
- ADR-0008, which this supersedes. Its *Context*, *Alternatives ruled out* and *Dependence* stay the
  record of why the Chrome and Firefox legs are built as they are. ADR-0005 is behind it.
- ADR-0003 § Consequences, *Dependence*, and ADR-0004 § Consequences, which this record leaves as
  they stand.
- `<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test reads nothing of the
  machine it runs on*, its last two paragraphs; `<CORE>/tools/empty_home.py` version 1.2.0,
  `toolchain_dirs`.
- `products/tracker18/pyproject.toml`, `tests/e2e/drivers.py` and `tests/e2e/legs.py`, read
  2026-11-23, for what the harness holds today.

## Binds

QC-39, QC-40, QC-74, QC-76, QC-79, QC-80, QC-82, QC-84, QC-86, QC-87, QC-88, and the § 9 test
strategy.
