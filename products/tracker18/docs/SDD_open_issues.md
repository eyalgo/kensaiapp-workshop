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
- **Answer:** <the owner fills this in>
