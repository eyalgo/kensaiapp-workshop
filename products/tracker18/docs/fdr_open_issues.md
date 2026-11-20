# FDR open issues — tracker18

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively; this file holds what the
> run could not settle from its inputs — the PRD, the SRS and the SDD.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-fdr`. It folds your answers into the FDR and drops the resolved items. When nothing is
> left open, `product-fdr` **deletes this file**: no file = the FDR is done.
>
> Your answers are never thrown away. Each time the Principal PM folds them in, it first copies this
> file whole to `docs/trail/fdr/` — so what you decided, and why, stays readable and citable for good.
>
> **§ 3 is the odd one, and worth reading twice.** The Principal PM writes the FDR *and* is the seat
> most likely to raise an item against it later, cutting the same product's documents into seeds. The
> two are different acts at different times, and § 3 keeps the later one visible instead of letting
> it be quietly folded back into § 1 as though the authoring run had asked it.

---

## 1. Open issues — behavioural questions with no answer yet

None.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item raised against the FDR after it settled

### 3.1 The setup instructions still have the operator install Edge and fetch browser drivers
- **Raised by:** Principal Architect — 2026-11-20
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** The owner ruled on 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) that the end-to-end layer's Chrome, Edge and Firefox come from a container image, not from the machine's own installs, that Safari stays the Mac's own, and that Edge is dropped from the suite and from the supported browsers if its image does not set up without trouble on Apple-silicon Macs. Measured on 2026-11-20, it does not: Edge's image is published for amd64 only, and under emulation on an Apple-silicon Mac Edge opened a session only in an unsupported single-process mode. ADR-0008 records it and supersedes ADR-0005 (`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`). The supported browsers are now Chrome, Firefox and, on a Mac, Safari. Nobody who runs the suite installs Chrome or Firefox on the machine or fetches a driver into the home folder. What the instructions owe instead is a container runtime as the end-to-end layer's prerequisite, and a setup command, run with the network on, that builds the Chrome and Firefox images on the machine: each from a base image fixed by an exact tag in the repository, with the vendor's current Linux release of the browser and the driver that matches it. The instructions also say that the command is run again to bring a browser up to its vendor's current release, because a run on an image built before the vendor's latest release does not meet SRS NFR-11, and that the end-to-end run names the release each leg drove. That is the owner's-seat answer to the architecture companion's § 1.1 (`products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1), which leaves NFR-11 as it reads. Measured on 2026-11-20, Selenium's published images trail both vendors: their newest stable build, of 2026-11-01, carries Chrome 157 and Firefox 159.0.1, while Chrome Stable has been 158.0.8127.36 and Firefox 160.0.1 since 2026-11-17. One point still waits on the owner there: how the suite reaches the container runtime (§ 1.2). Edge's removal does not wait on it. *(This paragraph was revised on 2026-11-20 by the companion-self-answer run on the architecture companion; until then it named a one-time pull of Selenium's published images.)*
- **Where it shows:** `fdr.md` R-11 (the drivers fetched for Chrome, Edge and Firefox), R-136 (the driver cache), R-138 (the four browsers, the machine's own installs), R-141 (Edge installed on a Mac), R-200 (the Linux systems by the vendors' pages), R-201 (browsers through the package manager), PD-9 (the supported browsers), and the example row for arm64 Linux. R-139, R-140 and R-142 stand.
- **If a document has to be written:** None. The rules move through `product-fdr`. The SRS and SDD narrow first, on their own companions.
- **Answer:** Fold it now, and wider than *Where it shows* lists. The owner's ruling and ADR-0008
  settle what changes. The SDD at version 4 already carries it (§ 4 RT-4, TS-1; its RN-23), so the FDR
  is now the one document the design rests on that still tells a reader to install Edge and fetch
  drivers. It does not wait for the SRS. The SRS narrows on its own companion (§ 3.1), and the ruling
  outranks every definition document, as the SDD's RN-23 records. The fold changes these:
  - **R-11** restated: setting up the test suite needs the network. It fetches the test dependencies
    and builds the Chrome and Firefox images. Building them again, to bring a browser up to its
    vendor's current release, needs the network again. No driver is fetched.
  - **R-136** and **R-141** withdrawn, their IDs not reused: there is no driver cache and no Edge.
  - **R-138** restated: the instructions name the three browsers the end-to-end tests run in, Chrome,
    Firefox and, on a Mac, Safari. Chrome and Firefox run from images the setup command builds on the
    machine, so nobody installs either one. Safari is the Mac's own. The suite needs one thing beyond
    what setting up the tracker needs: a container runtime that runs Linux images for the machine's
    own architecture and asks for no account, key or sign-up (SDD § 4 RT-4; SRS C-2).
  - **Two new rules, R-202 and R-203.** R-202: the instructions give the one command, run with the
    network on, that builds both images. R-203: the instructions say that the command is run again
    to bring a browser up to its vendor's current release, because a run on an image built before
    that release does not drive the current release PD-9 names, and that each end-to-end run names
    the release each leg drove.
  - **R-200** restated: on Linux the Chrome and Firefox legs run wherever the container runtime runs
    amd64 or arm64 Linux images, and there is no Safari leg. The dated list of Linux systems and the
    vendors' pages go.
  - **R-201** withdrawn: no browser installs through the package manager, and the SDD at version 4
    says nothing about administrator rights, so the FDR says nothing either.
  - **PD-8** restated: on Linux the end-to-end tests run where R-200 says. On a Linux with no such
    runtime, the tracker and the tests that drive no browser still run.
  - **PD-9** restated: the supported browsers are the current release of Chrome and Firefox, and of
    Safari where the machine is a Mac. Edge is not supported. Its trace names SRS NFR-13 as the
    owner's ruling narrowed it, until the SRS folds its § 3.1.
  - **PD-12** restated to "each of the three supported browsers". *Where it shows* misses this one.
  - **Examples:** the Linux row and the arm64 row are rewritten. An arm64 Linux with a container
    runtime now runs the Chrome and Firefox legs. One row is added: a run on an image built before
    the vendor's latest release names the older release, and building again brings it current.
  - **RN-3, RN-4 and RN-16** follow, and a new note gives the reason.

  R-139, R-140 and R-142 stand. R-142 holds because the built images are already on the machine when
  the network is off (SDD § 4 TS-1). This answer does not cover how the suite reaches the container
  runtime, which waits on the owner at the architecture companion's § 1.2. If that answer adds a step
  to the instructions, it reaches the FDR as a new item. Reasoning:
  `products/tracker18/docs/trail/fdr/self_answer-2.md` § 3.1.
