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
> **§ 5 names a raiser from outside the SDD's lanes entirely.** It is a seat that never held a lane in
> the SDD, reading it long after it settled and finding something only the SDD can fix.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry item 5.1, because the SDD is settled and nothing else beside it would
> bring the owner's ruling of that day back to the CTO. The SDD was not edited. Its **Answer** slot
> holds the owner's own words, given in the session that ran the refine.

---

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 The design drives the released Safari through `safaridriver`, and the owner ruled for headless WebKit
- **Raised by:** PM — 2026-11-23
- **Seat:** cto
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** `first-board`'s end-to-end leg for Safari. *Command*'s "Both suites pass, in
  every supported browser" cannot be met unattended with the released Safari.
- **Where it shows:** § 1 (`SDD.md` lines 153 to 158: "Every automated check passes in the current
  release of Chrome, Firefox and Safari"); § 4 RT-4 (lines 351 to 357: "Safari is the Mac's own,
  driven through `safaridriver`"); § 4 TS-1 (lines 556 to 566: "drive each of the three released
  browsers through WebDriver", "once in Safari where the machine is a Mac", "or Safari's driver not
  turned on"); § 6 `first-board` *Command* (line 836: "Both suites pass, in every supported browser")
  and *Artifact* (lines 854 to 855: "`safaridriver --enable` on a Mac"); § 9 TO-3 (lines 1303 to
  1317: "buys SRS NFR-11: the released browsers themselves, Firefox and Safari included, which
  Playwright does not drive in their branded form"); § 11 R-5 (lines 1370 to 1379); and the Open
  Question on `safaridriver --enable` (line 1907).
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
  The draft for the fold: RT-4 and TS-1 drive Chrome and Firefox as now and a third leg in headless
  WebKit through a browser-engine library, with no `safaridriver`; `first-board`'s *Command* reads
  "every supported browser" as Chrome, Firefox and that WebKit leg, and its *Artifact* names the
  WebKit build's setup step in place of `safaridriver --enable`; TO-3 records what the WebKit leg
  gives up; R-5 and the Open Question on `safaridriver` are rewritten or withdrawn. Not settled by
  the ruling, and for this fold to draft as choices to confirm: which library, where the WebKit leg
  runs (only on a Mac, or on Linux too), how its build is fetched at setup and kept out of every run,
  and what its release line names. MO-4 (line 463) and R-5 rest on the released Safari not focusing
  a button on a click; the gate no longer shows that in the released Safari, and how it is still
  checked (an owner check in the released Safari, or WebKit's own behaviour read as evidence) is
  also this fold's to draft. Left as the SDD now states it: Firefox stays the released browser,
  because the ruling says nothing about Firefox, and Safari stays a supported browser for the
  operator.
- **If a document has to be written:** none. The fold is `product-sdd`'s.
- **Answer:** The owner, 2026-11-23, verbatim: "Use WebKit."
