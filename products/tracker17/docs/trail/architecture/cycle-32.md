# Architecture open issues — tracker17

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

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-11-19, while it
> answered tracker18's architecture companion, item 3.1 (`products/tracker18/docs/architecture_open_issues.md`).
> That item asks the owner how tracker18 meets QC-40 for the browser build its `.behave/` pin installs.
> Reading tracker17's QC-40 for that answer, the run found tracker17 pins the same build, in both of its
> sets, with no exception in force and nothing tracking it. tracker18's answer binds nothing here,
> because the carry runs from tracker17 to tracker18 only, so this file is how the change reaches these
> records. `product-architecture` has no record of writing it. The reasoning is in
> `products/tracker18/docs/trail/architecture/self_answer-14.md`.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 tracker17's browser build is past two Critical Chrome sets, and QC-40's window for the first closes on 2026-12-11: record a dated exception, as RN-33 did
- **Lands in:** `nfdr.md` QC-40, as a new Review Note
- **Drafted into the records:** nothing yet. The draft is this item. A dated exception is the owner's
  alone (QC-40: "the owner records a dated exception with its reason in a Review Note here"), so the
  records carry none until the owner confirms. Confirming this item is that grant.
- **Rationale:** QC-40 says "Today both sets pin `playwright==1.65.1`, so that is one build, Chromium
  158.0.8127.18", and that still holds: `pyproject.toml` line 17 and `.behave/pyproject.toml` line 8 both
  pin it. Layer 5 (§ 9) and the Behave scenarios both run on that build. Chrome's Stable post of
  2026-11-11 (157.0.8103.78) lists five Critical fixes, and its post of 2026-11-17 (158.0.8127.36) lists
  six. 158.0.8127.18 is older than both. The windows close on 2026-12-11 and 2026-12-17. No exception is
  in force: QC-40's own trace says RN-33's ended on 2026-11-07. No Playwright release lets the pin move.
  The newest, 1.65.2, installs Chromium 159.0.8154.6, which is older than the first branch-159 Stable
  build, 159.0.8154.13 (Chrome's Early Stable post of 2026-11-18). All of this was read at the vendors'
  pages on 2026-11-19. tracker17's own route review of 2026-11-13 named a seed for this ("move the
  Playwright pin off the affected Chromium build by 2026-12-11"), but none was cut, and the project was
  signed off on 2026-11-16, so these records are the only place left to answer it.

  The draft is the path the owner took for this product before, for the same reason. **The dated
  exception** would say:
  - **What it covers.** Chromium 158.0.8127.18, the build `playwright==1.65.1` installs in both sets,
    against the Critical sets in Chrome's Stable posts of 2026-11-11 and 2026-11-17. Nothing else. A
    later Critical set against the same build gets its own 30 days.
  - **Why.** RN-33's reason still holds. No Playwright release lets the pin move, and the browser
    drives only tracker17's own local pages in tests, headless, on the owner's machine. QC-34's page
    policy keeps every resource those pages fetch at the tracker's address. A Critical Chromium bug
    needs hostile web content to reach it, and this browser is given none.
  - **How long it holds.** Until the pin moves to a build that carries both sets, and no later than
    2027-01-15. If neither has happened by then, QC-40 blocks every review again, as RN-33's end did.
  - **When a build carries a set.** Chrome's posts list only the fixes new in each release, so no later
    post will ever name a build as carrying an earlier set. The test is this: a build carries a set when
    its version is at or above a Chrome Stable build that Chrome published on or after that set's post,
    on the same branch or a later one. This is inferred from how Chrome ships, not stated by Chrome, and
    the Review Note says so. Today a Playwright release qualifies when its Chromium is 159.0.8154.13 or
    higher.
- **If overridden:** QC-40's other path is to replace or remove the browser-driving library. That
  changes the library SDD § 4 RT-4 pins, or removes tracker17's layer 5 and its Behave scenarios,
  for a product signed off as finished. Doing nothing leaves tracker17 late under its own rule from
  2026-12-11, in a repository that is public. tracker18's companion, item 3.1, asks the owner the same
  call for tracker18's `.behave/`, and one answer can serve both, but each product's NFDR records its
  own.
- **Confirm or override:** confirm. The owner, 2026-11-19: "record a dated exception."

## 3. Raised from downstream — an item from a seat that did not write these records

None.
