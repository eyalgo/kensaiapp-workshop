# ADR-0008: Drive Chrome and Firefox from Selenium's published images and Safari on the Mac, and drop Edge

**Status:** Proposed — supersedes ADR-0005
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
off (SRS NFR-11). The tests' declared dependencies are fixed to exact versions (SRS C-8). The tracker
answers only on `127.0.0.1` and refuses a request whose `Host` names any other address (tracker17's
QC-30 and QC-31, carried).

## Decision

The end-to-end layer, under `tests/e2e/`, drives three browsers through WebDriver with Selenium's
Python bindings. `selenium` stays pinned in `pyproject.toml`'s `dev` group and locked in `uv.lock`.

- **Chrome and Firefox run from Selenium's published images**, `selenium/standalone-chrome` and
  `selenium/standalone-firefox`. Each carries the released browser and its driver. The harness starts
  each from the machine's container runtime, for the machine's own architecture, and drives it at the
  WebDriver address the container serves. Both images are published for amd64 and arm64 Linux. Nobody
  who runs the suite installs either browser or fetches its driver.
- **Safari is the Mac's own**, driven through `safaridriver`, which ships with macOS and is turned on
  once with `safaridriver --enable`. Its leg runs where the machine is a Mac.
- **Edge is dropped from the suite and from the supported browsers**, by the third part of the ruling.
  Measured on 2026-11-20, its image does not set up without trouble on an Apple-silicon Mac
  (*Alternatives ruled out*, the second item).
- **A run never pulls.** Pulling an image is a setup step, made once per machine with the network on,
  like `uv sync --locked`. A run starts each browser only from an image already in the runtime, and an
  image that is missing fails its leg, naming the command that pulls it.
- **Every browser, every test.** `uv run pytest tests/e2e/` runs every test once in Chrome, once in
  Firefox, and once in Safari where the machine is a Mac. A leg whose browser cannot start fails and
  does not skip: no container runtime, a missing image, or Safari's driver not turned on. The run prints
  one line per browser naming the release it drove, read from the driver.
- **The tracker is reached at its own address.** A browser in a container opens the tracker at
  `127.0.0.1` and the tracker's port, as an operator's browser does. Nothing in the harness changes the
  tracker's listener or its `Host` check to make it reachable from a container (QC-86).
- **Linux.** The Chrome and Firefox legs run wherever a container runtime runs Linux images for amd64
  or arm64. There is no Safari leg on Linux.

Two points stay open, both waiting on the owner
(`products/tracker18/docs/architecture_open_issues.md`). § 1.1 asks how the images are named and kept
current, given SRS NFR-11 and C-8. § 1.2 asks how the layer reaches the container runtime under the
house testing rule and the gate tool's empty home. This record stays Proposed until both are answered.

## Alternatives ruled out

- **Keep the machine's own installs, as ADR-0005 decided.** The same released browsers, with no
  container runtime to install. It lost to the owner's ruling: a stranger should not be forced to
  install browsers (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1).
- **Keep Edge from its image on Apple-silicon Macs, under emulation.** That would keep four browsers.
  It lost on this run's measurement, made on 2026-11-20 on an Apple-silicon Mac whose container runtime
  is a Linux arm64 machine that runs amd64 images through emulation:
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
- **Keep Edge on amd64 machines only.** Edge would still be checked somewhere. It lost because the
  ruling names Apple-silicon Macs among the machines the suite runs on, and drops Edge where its image
  does not set up on them. The gate tool runs this product's suite on the owner's Mac (NFDR § 8), so
  an Edge leg on amd64 machines only would never run at the gate.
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

Easier: nobody installs Chrome or Firefox or fetches a driver for them. Every machine of one
architecture drives the same image. The driver cache under the home folder and
`tests/e2e/fetch_drivers.py` have no job left for Chrome or Firefox. arm64 Linux joins the bound,
because the browser it lacked, Edge, is gone. The release line still names what each run drove.

Harder:

- **The suite needs a container runtime that runs Linux images**, such as Docker Desktop, OrbStack,
  or Podman's machine on a Mac. It takes the place of three browser installs, but it is still
  something to install. Each image is large. Measured on 2026-11-20: Chrome's arm64 image is 2,207 MB
  and Firefox's is 2,092 MB, pulled in 94 s and 20 s.
- **The supported browsers drop to three.** The PRD, the SRS, the SDD, the FDR and the UXD still name
  Edge and the machine installs. Their narrowing is raised on their own companions, as the ruling
  says.
