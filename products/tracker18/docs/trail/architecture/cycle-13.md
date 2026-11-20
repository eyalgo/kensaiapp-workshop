# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the SRS, the SDD
> and the FDR.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

---

## 1. Open issues — questions with no answer yet

### 1.1 How are the Chrome and Firefox images named, and how do they stay current?
- **Lands in:** both — `adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`
  (its Decision and Consequences), and `nfdr.md` B-4, QC-39 and QC-40
- **Why it matters:** Your ruling puts Chrome and Firefox in Selenium's published images. Two
  requirements now pull against each other, and the records can't pick between them for you:
  - SRS NFR-11 asks for the browser release current on the day the suite runs.
  - SRS C-8 asks for every declared dependency to be fixed at an exact version.

  The images lag. Measured on 2026-11-20: the newest stable Chrome image was built on 2026-11-01 and
  carries Chrome 157.0.8103.38, Chrome's first 157 Stable build. Chrome Stable has moved twice
  since: on 2026-11-09, with a fix for a flaw exploited in the wild, and on 2026-11-11. QC-40's review
  already says a run on a browser that isn't the current release does not meet NFR-11. So today, a
  run on the newest image fails that review for Chrome, and it will again between each of the image
  project's builds.

  Three ways to answer, each defensible:
  - **(a) A moving tag, outside C-8.** The harness names each image by its moving stable tag, and a
    setup step pulls it with the network on. The image is the operator's toolchain, as the installed
    browsers were under ADR-0005, so C-8 doesn't reach it. A run made while the image trails the
    vendor fails QC-40's review, as it does now. This changes no upstream document, and it is the
    closest to what the records already say. Its cost: the Chrome leg will often not meet NFR-11 for
    days at a time, through no fault of the change.
  - **(b) A dated tag pinned in the repository.** Each image is named by a dated tag such as
    `157.0-20261101` and moved by a change, the way the Behave Playwright pin moves. It is held to
    QC-39 and QC-40 with their dated-exception path. NFR-11 then reads as "the newest release the
    image project has built", which is an SRS change and goes to the CTO on the SRS's companion. Its
    cost: someone moves the pin, and C-8 is met.
  - **(c) Images tracker18 builds itself.** The product builds its own image from each vendor's
    current Linux package at setup, so the browser is current on the day it is built. Its cost:
    tracker18 then owns a container build, and setup needs the network and minutes of building.
- **Answer:** (c), with the base pinned. A setup command, run with the network on, builds the Chrome
  and Firefox images on the machine. Each build starts from a base image named by an exact tag
  committed in the repository, which C-8 fixes and a change moves. It installs the vendor's current
  Linux release of the browser from the vendor's signed package repository, with the driver of the
  same release: Chrome for Testing's chromedriver, and the geckodriver release that supports that
  Firefox. A build that cannot pair the browser with a matching driver fails and leaves the previous
  image in place. A run never builds or pulls (QC-76), and a leg whose image is not built fails,
  naming the build command. The browser is current on the day its image was built: the run names
  the release each leg drove (QC-82), QC-40's review compares it with the vendor's current release,
  and the operator re-runs the build to catch up. The browser and its driver stay outside C-8 on
  NFR-11's own demand for the current release, as the installed browsers did under ADR-0005, so
  no SRS change is owed. (a) and (b) both leave the Chrome and Firefox legs unable to meet NFR-11
  for as long as the image project trails. Measured on 2026-11-20, it trails both vendors: its
  newest stable build, of 2026-11-01, carries Chrome 157 and Firefox 159.0.1, while Chrome Stable
  has been 158.0.8127.36 and Firefox 160.0.1 since 2026-11-17. This item's text counts two Chrome
  moves and none for Firefox, so the fold corrects ADR-0008's Consequences and QC-40 with these
  figures. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1.

### 1.2 How does the end-to-end layer reach the container runtime under the house testing rule and the gate's empty home?
- **Lands in:** both — ADR-0008 (its Consequences and Dependence), and `nfdr.md` § 9's second
  layer-5 bullet. Each option below also changes shared core, which these records only name.
- **Why it matters:** The house rule says a test reads nothing of the machine it runs on. Its one
  end-to-end exception, your call of 2026-11-17, covers a browser installed on the machine and its
  driver folder (`testing_doctrine.md` § *A test reads nothing of the machine it runs on*). Safari's
  leg still fits it. Chrome's and Firefox's don't: a test that starts a browser from an image goes
  through the machine's container runtime, which the exception doesn't name.

  The gate tool runs the suite with an empty home. Measured on 2026-11-20 on your Mac:
  - With an empty home, Podman's own client found no machine at all.
  - With an empty home, Docker's client reached the runtime only through the system socket
    `/var/run/docker.sock`, which this Mac happens to link to the Podman machine.
  - With the real home, Docker's chosen context pointed at a runtime that wasn't running, so it
    failed.

  So whether the Chrome and Firefox legs can run at the gate depends on how each machine happens to
  be set up. Three ways to answer:
  - **(a) As you answered for the driver cache.** Shared core widens the end-to-end exception to a
    browser a test starts from an image through the machine's container runtime. The empty home
    carries the runtime client's settings across, Docker's contexts and Podman's machine connection,
    as it carries Selenium's driver cache. This needs two changes to shared core, raised there.
  - **(b) A socket outside the home.** The harness talks to the runtime only through the
    Docker-compatible socket that `DOCKER_HOST` names, or else `/var/run/docker.sock`. Neither lives
    under the home, so the empty home needs no change. The exception is still widened, which is one
    change to shared core. Its cost: a machine whose runtime offers no such socket has to make one,
    and the README says how.
  - **(c) The operator starts the browsers.** A setup step, run by hand, starts the two browser
    containers before the suite. The harness only opens WebDriver at their addresses, so no test
    starts a process or reads the runtime. Its cost: the gate's `Test command:` can't run layer 5
    unless something starts the containers first, so a change's seal would not check the browsers
    unattended.
- **Answer:** <the owner fills this in>

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

None.
