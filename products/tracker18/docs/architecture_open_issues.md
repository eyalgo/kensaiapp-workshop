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

> **No producing run wrote this file.** The PM opened it on 2026-11-18, from
> `architecture_open_issues_template.md`, to raise item 3.1 below. The NFDR was Settled with no
> companion, and a settled record has no other way to reach `product-architecture`. Sections 1 and 2
> are empty because no authoring run raised anything.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 The NFDR names no dependency audit, so QC-40's advisory window has no command that checks it
- **Raised by:** PM — 2026-11-18
- **Which record:** `nfdr.md` § 2 QC-40, and § 10, the verification map
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** the obligation nothing runs. QC-40 holds every package in both lock files to
  tracker17's 30-day window for a critical advisory (`nfdr.md` L304-317), and is verified only by review
  at `development-design`. § 10 holds no row that names an audit or an advisory feed. tracker17's NFDR,
  carried by ADR-0001, says "no audit command exists for this product: the Python packet names none".
  A security review of the product therefore skips its dependency audit, as the review of the carried
  code did on 2026-11-18. It ran `osv-scanner` in its place on that run only, over `uv.lock` and
  `.behave/uv.lock`, and found nothing, but that is not an audit the NFDR owes.
- **Where it shows:** `nfdr.md` § 10 has no audit row. QC-40's *verified by* line names review only,
  and QC-40 itself ends "No command can measure a window" (`nfdr.md` L316).
- **If a document has to be written:** none. What is owed is a decision in the NFDR: name an audit
  command and its § 10 row (for example `osv-scanner` over both lock files), or state that QC-40 is
  held by review alone and why.
- **Answer:** Name an audit. QC-40 is verified by `uv audit --locked`, typed from the product root, and, where `.behave/` is present, `uv audit --locked --project .behave`, each over the whole set its lock file fixes. § 10 gains one QC-40 row: "advisories against both lock files", those two commands, runs over the tree, gated at `development-security` on every change. It is not gated at the suite: it needs the network, which the network-off run of SRS AC-2 and QC-76 keep out of the suite, and its reading moves with the advisory database when the tree has not. QC-40 leaves § 10's closing list of review gates. The window, the exception path and both review moments stand, and QC-40's text says that an audit command now exists, in place of the carried "no audit command exists for this product". The reasoning, the measurement and the cases this does not cover are in `products/tracker18/docs/trail/architecture/self_answer-5.md` § 3.1.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
