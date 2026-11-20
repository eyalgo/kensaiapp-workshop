# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the SRS, the SDD
> and the FDR.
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

### 3.1 The end-to-end browsers come from an image, not from the machine's own installs
- **Raised by:** the owner — 2026-11-20
- **Which record:** ADR-0005 (its Decision, its Alternatives ruled out and its Consequences), and every
  NFDR entry and § 9 bullet that rests on the machine's installed browsers, their driver cache and
  `tests/e2e/fetch_drivers.py`
- **Tracked by:** the active seed `2026-11-17_run-the-suite-in-four-browsers-offline`, whose walk is
  stopped at the owner's act ADR-0005 makes: installing Edge and Firefox on the Mac
- **What it blocks:** the four-browser harness station. ADR-0005 makes whoever runs the end-to-end
  suite install Chrome, Edge and Firefox on their own machine and fetch three drivers. The owner's
  words: "a stranger should not be forced to install browsers."
- **Where it shows:** ADR-0005 § Decision, "drives the machine's own installed release of each of the
  four browsers"; § Consequences, "Harder: the owner installs four browsers, Edge among them on a
  Mac". § Alternatives ruled out names no image among the six it weighed.
- **If a document has to be written:** none. The change is to ADR-0005 and the records under it. If
  Edge is dropped, the PRD's browser list (`docs/prd.md`, § UX Notes, *Where people use it*) and the
  SRS requirement behind it narrow too, raised on their own companions.
- **Answer:** the owner, 2026-11-20: "raise it as my ruling. If edge is too complicated to set-up,
  then we won't use it." The ruling:
  1. Chrome, Edge and Firefox for the end-to-end layer come from a container image that carries the
     released browsers and their drivers. Nobody who runs the suite installs a browser for it.
  2. Safari stays the Mac's own Safari. It ships with macOS, so nothing is installed, and no image
     can carry it.
  3. Edge is kept only if its image sets up without trouble on the machines the suite runs on,
     Apple-silicon Macs included, where Microsoft publishes no arm64 Linux Edge. If it doesn't, Edge
     is dropped from the suite and from the supported browsers. Whether it does is this record's
     call to measure and state.
