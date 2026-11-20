# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` (ADR-0008, Proposed) and `products/tracker18/docs/nfdr.md`, version 16
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:**
  - Google's Chrome version history service, the Linux Stable channel, read 2026-11-20. Chrome
    Stable is 158.0.8127.36, serving since 2026-11-17. Before it: 157.0.8103.78 (2026-11-11),
    157.0.8103.50 (2026-11-09), 157.0.8103.38 (2026-11-03). The records counted the two 157
    updates and missed 158.
  - Mozilla's product-details service, read 2026-11-20. The current Firefox release is 160.0.1,
    released 2026-11-17. The previous one was 159.0.1, released 2026-11-03.
  - Docker Hub's tag lists for `selenium/standalone-chrome` and `selenium/standalone-firefox`, read
    2026-11-20. The newest stable builds are dated 2026-11-01 and were published 2026-11-05, as
    ADR-0008 says. The build before them is dated 2026-10-10. Neither repository has a tag for
    Chrome 158 or for Firefox 160. Only the `beta` and `dev` tags moved after 2026-11-05.
  - The Release and Packages files of Google's Chrome apt repository and Mozilla's apt repository,
    read 2026-11-20. Both serve amd64 and arm64. Chrome's package is 158.0.8127.36-1 on both, and
    Firefox's is 160.0.1 on both.
  - Chrome for Testing's last-known-good versions, read 2026-11-20. Stable is 158.0.8127.36, with a
    chromedriver for `linux64` and `linux-arm64`. geckodriver's latest GitHub release, v0.37.1, has
    builds for `linux64` and `linux-aarch64`.
  - On the owner's Mac, 2026-11-20 (§ 1.2's facts). The environment was cleared and given an empty
    home, with no runtime client. A plain HTTP request to `/var/run/docker.sock` got an answer from
    Podman Engine 6.1.3 (linux/arm64), and the image list it returned includes
    `selenium/standalone-chrome:latest` and `selenium/standalone-firefox:latest`. That socket is a
    link to the Podman machine's socket, which sits under the home folder. `DOCKER_HOST` is not set
    in this session. The Docker client's settings file under the home holds two top-level keys,
    `auths` and `currentContext`; only the key names were read.
  - The pinned core's `gate_suite.py` 2.0.1, `mac_argv`, read 2026-11-20. On the owner's Mac the
    suite runs under the caller's environment, minus every `XDG_*` variable and with `HOME` and the
    toolchain folders replaced. So a `DOCKER_HOST` the caller has set reaches the suite unchanged.

## Items worked

