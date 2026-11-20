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
- **Answer:** <the owner fills this in>