- **The images trail the browser vendors.** Measured on 2026-11-20, the newest stable tag was built
  on 2026-11-01 and published on 2026-11-05. It carries Chrome 157.0.8103.38, Chrome's first 157 Stable
  build, of 2026-11-03. Chrome Stable has since moved twice: to 157.0.8103.50 on 2026-11-09, which
  fixed a flaw exploited in the wild, and to 157.0.8103.78 on 2026-11-11. So a run on the newest
  stable image on 2026-11-20 drives a Chrome that is not the current release. QC-40's review reads
  that as not meeting SRS NFR-11. What answers it is the companion's § 1.1.
- **A way across is needed inside the container.** The browser must open `127.0.0.1` at the tracker's
  port, and the tracker listens on the machine's loopback. Measured on 2026-11-20, neither image
  carries `socat`, `nc` or Python, so the forward has to come from outside the image. How the harness
  carries it is a design for `development-design`, under QC-86.
- **The house testing rule does not yet cover this.** Its end-to-end exception covers a browser
  installed on the machine and that browser's driver folder
  (`<CORE>/doctrine/engineering/testing_doctrine.md` § *A test reads nothing of the machine it runs
  on*). A test that starts a browser from an image goes through the machine's container runtime, which
  that exception does not name. The gate tool's empty home makes it worse. Measured on 2026-11-20:
  with an empty home, Podman's own client found no machine, and Docker's client reached the runtime
  only through the system socket `/var/run/docker.sock`. With the real home, Docker's chosen context
  pointed at a runtime that was not running. What answers it is the companion's § 1.2.
- **Safari is unchanged.** Its driver may allow one session at a time and may ask for the
  administrator password (SDD § 11 R-5). Its leg still drives a browser installed on the machine,
  which the exception covers.

Undoing it costs the image harness. Going back to installed browsers brings back the installs the
owner ruled out. Bringing Edge back needs an Edge image that sets up on Apple-silicon Macs, or the
owner's acceptance of an Edge leg on amd64 machines only. Either is a new record.

**Dependence:** five platforms this product does not control.

- **Selenium's images**: that `selenium/standalone-chrome` and `selenium/standalone-firefox` carry
  the released browser and its driver, for amd64 and arm64 Linux, and serve WebDriver from the
  container. Read on 2026-11-20 from each repository's manifest list and tag list on Docker Hub. The
  newest stable tags carried Grid 4.52.0, Chrome 157.0.8103.38 and Firefox 159.0.1. When the project
  stops publishing an architecture, or changes how often it builds, this record's bound or its
  currency moves.
- **Google publishing Chrome for arm64 Linux**, which the arm64 Chrome image rests on.
- **Microsoft publishing Edge for amd64 Linux only.** That is why Edge's image runs only under
  emulation on Apple silicon. If an arm64 Edge image appears, Edge can come back by a new record.
- **The machine's container runtime**: that it runs Linux images for the machine's own architecture,
  and that a container can reach the machine's loopback through the runtime's name for the host. On
  a Mac, both rest on the runtime's own Linux machine and its network forwarding.
- **Apple's `safaridriver`**, as ADR-0005 states it: `safaridriver --enable` turns it on, and the
  record does not settle whether it allows one session at a time.

## Traces to

- `products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1: the owner's ruling, which this
  record carries out and which outranks every definition document (the authoring prompt's authority
  order). The SRS, SDD, FDR, PRD and UXD, each Settled, still name four browsers and the machine
  installs. This record departs from them on the owner's ruling, and their narrowing is raised on
  their own companions.
- ADR-0005, which this supersedes. Its traces stand for what carries over: SRS § 4.6 NFR-11, § 4.7
  NFR-13 and § 7 C-8; SDD § 4 RT-3, RT-4 and TS-1, § 9 TO-3 and TO-8, and § 11 R-4, R-5, R-6 and R-10;
  SDD RN-4 and RN-21.
- tracker17's QC-30 and QC-31, carried (`products/tracker17/docs/nfdr.md`; SDD § 4 RT-5, SEC-2): the
  loopback listener and the `Host` check that the way across must leave as they are.
- `<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test reads nothing of the
  machine it runs on*, its end-to-end exception; and `<CORE>/tools/empty_home.py` version 1.2.0,
  `toolchain_dirs`.
- This run's measurements of 2026-11-20, stated under *Alternatives ruled out* and *Consequences*.
  Chrome's Stable builds and dates are as Google's Chrome Releases blog was reported on 2026-11-20.

## Binds

QC-39, QC-40, QC-74, QC-76, QC-79, QC-80, QC-82, QC-84, QC-86, and the § 9 test strategy.