### 1.1 — How are the Chrome and Firefox images named, and how do they stay current?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** answered
- **Why:** **(c), with the base pinned.** It is the only one of the three that contradicts nothing
  already settled.

  1. **What the answer is.** A setup command, run with the network on, builds the Chrome and
     Firefox images on the machine. Each build starts from a base image named by an exact tag
     committed in the repository. It installs the vendor's current Linux release of the browser from
     the vendor's signed package repository, with the driver of the same release: Chrome for
     Testing's chromedriver, and the geckodriver release that supports that Firefox. A build that
     cannot pair the browser with a matching driver fails and leaves the previous image as it was.
     A run never builds or pulls (QC-76 extends from "pulls" to "builds"), and a leg whose image is
     not built fails, naming the build command. Which base, Selenium's own image at a dated tag or a
     plain Linux image, is `development-design`'s to choose. Selenium's image at a dated tag keeps
     the WebDriver server and the container setup ADR-0008 already measured. Either way the base is
     a declared dependency of the tests, so C-8 fixes it at an exact tag.
  2. **The question's framing does not quite hold (check 2).** The item says NFR-11 and C-8 pull
     against each other. They do not. C-8 fixes *declared dependencies*. NFR-11 asks for *the
     released browser at the release current on the day*, which no fixed version can be. ADR-0005
     already reconciled the two by keeping the browsers outside C-8 as the operator's installs, and
     ADR-0008 carries that ("What ADR-0005 answered still binds"). The real conflict is between
     NFR-11 and how far behind Selenium's image project runs, and C-8 does not touch that. So (b)
     solves a problem C-8 never posed. It fixes the browser at an exact tag, which makes NFR-11
     harder to meet, and then rewrites NFR-11 to fit.
  3. **Why (a) and (b) fail against the settled record (check 3).** Both leave the Chrome and
     Firefox legs unable to meet NFR-11 for as long as the image project trails, whoever runs the
     suite and however recently they pulled. (a) does it by design and has QC-40's review report it
     every time. (b) does it by rewording NFR-11, which the owner confirmed in its present wording
     (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6). That is a change to the SRS, so it is
     the CTO's to make on the owner's say. Measured today, the lag is not occasional. Selenium's
     stable builds came on 2026-10-10 and 2026-11-01, about three weeks apart. Chrome Stable has
     changed four times since 2026-10-29, the last time to a new major version, 158. Firefox moved
     to 160.0.1 on 2026-11-17. On 2026-11-20 both legs would fail NFR-11 on the newest image there
     is.
  4. **(c) sits inside the owner's ruling.** The ruling is that nobody who runs the suite installs
     a browser for it (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1). Under (c),
     nobody installs one on their machine. The browser is installed inside an image the setup
     command builds, as the ruling's "a container image that carries the released browsers and
     their drivers" describes. Both vendors publish for both architectures, so the amd64 and arm64
     bound ADR-0008 states still holds (sources above). C-7's three commands and ten minutes bound
     reaching the tracker, not setting up the suite, so the minutes of building do not breach it.
  5. **The failure paths (check 4).**
     - *Empty:* on a fresh machine no image is built yet, so each leg fails, naming the build
       command, the same way QC-76 already handles a missing image.
     - *Absent:* if a vendor's repository or the base registry is unreachable during the build, the
       build fails and the previous image stays. The run then drives that older browser, its
       release line names it, and QC-40's review says it is not current. Nothing passes as current
       when it is not.
     - *Stale:* the browser is current on the day its image was built, not on every later day. The
       per-run release line (QC-82) and QC-40's review make that visible, and re-running the build
       fixes it. This is the one thing (c) cannot remove. NFR-11 can be met, but only by an
       operator who rebuilds before the run. Under (a) and (b), no operator can meet it.
     - *Concurrent:* a rebuild while a run is under way leaves that run's containers on the old
       image. The next run starts from the new one.
     - *Refused:* a package whose signature fails to verify stops the build. Nothing unsigned goes
       into an image.
     - *Network off:* the built images are already in the runtime's store, so SRS AC-2's second
       pass needs no network.
  6. **Where I was close to leaving it for you, and what would tip it.** The cost of (c) is setup
     weight: tracker18 owns a container build, and refreshing a browser means minutes of building
     instead of a pull. If you would rather keep setup to a pull and accept that the Chrome and
     Firefox legs often run a release behind, override with (a), and also put an NFR-11 change to
     the CTO on the SRS's companion. Without that change, (a) builds in a requirement the records
     can never meet. I did not leave this item for you because every option stays inside your
     ruling and only (c) also keeps NFR-11. Choosing among designs that all meet the requirements
     is this seat's job.
  7. **What this item's text gets wrong.** I report this and do not correct it, because the wording
     is `product-architecture`'s. The item, ADR-0008's *Consequences* and QC-40 all say Chrome
     Stable "has moved twice". It has moved three times: twice within 157, then to 158.0.8127.36 on
     2026-11-17. They also name only the Chrome leg as failing NFR-11. The Firefox image's 159.0.1
     trails Mozilla's 160.0.1 too. The answer in the slot says so, so the fold corrects both records
     with these figures. ADR-0008's *Dependence* gains Google's and Mozilla's Linux package
     repositories, Chrome for Testing, and geckodriver's releases, and moves Selenium's images from
     what the legs run to a candidate base.
  8. **What else it moves.** The FDR companion's item 3.1 named a one-time pull of the images. The
     SDD companion's item 5.1 said the driver fetch and the vendors' Linux install pages were gone
     from the design. Both now say what (c) means for them (below, *Companions opened*). This answer
     owes the SRS nothing, and the SRS, PRD and UXD items' sentence that § 1.1 "may move SRS
     NFR-11's reading" is now settled the other way. I left those three items alone, because what
     they ask, Edge's removal, does not change.

  § 1.2 was decided after this item, and the two agree. The build runs at setup, with the
  operator's own runtime client and home, so § 1.2's question of how a test reaches the runtime
  does not reach it.

## Left for the owner

### 1.2 — How does the end-to-end layer reach the container runtime under the house testing rule and the gate's empty home?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** left for the owner
- **Why:** All three ways out change shared core's testing rule: its end-to-end exception has to name
  a browser started from an image through the machine's container runtime, or the gate has to give
  up running the browsers unattended. That rule is doctrine, and doctrine is yours, which no role
  may override (`<CORE>/roles/CROSS_ROLE.md` § 3). There is also a ground I can name and cannot
  see: this instance reads a shared core whose public copy is KensaiApp, so only you know whether
  the exception is written there for every product or held for this one. This is the same ground
  the driver-cache exception was left to you on (`products/tracker18/docs/trail/architecture/self_answer-2.md`
  § 1.1), and you answered it then by stating the exception in the rule. The item does not split.
  How the harness reaches the runtime is the records' half, but it depends on which exception you
  write, since (a) and (b) need different harnesses, so it cannot be answered alone. The slot stays
  open.
