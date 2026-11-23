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

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry item 4.1, because the PRD is settled and nothing else beside it would
> bring the owner's ruling of that day back to the CPO. The PRD was not edited. Its **Answer** slot
> holds the owner's own words, given in the session that ran the refine, so the fold has nothing
> to ask.

---

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 The automated checks run in Safari's engine, headless WebKit, not in the released Safari
- **Raised by:** PM — 2026-11-23
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** the end-to-end layer's third leg. As the PRD reads, an automated check passes
  in Safari "at the release of each that is current on the day the bar is checked", and that
  leg cannot be run unattended on a Mac.
- **Where it shows:** `PRD.md` line 5 (version 4: "every automated check passes in each of the
  three") and lines 88 to 90, § Success Metrics: "Wherever a bar runs an automated check, that check
  passes in each of the three supported browsers (UX Notes), at the release of each that is current
  on the day the bar is checked."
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
  The draft for the fold: an automated check passes in the current release of Chrome and of
  Firefox, and in headless WebKit, Safari's engine, in place of the released Safari. Not settled by
  the ruling, and left as the PRD now states it: Safari stays a supported browser for the operator
  (§ UX Notes, *Where people use it*, lines 194 to 196), and the owner's own pass/fail calls may
  still be made in the released Safari. The ruling says nothing about Firefox, so Firefox stays the
  released browser.
- **If a document has to be written:** none. The fold is `product-prd`'s.
- **Answer:** The owner, 2026-11-23, verbatim: "Use WebKit."
