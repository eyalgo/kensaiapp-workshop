# SRS open issues — tracker18

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry item 3.1, because the SRS is settled and nothing else beside it would
> bring the owner's ruling of that day back to the CTO. The SRS was not edited. Its **Answer** slot
> holds the owner's own words, given in the session that ran the refine, so the fold has nothing
> to ask.

---

## 3. Raised from downstream — an item from a seat that did not write the SRS

### 3.1 The end-to-end layer's Safari leg becomes headless WebKit, not the released Safari
- **Raised by:** PM — 2026-11-23
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** the end-to-end layer's third leg, which NFR-11 requires to be the released
  Safari and which cannot be run unattended on a Mac.
- **Where it shows:** NFR-11 (`SRS.md` lines 329 to 337: "using the released browser itself at the
  release current on the day it runs", and "The Safari leg runs where the machine is a Mac"); RN-12
  (lines 654 to 660: "drive the released browsers, not engine builds ... Such builds of Firefox and
  of Safari's engine are not those browsers' releases"); AC-2 (lines 464 to 469); § 8's first rule
  (line 444: "with Safari where the machine is a Mac"); FR-44's browser line (lines 133 to 135:
  "that the Safari leg runs only where the machine is a Mac"); § 5.3's *At setup* (lines 391 to 396:
  "Safari is the Mac's own"); and RN-22 (line 717 on).
  **Already decided by the owner — this item is for folding, not for asking again.** The owner's
  ruling of 2026-11-23, verbatim: "Use WebKit." What it answered: on the owner's Mac, the
  end-to-end layer's Safari leg, driven through `safaridriver`, passes only while Safari's window
  stays in front and nobody touches the machine. The owner saw that "whenever safari loses focus,
  the test stops" and said "it is not workable like that". Of three ways offered (the released
  Safari kept outside the gate, the released Safari in a separate macOS session or virtual machine,
  or headless WebKit through a browser-engine library such as Playwright), the owner chose headless
  WebKit. Told that this reverses SRS NFR-11's "released browsers" requirement, ADR-0005's and
  ADR-0008's ruled-out alternative and ADR-0008's Safari-on-the-Mac decision, and that the gate
  would no longer show ADR-0003's dependence on Safari not focusing a button on a click in the
  released Safari, the owner confirmed: "Use WebKit."
  The draft for the fold: NFR-11's end-to-end layer drives the released Chrome and Firefox, and
  headless WebKit through a browser-engine library in place of the released Safari; RN-12 records
  that the owner reversed its Safari half; AC-2, § 8's first rule and FR-44 follow; § 5.3 says how
  the WebKit build arrives at setup and whether C-8 fixes it. Not settled by the ruling, and for this
  fold to draft as a choice to confirm: where the WebKit leg runs (only on a Mac, as the Safari leg
  did, or on Linux too), and what each run's release line names for it. Left as the SRS now states
  it: NFR-13 keeps Safari as a supported browser for the operator, § 8's owner checks may still be
  made in the released Safari, and Firefox stays the released browser, because the ruling says
  nothing about Firefox.
- **If a document has to be written:** none. The fold is `product-srs`'s.
- **Answer:** The owner, 2026-11-23, verbatim: "Use WebKit."
