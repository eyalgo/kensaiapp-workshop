# FDR open issues — tracker18

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively. This file holds what the
> run could not settle from its inputs: the PRD, the project's finish line and the documents the
> project card's `Source material:` line names, with the SRS and the SDD where the product has them.
> A choice that none of those inputs states stays here for you to confirm, even when the run has
> written it into the decisions document, `fdr_decisions.md`.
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

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry item 3.1, because the FDR is settled and nothing else beside it would
> bring the owner's ruling of that day back to the Principal PM. The FDR was not edited. Its
> **Answer** slot holds the owner's own words, given in the session that ran the refine.

---

## 3. Raised from downstream — an item raised against the FDR after it settled

### 3.1 The instructions and the end-to-end rules still name the released Safari and `safaridriver --enable`
- **Raised by:** PM — 2026-11-23
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** the README's setup text for the end-to-end layer's third leg, which would
  tell the operator to turn on a driver the suite no longer uses.
- **Where it shows:** R-138 (`fdr.md` lines 104 to 106: "Safari is the Mac's own"); R-139 (line 125:
  "the Safari leg ... runs only where the machine is a Mac"); R-140 (line 127: "the one-time command
  that turns on Safari's driver"); R-200 (lines 134 to 136: "there is no Safari leg"); PD-8 (line 327);
  PD-12 (lines 337 to 341: "using the released browser itself"); and the two Linux rows of the
  example table (lines 425 and 426).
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
  The draft for the fold: R-138 names the third leg as headless WebKit, R-140 gives the setup step
  that installs the WebKit build in place of `safaridriver --enable`, PD-12 drops "the released
  browser itself" for that leg, and R-139, R-200, PD-8 and the two table rows say where the WebKit
  leg runs once the SRS and the SDD have said it. Not settled by the ruling, and for the upstream
  folds: where the WebKit leg runs, and what its release line names. Left as the FDR now states it:
  PD-9 keeps Safari as a supported browser for the operator, and Firefox stays the released browser,
  because the ruling says nothing about Firefox.
- **If a document has to be written:** none. The fold is `product-fdr`'s, after the SRS and the SDD
  have folded their own items on the same ruling.
- **Answer:** The owner, 2026-11-23, verbatim: "Use WebKit."
