# SDD open issues — tracker18

> Companion to `SDD.md`. The CTO wrote the SDD; this file holds what that run could not settle from
> its inputs (the PRD, the SRS, the UXD, and any context or constraints), and the calls that are the
> CPO's or the CDO's to make. An item whose call is the CPO's or the CDO's carries that seat's
> `Seat:`; an item whose call is the CTO's carries `cto` or no `Seat:` field.
>
> **Answer inline** — fill each **Answer** / **Confirm or override** / **Keep or re-cut** /
> **Your call** slot — **commit this file**, then re-run `product-sdd`. It folds your answers into
> the SDD and drops the resolved items. When nothing is left open, `product-sdd` **deletes this
> file**: no file = the SDD is done.
>
> Your answers are never thrown away. Each time `product-sdd` folds them in, it first copies this
> file whole to `docs/trail/sdd/` — so what you decided, and why, stays readable and citable for good.
>
> **An item may name the seat that answers it.** Any item in any section carries an optional
> `- **Seat:** <seat>` field beside its other fields. Its value is the name of the agent whose posture
> answers the item — `cto`, `cpo` or `cdo`. An item with no usable value, whether the field is absent,
> empty or still the `<seat>` placeholder, is answered in the seat of the skill that produced this file.
> The field names the *answering* seat. It is not the seat that raised the item (`Raised by:` /
> `Held by:`), and it is not the document an answer belongs to.
>
> **An item in §§ 1–3 names the seat that raised it.** An item the CPO raised is a product call and
> an item the CTO raised is a technical one, and the answer that settles one does not settle the
> other. **§ 4 names two seats and no raiser** — a
> disagreement is not something one seat asked, it is two positions held by different seats, and the
> answer that settles it picks between them.
>
> **§ 5 names a raiser from outside the SDD's lanes entirely.** §§ 1–4 are all the SDD's own three
> lane seats; § 5 is a seat that never held a lane in it, reading it long after it settled and
> finding something only the SDD can fix. Its `Raised by:` therefore takes a wider set than §§ 1–3's,
> which stay fixed to the three lane seats on purpose.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