- **The answer I would have given:** **(b), the socket outside the home, with the harness speaking
  the runtime's API itself rather than through a client program.**

  1. **What it is.** The harness reaches the runtime only through the Docker-compatible socket that
     `DOCKER_HOST` names, or else `/var/run/docker.sock`. It sends that socket the Docker Engine API's
     plain HTTP requests from Python's standard library. It needs no `docker` or `podman` program,
     no settings file under the home, and no new declared dependency, so C-8 gains nothing. Shared
     core takes one change: the testing rule's end-to-end exception also covers a released browser
     that a test starts from an image through the machine's container runtime, reached at a socket
     the test names outside the home. `empty_home.py` takes none. On your Mac the gate tool drops
     only the `XDG_*` variables and replaces the home and the toolchain folders, so a `DOCKER_HOST`
     you have set reaches the suite as it is (`gate_suite.py` 2.0.1, `mac_argv`).
  2. **It works today on your Mac, measured.** With the environment cleared, an empty home and no
     client program, a request to `/var/run/docker.sock` was answered by Podman Engine 6.1.3, and
     the image list it gave back has both Selenium images.
  3. **Why not (a).** Carrying the runtime client's settings across the empty home carries the
     Docker settings file. On your Mac that file holds `auths`, the registry credentials, beside
     `currentContext`, so every end-to-end test would run with your registry credentials in reach.
     And the item's own measurement shows that with your real settings Docker's chosen context
     points at a runtime that is not running, so (a) fails on the very machine the gate runs on.
     It also takes two core changes instead of one.
  4. **Why not (c).** NFDR § 10 says the card's `Test command:` runs `pytest tests/e2e/` once that
     folder holds tests (its `testpaths` is `tests`). A layer the operator has to start by hand would
     not be checked on any unattended seal, which is where most changes are closed.
  5. **The failure paths, and two facts the exception's wording must meet.**
     - *On this Mac, `/var/run/docker.sock` is a link to the Podman machine's socket under your home
       folder.* The harness names no path under the home, and the commit-time check would see none.
       But the socket it opens resolves there. So the exception should read "a socket the test names
       outside the home", not "a socket outside the home". Otherwise this Mac breaks the rule as
       written.
     - *On Linux with rootless Podman, the socket sits under `XDG_RUNTIME_DIR`, which the empty home
       drops.* There the operator sets `DOCKER_HOST`, and the README says how.
     - *Absent or refused:* if there is no socket, or permission to it is refused, the leg fails,
       naming `DOCKER_HOST` and the README's step. It never skips.
     - *Stale:* a `DOCKER_HOST` that points at a stopped runtime fails the same way.
     - *Concurrent:* two runs at once each give their containers unique names and ports the runtime
       assigns, and each removes only its own containers. A run that was killed leaves containers
       behind, so the harness labels them, and the next run removes only stale ones it can prove are
       its own.
  6. **What I was close to.** (c) keeps the rule unchanged, and that is worth something. It loses
     because the browsers would then never be checked when you are not there.

## Skipped

None this run.

## Companions opened

- **`products/tracker18/docs/fdr_open_issues.md`** — **updated** — companion to `fdr.md`, item
  `3.1`, whose *What it blocks* field previously read, from its third sentence on: "Nobody who runs
  the suite installs Chrome or Firefox or fetches a driver. What the instructions owe instead is a
  container runtime as the end-to-end layer's prerequisite, and a one-time pull of the two images
  with the network on. Two points of the new design still wait on the owner, on the architecture
  companion: how the images are named and kept current (§ 1.1, which may move SRS NFR-11's reading
  of "current"), and how the suite reaches the container runtime (§ 1.2). Edge's removal does not
  wait on either." It now names the build command, re-running it to stay current, and the measured
  lag. Landed in commit `b2f82039`. That commit carries no `Reasoning-Effort:` trailer: this run
  left the flag off it, and the SDD commit and this one carry it.
- **`products/tracker18/docs/SDD_open_issues.md`** — **updated** — companion to `SDD.md`, item
  `5.1`, whose *What it blocks* field previously read, from its third sentence on: "Chrome and
  Firefox now run from Selenium's published images through the machine's container runtime, so the
  driver fetch, the driver cache and the vendors' Linux install pages are gone from the design. Two
  points of the new design still wait on the owner, on the architecture companion: how the images
  are named and kept current (§ 1.1, which may move SRS NFR-11's reading of "current"), and how the
  suite reaches the container runtime (§ 1.2). Edge's removal does not wait on either." It now says
  the driver fetch moves into the image build and the vendors' Linux packages still bound the
  layer. Landed in commit `dfaf9300`.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
- **products/tracker18/docs/fdr.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 FDR`
- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 SDD`
