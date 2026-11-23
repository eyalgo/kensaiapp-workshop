# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. A decision none of those inputs states, which
> the run wrote into the decisions document, `architecture_decisions.md`, is still a choice to confirm
> here.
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

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry item 3.1, because both records are settled and nothing else beside
> them would bring the owner's ruling of that day back to the Principal Architect. Neither record
> was edited. Its **Answer** slot holds the owner's own words, given in the session that ran the
> refine.

---

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 The Safari leg is to be headless WebKit, which ADR-0005 and ADR-0008 ruled out
- **Raised by:** PM — 2026-11-23
- **Which record:** `adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`
  (its Safari-on-the-Mac decision and its ruled-out alternative), `adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`
  (already superseded; its ruled-out alternative is the reason ADR-0008 cites),
  `adr/0003-run-one-bounded-script-in-every-page.md` (its *Dependence*), and `nfdr.md` § 2 B-4,
  QC-76, QC-82, § 9 and § 10
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** the harness's third leg. No record decides the WebKit leg, and QC-76's and
  QC-82's walks are written for `safaridriver`.
- **Where it shows:** ADR-0008 *Decision* ("Safari on the Mac") and *Alternatives ruled out*, lines
  145 to 147: "Keep tracker17's browser-driving library ... It lost for the reason ADR-0005 gives:
  its Firefox and Safari are engine builds, not the released browsers"; ADR-0005 lines 44 to 47, the
  same reason. ADR-0003 *Dependence*, lines 91 to 92: "Safari's choice not to focus a button on a
  click". `nfdr.md` B-4 (line 275: "Safari and its driver ship with macOS"); the dependency-audit
  clause (lines 335 to 338: "Safari comes with macOS ... The operator meets Safari's by updating
  macOS"); QC-76 (lines 360 to 368: "The Safari leg starts macOS's own `safaridriver` at a path the
  harness names", and its walk "when the module that creates the Safari driver hands it no driver
  path"); QC-82 (lines 549 to 555: "for Safari on a Mac, its driver not turned on", and its walk's
  "Safari's leg on a machine that is not a Mac excepted"); § 9's layer-5 table row (line 585) and
  its bullets *Layer 5 runs on fewer systems than the rest* and *Layer 5 reads the machine in two
  ways* (lines 624 to 636, the latter: "The Safari leg drives the Mac's own Safari, a browser
  installed on the machine"), and the Safari readings in lines 605 to 607 and 648 to 660; § 10's
  preamble (lines 785 to 786: "and Safari on a Mac only, as QC-82's walk allows"); RN-6 (lines 952
  to 954).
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
  The draft for the fold: a new ADR that supersedes ADR-0008's Safari half (or ADR-0008 whole, the
  Chrome and Firefox legs carried unchanged) and decides the third leg as headless WebKit through a
  browser-engine library; whether that is a superseding ADR or another shape is
  `product-architecture`'s call. The NFDR follows: B-4 and the audit clause name the library and its
  WebKit build, QC-76 says how that build is installed at setup and never during a run, with its walk
  re-aimed, QC-82 names what fails when the build is missing, and § 9's two layer-5 bullets, the
  table row and § 10's preamble say where the leg runs. The Safari readings in § 9 stay as the record
  of those runs. Not settled by the ruling, and for this fold to draft as choices to confirm: which
  library and at what pin, where the WebKit leg runs (only on a Mac, or in a Linux image as well),
  what its release line names, and whether ADR-0003's dependence on the released Safari's focus
  behaviour is checked another way now that the gate drives WebKit. Left as the records now state
  them: the Chrome and Firefox legs, from images built on the machine, stay as ADR-0008 decided,
  because the ruling says nothing about Firefox.
- **If a document has to be written:** a new ADR, if the fold judges one owed. Its writing tool is
  `product-architecture`.
- **Answer:** The owner, 2026-11-23, verbatim: "Use WebKit."
