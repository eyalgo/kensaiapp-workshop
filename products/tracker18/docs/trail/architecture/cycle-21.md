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
> run of 2026-11-22, to carry item 3.1, because both records are Settled and nothing else beside
> them would bring it back to the Principal Architect. Neither record was edited.

---

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 Two § 9 bullets say Safari's remote automation is off, and it is now on
- **Raised by:** PM — 2026-11-22
- **Which record:** `nfdr.md` § 9, the bullet *The script has no layer 1 to 4 of its own* and the
  bullet *Layer 5 reads the machine in two ways*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. A reader is told Safari's leg cannot start on the owner's
  Mac when it does.
- **Where it shows:** `nfdr.md` lines 606 to 607: "Safari's leg under the gate is not measured,
  because its session did not start: Safari's remote automation is off on that Mac." Lines 648 to
  650: "Safari's leg failed and did not skip, because Safari's remote automation is not turned on,
  so the run exited 1 on that leg alone (QC-82)." The owner turned Safari's remote automation on
  on 2026-11-22. On the owner's Mac, outside the gate tool, a disposable clone of the repository
  that holds the product ran the project card's whole `Test command:`, and it exited 0: the
  end-to-end run gave 3 passed and printed a release line for each of Chrome, Firefox and Safari
  (`Safari release: 26.6.2`). The draft for the fold: keep the gate run's reading as the record of
  that run, say that it failed Safari's leg because the setting was off at the time, and add that
  with the setting on, the whole command, run outside the gate tool, passes all three legs. Whether
  Safari's leg passes under the gate tool's empty home is still not measured.
- **If a document has to be written:** none. The fold is `product-architecture`'s.
- **Answer:** confirm the draft, with three additions. Fold it as drafted: the gate run of 2026-11-22 stays the record of that run, its Safari failure is said to be because remote automation was off at the time, and the run outside the gate tool with the setting on, all three legs passing, is added. (1) Write the setting as a dated reading, never in the present tense: "on 2026-11-22 it was on", not "it is on". The setting belongs to the machine, the owner can turn it off again, and the present tense is how these two sentences went false. QC-82 already says what follows when it is off: Safari's leg fails and does not skip. (2) In the first bullet, keep "Safari's leg under the gate is not measured", but drop the reason "its session did not start: Safari's remote automation is off on that Mac". The gate run's failure stays the second bullet's to record. The reason the leg is unmeasured under the gate is now that nothing has run it under the gate tool since the setting was turned on. (3) The outside-the-gate reading has a second measurement behind it: on 2026-11-22, at commit `b32cdce3`, this run ran Safari's leg alone in a disposable clone, outside the gate tool. It passed and printed `Safari release: 26.6.2`. No other sentence in `nfdr.md` or `adr/` says the setting is off. The ADRs' `safaridriver --enable` lines say how it is turned on, and they stay true. The reasoning is `products/tracker18/docs/trail/architecture/self_answer-32.md` § 3.1. (stand-in answer, not the owner's)
