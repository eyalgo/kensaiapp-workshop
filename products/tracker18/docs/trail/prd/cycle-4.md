# PRD open issues — tracker18

> Companion to `PRD.md`. The CPO authored the PRD non-interactively; this file holds
> what it could not settle from the inputs. **Answer inline** — fill each **Answer** /
> **Confirm-or-override** slot — **commit this file**, then re-run `product-prd`. It folds
> your answers into the PRD and drops the resolved items. When nothing is left unresolved,
> `product-prd` clears this file: no file = the PRD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies
> this file whole to `docs/trail/prd/` — so what you decided, and why, stays readable
> and citable for good.
>
> **§§ 1–3 are the CPO's own questions. § 4 is not.** It holds what a seat downstream of the PRD —
> one that never wrote a line of it — found missing while working from the documents the PRD
> grounds. Same file, same fold, different asker.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

None.

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 The supported browsers drop Edge: Chrome, Firefox and, on a Mac, Safari
- **Raised by:** Principal Architect — 2026-11-20
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** The owner ruled on 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) that the end-to-end layer's Chrome, Edge and Firefox come from a container image, not from the machine's own installs, that Safari stays the Mac's own, and that Edge is dropped from the suite and from the supported browsers if its image does not set up without trouble on Apple-silicon Macs. Measured on 2026-11-20, it does not: Edge's image is published for amd64 only, and under emulation on an Apple-silicon Mac Edge opened a session only in an unsupported single-process mode. ADR-0008 records it and supersedes ADR-0005 (`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`). The supported browsers are now Chrome, Firefox and, on a Mac, Safari. The PRD still promises Edge, and the SRS's browser requirement derives from it.
- **Where it shows:** `PRD.md` § UX Notes, *Where people use it* ("Chrome, Edge, Firefox and Safari"), and § Success Metrics, "each of the four supported browsers". The project's finish line restates both, in its paragraph *Where each bar is checked* ("each of the four supported browsers: Chrome, Edge, Firefox and Safari"), which cites these two sections (`system/projects/tracker18/finish_line.md`). *(This sentence was added on 2026-11-20 by the Principal PM's `product-fdr` run, which found the finish line naming Edge and no companion item naming it.)*
- **If a document has to be written:** None. The PRD's browser list narrows, through `product-prd`. The SRS, SDD, FDR and UXD narrow on their own companions.
- **Answer:** confirm. The owner, 2026-11-20: "If edge is too complicated to set-up, then we won't use it." The measurement found it is (ADR-0008), so Edge is dropped: the supported browsers are Chrome, Firefox and, on a Mac, Safari.
