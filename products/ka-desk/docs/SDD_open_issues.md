# SDD open issues — ka-desk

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
> **An item may name the seat that answers it.** Any item in any section carries an optional
> `- **Seat:** <seat>` field beside its other fields. Its value is the name of the agent whose posture
> answers the item — `cto`, `cpo` or `cdo`. An item with no usable value, whether the field is absent,
> empty or still the `<seat>` placeholder, is answered in the seat of the skill that produced this file.
> The field names the *answering* seat. It is not the seat that raised the item (`Raised by:` /
> `Held by:`), and it is not the document an answer belongs to.
>
> **An item in §§ 1–3 names the seat that raised it.** An item the CPO raised is a product call and
> an item the CTO raised is a technical one, and the answer that settles one does not settle the
> other. **§ 4 names two seats and no raiser** — a
> disagreement is not something one seat asked, it is two positions held by different seats, and the
> answer that settles it picks between them.
>
> **§ 5 names a raiser from outside the SDD's lanes entirely.** §§ 1–4 are all the SDD's own three
> lane seats; § 5 is a seat that never held a lane in it, reading it long after it settled and
> finding something only the SDD can fix. Its `Raised by:` therefore takes a wider set than §§ 1–3's,
> which stay fixed to the three lane seats on purpose.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

None.

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 No part in § 3 owns the values the core's ports carry, or the core's error type
- **Raised by:** PM — 2026-12-23
- **Seat:** cto
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Placing code in `crates/ka-desk-core` that is neither a domain rule nor a port trait. Since NFDR version 14, QC-5 keeps `ports` from importing anything of `domain`, so the values a port carries now live under `ports/`: the failure and warning values, the log port, the readings and the settings records (`products/ka-desk/crates/ka-desk-core/src/ports/failure.rs`, `warning.rs`, `log.rs`, `readings.rs`, `settings.rs`). The crate's error type sits at `src/error.rs`. The parts table names no part that owns any of them, so a design that places code there has no part's *Owns* and *Must not own* to build against, and has had to invent labels ("core log boundary", "core error boundary", "core ports") that the table does not hold. I am not sure this needs a part rather than a sentence saying these files belong to no part; that call is the CTO's.
- **Where it shows:** § 3 *The parts* (`SDD.md` lines 102–116): its three `crates/ka-desk-core` rows are `project-view`, `request-state` and `instance-session`, and none names the port-carried values or the error type.
- **If a document has to be written:** None. `SDD.md` § 3 states which part owns these files, or states that they belong to no part and what governs them. `product-sdd` folds it.
- **Answer:** <the owner fills this in>

**How it closes.** `product-sdd` folds it on its next run like every other item in this file.
