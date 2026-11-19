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

### 3.1 The `.behave/` browser build is past two Critical Chrome sets, and no Playwright release fixes both: which QC-40 path does the owner take, by 2026-12-11?
- **Raised by:** PM — 2026-11-19
- **Which record:** `nfdr.md` § 2 QC-40, and a new Review Note
- **Tracked by:** `tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin`
- **What it blocks:** the obligation QC-40 places on the browser build that `.behave/`'s
  browser-driving library installs. `.behave/pyproject.toml` line 8 pins `playwright==1.65.1`, which
  installs Chromium 158.0.8127.18. Read from the vendors' feeds on 2026-11-19
  (`system/projects/tracker18/docs/2026-11-19_behave-browser-build.md`), Chrome's Stable posts of
  2026-11-11 (branch 157) and 2026-11-17 (158.0.8127.36) each carry a Critical set that no line says
  reaches 158.0.8127.18, and the only newer release, `playwright` 1.65.2, installs Chromium
  159.0.8154.6, which no Stable line names as carrying either set. A fix cannot move the pin today.
- **Where it shows:** QC-40 carries tracker17's 30-day window for a Critical advisory and its
  dated-exception path (tracker17 `nfdr.md`, QC-40: "where none comes within the window, the
  dependency is replaced or removed, or the owner records a dated exception with its reason in a
  Review Note here"). The 2026-11-11 set reaches 30 days on 2026-12-11, and the 2026-11-17 set on
  2026-12-17. No Review Note records an answer: the last is RN-18.
- **If a document has to be written:** none. The answer is a Review Note in `nfdr.md`, written by
  `product-architecture` when it folds this item. The three answers QC-40 allows are: (a) record a
  dated exception for Chromium 158.0.8127.18, with its reason and how long it holds; (b) replace or
  remove the browser-driving library in `.behave/`; (c) neither yet — the pin moves as soon as a
  Playwright release carries both sets, read again from the feeds before 2026-12-11, and the
  exception is asked again if none has by then. The exception is the owner's alone; this item drafts
  no choice.
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds it on its next run like any other item here.
