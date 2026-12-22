# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has no SDD, the Principal
> Architect decided how the product is built inside and recorded those choices without asking you. A
> choice reaches you here only when it sets the product's shape or carries a cost, a risk or a limit
> you would feel. A decision none of those inputs states is written into the decisions document,
> `architecture_decisions.md`. Where the product has an SDD, every such decision is a choice to
> confirm here.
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

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-41 ranks an instance's own `core/` above the core its `CORE=` line names, the reverse of KensaiApp's own order, so ADR-0003's promise that an instance's work runs on the core a terminal in it would use cannot hold for an instance that has both
- **Raised by:** Product Owner — 2026-12-08
- **Which record:** NFDR § 8, QC-41; and `adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, its Decision, its platform facts and its Consequences
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** QC-41's verification. Its order tests (`cargo test -p ka-desk-core`, the core-finding tests of the order; `cargo test -p ka-desk-app`, the `instance_core` tests over fixture instances) must say which core ka-desk uses for an instance that holds a `core/` folder and whose `.env` also names another usable core, and the records give two answers. Which answer holds decides which core's journey server ka-desk starts for that instance (ADR-0003; QC-39).
- **Where it shows:** four statements that cannot all hold for that instance.
  - `nfdr.md` QC-41 (lines 456–458): "The domain takes an instance's core in this order, and the first that is there is used: the `core/` folder the instance holds; else the folder its `.env` names on the `CORE=` line; else the core folder the owner chose for it".
  - ADR-0003, Decision (line 24): ka-desk finds each instance's core "by the order `nfdr.md` QC-41 states", the same order.
  - ADR-0003, platform facts (lines 37–38): KensaiApp reads "the first line whose key is `CORE`, its value trimmed of spaces and quotes, a relative value resolved from the instance root, and `core/` when there is no such line". So KensaiApp takes the `CORE=` line first, and `core/` only when there is no such line. The host's `.claude/hooks/resolve_core.py` does this: `_resolve` takes the value of `_read_core_from_env` and falls back to `core/` only when it finds none.
  - ADR-0003, Consequences (lines 63–64): "A move for an instance runs on the core that instance reads, as it would from a terminal in that instance."

  For an instance that holds a `core/` folder and whose `.env` names a different usable core on its `CORE=` line, QC-41 has ka-desk use `core/`, while a terminal in that instance uses the core the line names. The consequence then fails. `fdr.md` R-79 does not decide the case: it defines a host's core as the one it holds and a satellite's core as the one its `CORE=` line names, and such an instance is both. QC-41's own reason for reading the line as KensaiApp reads it, in RN-12 ("two readings of one line would disagree the first time a satellite quotes its value or comments a line out"), reaches the order too: KensaiApp and ka-desk read the same line the same way, then rank it differently.
- **If a document has to be written:** none. One of the records changes. Either QC-41's order follows KensaiApp's (the `CORE=` line, then `core/`, then the core folder the owner chose), or QC-41 and ADR-0003's consequence say that ka-desk departs from a terminal for an instance that has both, and why.
- **Answer:** Follow KensaiApp's order. QC-41 becomes: when the instance's `.env` has a `CORE=` line with a value, that line decides the core; else the `core/` folder the instance holds; else the core folder the owner chose (QC-29). A found folder is still used only when it holds QC-21's two entries. A `CORE=` line that names an unusable folder means the instance's core is not found (SRS DR-9), so ka-desk uses the chosen folder or asks (R-81, R-94). It does not fall back to `core/`, because a terminal in that instance would not use `core/` either. An empty value counts as no line, as KensaiApp reads it. ADR-0003's consequence then holds as written. QC-41's fixtures gain three instances: one holding `core/` whose line names another usable core (the named core is used), one holding `core/` whose line names a core that is gone (not found, not `core/`), and one whose `CORE=` value is empty (`core/`). ADR-0003 is Accepted and its Decision states the old order in its own words, so it is not edited: the corrected order goes in a new record that supersedes ADR-0003, which stays, marked. Checked at the source on 2026-12-08: KensaiApp's `.claude/hooks/resolve_core.py`, `_resolve`, takes the line's value and uses `core/` only when there is none. Reasoning: `trail/architecture/self_answer-4.md` (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.
