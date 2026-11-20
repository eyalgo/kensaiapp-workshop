# ADR-0008: Drive Chrome and Firefox from images built on the machine, and Safari on the Mac, and drop Edge

**Status:** Accepted — supersedes ADR-0005
**Date:** 2026-11-20

## Context

ADR-0005 had the end-to-end layer drive the machine's own installed releases of Chrome, Edge, Firefox
and Safari, so whoever ran the suite installed three browsers, Edge among them on a Mac, and fetched
three drivers. The owner ruled against that on 2026-11-20: "a stranger should not be forced to install
browsers." The ruling has three parts (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1):

1. Chrome, Edge and Firefox come from a container image that carries the released browsers and their
   drivers. Nobody who runs the suite installs a browser for it.
2. Safari stays the Mac's own. It ships with macOS, and no image can carry it.
3. Edge is kept only if its image sets up without trouble on the machines the suite runs on,
   Apple-silicon Macs included. If it does not, Edge is dropped from the suite and from the supported
   browsers. Whether it does is this record's to measure and state.

What ADR-0005 answered still binds: the released browser at the release current on the day the suite
runs, a release line per browser, Safari where the machine is a Mac, and a second pass with the network
off (SRS NFR-11). The tests' declared dependencies are fixed to exact versions (SRS C-8). The browsers
and their drivers are not declared dependencies, so C-8 does not fix them, because NFR-11 asks for the
current release (SRS § 5.3). The tracker answers only on `127.0.0.1` and refuses a request whose `Host`
names any other address (tracker17's QC-30 and QC-31, carried).

Selenium publishes images that carry Chrome and Firefox with their drivers, and they trail both
vendors. Measured on 2026-11-20, the newest stable builds of `selenium/standalone-chrome` and
`selenium/standalone-firefox` were made on 2026-11-01 and carry Chrome 157.0.8103.38 and Firefox
159.0.1. Chrome Stable had moved three times since: to 157.0.8103.50 on 2026-11-09, which fixed a flaw
exploited in the wild, to 157.0.8103.78 on 2026-11-11, and to 158.0.8127.36 on 2026-11-17. Firefox
moved to 160.0.1 on 2026-11-17. The image project's two stable builds before that came on 2026-10-10
and 2026-11-01, about three weeks apart. So how the images are named and kept current decides whether
NFR-11 can be met at all. The owner's answer settles that: the images are built on the machine
(`products/tracker18/docs/trail/architecture/cycle-13.md` § 1.1).

A browser started from an image still has to be started through the machine's container runtime, and
the gate tool runs the suite with an empty home. Measured on 2026-11-20 on the owner's Mac: with an
empty home, Podman's own client found no machine, and Docker's client reached the runtime only through
the system socket `/var/run/docker.sock`, which that Mac links to the Podman machine's socket under the
home folder. With the real home, Docker's chosen context pointed at a runtime that was not running. The
owner answered how the layer reaches the runtime: option (b), a socket outside the home
(`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2).

## Decision

The end-to-end layer, under `tests/e2e/`, drives three browsers through WebDriver with Selenium's
Python bindings. `selenium` stays pinned in `pyproject.toml`'s `dev` group and locked in `uv.lock`.

- **Chrome and Firefox run from images built on the machine at setup.** One command, run with the
  network on, builds both. Each build starts from a base image named by an exact tag committed in the
  repository, which SRS C-8 fixes and a change moves. It installs the vendor's current Linux release
  of the browser from the vendor's signed package repository, with the driver of the same release:
  Chrome for Testing's chromedriver for Chrome, and the geckodriver release that supports that
  Firefox. A build that cannot verify a package's signature, or cannot pair the browser with a
  matching driver, fails and leaves the previous image in place. Which base, Selenium's own image at
  a dated tag or a plain Linux image, is `development-design`'s to choose. Nobody who runs the suite
  installs either browser on the machine or fetches its driver.
- **The browser is current on the day its image was built.** The run names the release each leg
  drove, and the operator runs the build again to catch up with a vendor's release. The browsers and
  their drivers stay outside SRS C-8, on NFR-11's own demand for the current release, as the installed
  browsers were under ADR-0005. Only the base image is a declared dependency.
- **Safari is the Mac's own**, driven through `safaridriver`, which ships with macOS and is turned on
  once with `safaridriver --enable`. Its leg runs where the machine is a Mac. Selenium's driver
  manager is not used for it or for anything else (SDD § 4 RT-4; SDD RN-4).
- **Edge is dropped from the suite and from the supported browsers**, by the third part of the ruling.
  Measured on 2026-11-20, its image does not set up without trouble on an Apple-silicon Mac
  (*Alternatives ruled out*, the second item).
- **A run never builds or pulls.** Building the images is a setup step, made with the network on, like
  `uv sync --locked`. A run starts each browser only from an image already in the runtime, and a leg
  whose image is not built fails, naming the build command.
- **Every browser, every test.** `uv run pytest tests/e2e/` runs every test once in Chrome, once in
  Firefox, and once in Safari where the machine is a Mac. A leg whose browser cannot start fails and
  does not skip: no container runtime, an image not built, or Safari's driver not turned on. The run
  prints one line per browser naming the release it drove, read from the driver.
- **The tracker is reached at its own address.** A browser in a container opens the tracker at
  `127.0.0.1` and the tracker's port, as an operator's browser does. Nothing in the harness changes the
  tracker's listener or its `Host` check to make it reachable from a container (QC-86).
- **The runtime is reached through one socket, never through the home.** The harness reaches the
  container runtime only through the Docker-compatible socket that `DOCKER_HOST` names, or, when
  `DOCKER_HOST` is not set, `/var/run/docker.sock`. It names no path under the home and reads no
  runtime client's settings, Docker's contexts and Podman's machine connections included, so the gate
  tool's empty home needs no change. A machine whose runtime offers no such socket makes one, and the
  instructions say how. A leg that finds no socket, is refused, or gets no answer fails, naming
  `DOCKER_HOST` and that step. How the harness speaks to the socket is `development-design`'s.
- **Linux.** The Chrome and Firefox legs run wherever a container runtime runs Linux images for amd64
  or arm64. There is no Safari leg on Linux.

## Alternatives ruled out

- **Keep the machine's own installs, as ADR-0005 decided.** The same released browsers, with no
  container runtime to install. It lost to the owner's ruling: a stranger should not be forced to
  install browsers (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1).
- **Keep Edge from its image on Apple-silicon Macs, under emulation.** That would keep four browsers.
  It lost on this record's measurement, made on 2026-11-20 on an Apple-silicon Mac whose container
  runtime is a Linux arm64 machine that runs amd64 images through emulation:
  - `selenium/standalone-edge` is published for amd64 Linux only. Its manifest list names no arm64
    image.
  - Under emulation, Edge 156.0.4314.58 opened no WebDriver session, either as shipped or with
    `--no-sandbox --disable-gpu --disable-dev-shm-usage`. The plain attempt failed with "Unable to
    receive message from renderer". The flagged attempt failed with "Chrome instance exited".
  - It opened a session only with `--single-process`, `--no-zygote` and `--no-sandbox` together.
    Chromium does not support single-process mode for use, so that is not the released browser as the
    people who use it run it, which is what SRS NFR-11 asks for.
  - In that mode, a static page of 1,000 styled boxes, with no server and no script, fired its load
    event after 277 ms to 1,338 ms over three runs. The native arm64 Chrome and Firefox images took
    8 ms to 13 ms. QC-80's one-second bar for the real board cannot be judged in a browser that slow.

  Building an Edge image on the machine does not change this: Microsoft publishes Edge for amd64 Linux
  only (*Dependence*), so on an Apple-silicon Mac it would run under the same emulation.
- **Keep Edge on amd64 machines only.** Edge would still be checked somewhere. It lost because the
  ruling names Apple-silicon Macs among the machines the suite runs on, and drops Edge where its image
  does not set up on them. The gate tool runs this product's suite on the owner's Mac (NFDR § 8), so
  an Edge leg on amd64 machines only would never run at the gate.
- **Run Selenium's published images by their moving stable tag, pulled at setup.** It changes no
  upstream document and needs no build, only a pull. It lost because the Chrome and Firefox legs then
  cannot meet SRS NFR-11 for as long as the image project trails the vendors, whoever runs the suite
  and however recently they pulled. On 2026-11-20 both legs would have failed it on the newest image
  there was (*Context*) (`products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1, check 3).
- **Pin Selenium's published images by a dated tag in the repository, and reread NFR-11 as "the
  newest release the image project has built".** It meets C-8 and is moved by a change, as the
  Behave folder's browser pin is. It lost because it fixes the browser itself at an exact version,
  which makes NFR-11 harder to meet, and then rewords NFR-11 to fit. The owner confirmed NFR-11 in its
  present wording (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6), so the rewording would be
  an SRS change. C-8 never asked for it: C-8 fixes declared dependencies, and the browsers are not
  declared dependencies (`products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1,
  check 2).
- **Carry the runtime client's settings across the empty home** (the companion's option (a)). It
  would reach the runtime the way the operator's own client does, as the driver cache was carried
  across. It lost to the owner's answer (`products/tracker18/docs/trail/architecture/cycle-14.md`
  § 1.2). Two costs stood against it: it needs two changes to shared core, the exception and the empty
  home, where the socket needs one; and on the owner's Mac, Docker's chosen context pointed at a
  runtime that was not running, so the carried settings would have failed on the machine the gate runs
  on. Docker's settings file also holds registry credentials beside its context
  (`products/tracker18/docs/trail/architecture/self_answer-24.md` § 1.2, point 3).
- **Have the operator start the two browser containers by hand before the suite** (the companion's
  option (c)). No test would start a process or read the runtime. It lost to the owner's answer. Its
  cost was that the gate's `Test command:` could not run layer 5 unattended, so a change's seal would
  not check the browsers. It also needs the house rule widened, because the tests would open WebDriver
  at containers the machine supplies (`products/tracker18/docs/trail/architecture/self_answer-23.md`
  § 1.2, point 3).
- **Run Chromium's image in place of Chrome's** (`selenium/standalone-chromium`). It is published for
  both architectures. It lost because Chromium is not the released Chrome that SRS NFR-11 requires
  (SRS RN-12).
- **Keep tracker17's browser-driving library**, which brings its own browser builds and needs no
  container. It lost for the reason ADR-0005 gives: its Firefox and Safari are engine builds, not the
  released browsers (SDD § 9 TO-3; SDD RN-4).
- **Reach the tracker from the container by the runtime's name for the host**
  (`host.containers.internal`, or `host.docker.internal`). Measured on 2026-11-20, that name does reach
  a server bound only to the Mac's loopback. It lost because the browser then sends that name in
  `Host`, which QC-31 refuses. Loosening the check for the tests would test a tracker that ships
  differently.
- **Give the container the host's network.** It lost on the same day's measurement: on a Mac, the
  container runtime's Linux machine has its own loopback, so a container on host networking finds
  nothing at the Mac's `127.0.0.1`.

## Consequences

Easier: nobody installs Chrome or Firefox on the machine or fetches a driver for them. NFR-11 can be
met as it reads, by an operator who builds before the run, and no upstream wording moves for it. The
driver cache under the home folder and `tests/e2e/fetch_drivers.py` have no job left. arm64 Linux
joins the bound, because the browser it lacked, Edge, is gone. The release line still names what each
run drove. With the network off, the built images are already in the runtime's store, so the second
pass of SRS AC-2 needs no network.

Harder:

- **The suite needs a container runtime that runs Linux images**, such as Docker Desktop, OrbStack,
  or Podman's machine on a Mac. It takes the place of three browser installs, but it is still
  something to install. Each image is large: measured on 2026-11-20, Selenium's arm64 Chrome image is
  2,207 MB and its Firefox image 2,092 MB.
- **tracker18 owns a container build.** The build definitions for the two images are committed in the
  repository, and their base tags move by a change. Setup needs the network and minutes of building,
  and so does every catch-up with a vendor's release. Those minutes are the suite's setup, not the
  tracker's, so SRS C-7's bound on reaching the tracker is untouched.
- **The browser is current only on the day its image was built.** A run on an older image drives a
  release behind the vendor's, its release line says so, and QC-40's review reads that as not meeting
  SRS NFR-11 (SDD § 11 R-4). Running the build again fixes it. This is the one gap the design cannot
  remove. If a vendor's repository or the base registry is unreachable during a build, the build
  fails, the previous image stays, and the next run names the older release. A package whose
  signature fails to verify stops the build, so nothing unsigned goes into an image. A rebuild while a
  run is under way leaves that run on the old image.
- **The supported browsers drop to three.** The SRS at version 4, the SDD at version 4 and the FDR at
  version 3 state the three browsers and the built images. The PRD at version 4, the UXD at version 3
  and the finish line say the same.
- **A way across is needed inside the container.** The browser must open `127.0.0.1` at the tracker's
  port, and the tracker listens on the machine's loopback. Measured on 2026-11-20, neither of
  Selenium's images carries `socat`, `nc` or Python. How the harness carries the forward, and whether
  the image build adds what it needs, is a design for `development-design`, under QC-86.
- **The house testing rule has to widen, and that change is shared core's.** Its end-to-end
  exception covers a browser installed on the machine and that browser's driver folder
  (`<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test reads nothing of the
  machine it runs on*). The owner's answer widens it to a released browser a test starts from an image
  through the machine's container runtime, at the socket above. That change is raised against shared
  core, not made by this product, and until the pinned core carries it the Chrome and Firefox legs rest
  on the owner's answer, not on the rule's text. Its wording has a trap: on the owner's Mac
  `/var/run/docker.sock` links to a socket under the home folder, so the exception has to cover a
  socket the test names outside the home, not a socket that lies outside it
  (`products/tracker18/docs/trail/architecture/self_answer-24.md` § 1.2, point 5). The gate tool's
  empty home needs no change: it sets `HOME` and drops the `XDG_*` folders, and passes `DOCKER_HOST`
  through as it stands (`<CORE>/tools/empty_home.py` version 1.2.0, `changes`).
- **Some machines must make a socket.** Linux with rootless Podman keeps its socket under
  `XDG_RUNTIME_DIR`, which the empty home drops, so the operator sets `DOCKER_HOST` there. A gate that
  runs the suite inside a container or a macOS guest has no runtime socket by default, so its Chrome
  and Firefox legs fail. That does not reach tracker18 today, because its gates run on the owner's Mac
  (NFDR § 8). The image build is not part of any of this: it runs at setup, outside the suite, with the
  operator's own runtime client and home.
- **Safari is unchanged.** Its driver may allow one session at a time and may ask for the
  administrator password (SDD § 11 R-5). Its leg still drives a browser installed on the machine,
  which the exception covers.

Undoing it costs the image harness and the image build. Going back to installed browsers brings back
the installs the owner ruled out. Going to Selenium's published images brings back a lag NFR-11 does
not allow. Bringing Edge back needs an Edge image that sets up on Apple-silicon Macs, or the owner's
acceptance of an Edge leg on amd64 machines only. Each is a new record.

**Dependence:** seven platforms this product does not control. Read on 2026-11-20 unless stated
(`products/tracker18/docs/trail/architecture/self_answer-22.md` § *Sources re-read*).

- **Google's Chrome Linux package repository**: that it serves the current Chrome Stable, signed, for
  amd64 and arm64. It served 158.0.8127.36-1 on both. If it stops serving an architecture, the bound
  moves.
- **Mozilla's Linux package repository**: that it serves the current Firefox release, signed, for
  amd64 and arm64. It served 160.0.1 on both.
- **Chrome for Testing**: that it publishes a chromedriver for each Chrome Stable release, for
  `linux64` and `linux-arm64`. Its last-known-good Stable was 158.0.8127.36, with both.
- **geckodriver's releases**: that a release supports the current Firefox, for `linux64` and
  `linux-aarch64`. The latest was v0.37.1, with both. A Firefox no geckodriver release yet supports
  fails the build and keeps the previous image.
- **The base image's publisher**: that the exact tag committed in the repository keeps naming the same
  build for amd64 and arm64. Selenium's images are one candidate. As read on 2026-11-20 their newest
  stable tags carried Grid 4.52.0, and Docker Hub's manifest lists named amd64 and arm64.
- **The machine's container runtime**: that it builds and runs Linux images for the machine's own
  architecture, that a container can reach the machine's loopback through the runtime's name for the
  host, and that it answers the Docker Engine API at a socket outside the home. On a Mac, all three
  rest on the runtime's own Linux machine, its network forwarding, and the system socket it links. On
  the owner's Mac on 2026-11-20, an empty-home request to `/var/run/docker.sock` was answered by Podman
  Engine 6.1.3, linux/arm64 (`products/tracker18/docs/trail/architecture/self_answer-24.md`
  § *Sources re-read*). If a runtime stops offering that API at a socket, the Chrome and Firefox legs
  stop running there.
- **Apple's `safaridriver`**, as ADR-0005 states it: `safaridriver --enable` turns it on, and the
  record does not settle whether it allows one session at a time.

Microsoft publishing Edge for amd64 Linux only is why Edge is gone. If an arm64 Edge appears, Edge can
come back by a new record.

## Traces to

- `products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1: the owner's ruling, which this
  record carries out and which outranks every definition document (the authoring prompt's authority
  order).
- `products/tracker18/docs/trail/architecture/cycle-13.md` § 1.1: the answer that the images are built
  on the machine, with the base pinned, given in the owner's seat. Its reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1, whose check 7 corrected this
  record's earlier count of Chrome's moves and added Firefox's.
- `products/tracker18/docs/SRS.md`, Settled at version 4: § 4.6 NFR-11, § 4.7 NFR-13, § 3.3 FR-44,
  § 5.3 and § 7 C-2, C-7 and C-8. `products/tracker18/docs/SDD.md`, Settled at version 4: § 4 RT-4,
  RT-5 and TS-1, § 9 TO-3 and TO-8, § 11 R-4, R-5 and R-10, and SDD RN-4 and RN-23.
  `products/tracker18/docs/fdr.md`, Settled at version 3: R-202, R-203 and PD-9. All three were
  written from this answer before this record took it, and they agree with it. They were written
  before the owner answered how the layer reaches the runtime: the SDD's Open Questions still say that
  question waits on the owner, and the FDR's instructions name no step for making a socket. Folding the
  answer into them is the CTO's and the Principal PM's.
- `products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2: the owner's answer, option (b), on
  how the layer reaches the container runtime. Its reasoning, drafted in the owner's seat and taken by
  the owner, is `products/tracker18/docs/trail/architecture/self_answer-24.md` § 1.2.
- ADR-0005, which this supersedes. Its traces stand for what carries over.
- tracker17's QC-30 and QC-31, carried (`products/tracker17/docs/nfdr.md`; SDD § 4 RT-5, SEC-2): the
  loopback listener and the `Host` check that the way across must leave as they are.
- `<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test reads nothing of the
  machine it runs on*, its end-to-end exception; and `<CORE>/tools/empty_home.py` version 1.2.0,
  `toolchain_dirs` and `changes`.
- The measurements of 2026-11-20, stated under *Context*, *Alternatives ruled out* and
  *Consequences*: this record's own, of the images, Edge and the container's reach, and those in
  `products/tracker18/docs/trail/architecture/self_answer-22.md` § *Sources re-read*, of the vendors'
  releases and repositories.
- This file keeps the name it was first filed under, which says "published images". The trail and
  the other documents' companions cite that path, so the name stays and the title above is the
  decision.

## Binds

QC-39, QC-40, QC-74, QC-76, QC-79, QC-80, QC-82, QC-84, QC-86, QC-87, QC-88, and the § 9 test
strategy.