None.

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 The end-to-end design still drives the machine's installed browsers, Edge among them
- **Raised by:** Principal Architect — 2026-11-20
- **Seat:** cto
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** The owner ruled on 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) that the end-to-end layer's Chrome, Edge and Firefox come from a container image, not from the machine's own installs, that Safari stays the Mac's own, and that Edge is dropped from the suite and from the supported browsers if its image does not set up without trouble on Apple-silicon Macs. Measured on 2026-11-20, it does not: Edge's image is published for amd64 only, and under emulation on an Apple-silicon Mac Edge opened a session only in an unsupported single-process mode. ADR-0008 records it and supersedes ADR-0005 (`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`). The supported browsers are now Chrome, Firefox and, on a Mac, Safari. Chrome and Firefox now run through the machine's container runtime from images built on the machine at setup. Each build starts from a base image fixed by an exact tag in the repository, and installs the vendor's current Linux release of the browser with the driver that matches it. So the driver cache under the home folder and the operator's own browser installs are gone from the design, and the driver fetch moves into the image build. The vendors' Linux packages still bound the layer, now as what the build installs for amd64 and arm64 rather than as what the operator installs. Measured on 2026-11-20, Google's and Mozilla's Linux package repositories both serve amd64 and arm64, at Chrome 158.0.8127.36 and Firefox 160.0.1, and Chrome for Testing and geckodriver 0.37.1 publish a driver for both. That is the owner's-seat answer to the architecture companion's § 1.1 (`products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1), which leaves SRS NFR-11 as it reads. One point still waits on the owner there: how the suite reaches the container runtime (§ 1.2). Edge's removal does not wait on it. *(This paragraph was revised on 2026-11-20 by the companion-self-answer run on the architecture companion; until then it said Chrome and Firefox run from Selenium's published images, and that the driver fetch and the vendors' Linux install pages were gone from the design.)*
- **Where it shows:** `SDD.md` § 4 RT-3, RT-4 and TS-1; § 6, `slab-travel`'s "Chrome, Edge and Safari"; § 9 TO-3 and TO-8; § 11 R-4, R-5, R-6 and R-10; § Open Questions, the third and fourth items; SDD RN-4 and RN-21.
- **If a document has to be written:** None. The SDD's description follows ADR-0008, through `product-sdd`.
- **Answer:** The SDD follows the owner's ruling of 2026-11-20 and the architecture companion's § 1.1 answer, and states the end-to-end layer as it now stands, in this seat's parts. (1) **The supported browsers are Chrome, Firefox and, on a Mac, Safari.** Edge is in no leg and no list. § 1's four-browser line and § 6's *Moves toward* lines are the CPO's parts: they narrow on the owner's ruling, which outranks the seats, not on this seat's call, and the PRD they restate narrows on its own companion (§ 4.1). Every *Command* line in § 6 reads "in every supported browser", three, with Safari where the machine is a Mac. § 2's forces, § 4 MO-5, § 6 `slab-travel`, § 11 R-1 and the first Open Question name Chrome and Safari where they named Chrome, Edge and Safari. § 9 TO-8 reads three browsers, about three times tracker17's run. (2) **§ 4 RT-4.** Chrome and Firefox run in containers, from images built on the machine at setup by one command run with the network on. Each build starts from a base image fixed by an exact tag committed in the repository, which SRS C-8 fixes and a change moves, and installs the vendor's current Linux release of the browser from the vendor's signed package repository with the driver of the same release: Chrome for Testing's chromedriver, and the geckodriver release that supports that Firefox. A build that cannot pair the browser with a matching driver fails and leaves the previous image in place. Which base image, is `development-design`'s choice. A run never builds or pulls, and a leg whose image is not built fails, naming the build command. The browser is current on the day its image was built, the release line names what each leg drove, and the operator re-runs the build to catch up; so SRS NFR-11 is met as it reads, and the browsers stay outside C-8 as the operator's installs did. `tests/e2e/fetch_drivers.py`, the driver cache under the home folder, `SE_OFFLINE` and the vendors' install pages leave the design. `selenium` stays pinned in the `dev` group and locked. `safaridriver --enable` stays, on a Mac. The suite's prerequisite is a container runtime that runs Linux images for the machine's own architecture and asks for no account (SRS C-2); it is the operator's install, outside C-8, as the browsers were. The Linux bound: the Chrome and Firefox legs run wherever such a runtime runs amd64 or arm64 Linux images. The dated list of four Linux families and the four vendors' pages go, and arm64 Linux joins, because Edge was what kept it out. Both vendors' repositories serve amd64 and arm64, read 2026-11-20: Chrome 158.0.8127.36-1 on both, Firefox 160.0.1 on both, chromedriver for linux64 and linux-arm64 at 158.0.8127.36, geckodriver 0.37.1 for linux64 and linux-aarch64. SRS C-7 is untouched: everything here is the suite's. (3) **§ 4 TS-1.** Every test runs once in Chrome, once in Firefox, and once in Safari where the machine is a Mac. A leg whose browser cannot start fails and does not skip: no container runtime, an image not built, Safari's driver not turned on. One release line per browser. The whole suite passes again with the network off, because the built images are already in the runtime's store. The browser in a container opens the tracker at `127.0.0.1` and its port, and the harness changes neither the listener nor the `Host` check (§ 4 RT-5, SEC-2; NFDR QC-86); how the harness carries the way across is the change design's. (4) **§ 9 TO-3** reads: Chrome and Firefox from images built at setup, Safari on the Mac, through WebDriver with Selenium's Python bindings. It gives up Edge's leg and the operator's browser installs, and gains a container runtime to install and a build of minutes; undoing it brings the installs back, or needs an Edge image that sets up on Apple-silicon Macs. (5) **§ 11.** R-4 becomes an image that trails the vendor's current release: shows up as the release line against the vendor's release, which QC-40's review reads; response, re-run the build. R-6 becomes no container runtime, or an image not built, on the machine on the day of the check: the leg fails naming the step. R-10 keeps the macOS-only check and says a Linux run needs a runtime that runs Linux images. R-5 stands. (6) **§ 6 `first-board`'s artifact line.** The README's test section names the container runtime as the suite's prerequisite, the build command, that it is run again to catch a vendor's release, `uv run pytest tests/e2e/`, the network-off run and `safaridriver --enable`; it names no driver fetch, no driver cache and no Edge. `tests/e2e/fetch_drivers.py` is no longer an artifact. (7) **Open Questions.** The third item reads three browsers. A new item carries what waits on the owner at the architecture companion's § 1.2, how a test reaches the container runtime under the house testing rule and the gate tool's empty home; this design picks none of its three ways until then. (8) **The fold records its inputs as they stand.** ADR-0008 is Proposed, and its Decision still says Selenium's published images until the architecture fold of § 1.1 lands; the SRS, at version 3, still names four browsers and narrows on its companion § 3.1. Where this document cites SRS NFR-11 or NFR-13 for the browser set, it says the set is as the owner's ruling narrowed it. RN-4 and RN-21 take the change, and a new review note says why. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-3.md` § 5.1.
