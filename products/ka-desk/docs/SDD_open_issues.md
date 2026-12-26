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

### 5.1 S-1 does not say which part shows the change in flight and its steps, and the UXD puts them where the product does not
- **Raised by:** PM — 2026-12-26
- **Seat:** cto
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked. S-1's *Reached when* can be met as it is worded. What is left open is whether S-1 also owes the move of the change in flight and its step lines into *Where the project stands*, which its traces ask for and its *Reached when* does not.
- **Where it shows:** S-1 (`look-and-read`), *Reached when*: "What is running now names the running step, with no role" and "Where the project stands shows the open station and the seed being worked with its stations" (`SDD.md` line 329). S-1's *Traces to* lists UXD UX-F2 and UX-S1–UX-S7 (`SDD.md` line 331). UXD UX-F2 step 3 says "The open station's part shows the change in flight by name, and every step of its chain in order" (`UXD.md` line 172), and UX-S5 puts "the station with its change in flight" in Part 3 (`UXD.md` line 416). The product draws the change in flight and its step lines, the finished steps' `done` word included, in *Running now*, Part 2 (`crates/ka-desk-core/src/domain/project_screen/running.rs` lines 95–110), and Part 3 shows the open station without them. While no reading gives the chain (RN-21), the steps shown are only those the walk waits on and those ka-desk kept, never the whole chain UX-F2 step 3 names. So the question has two halves: whether S-1 owes the change in flight in Part 3 at all, and, if it does, whether the partial step list goes with it or stays in Part 2 until the chain can be read.
- **If a document has to be written:** None. The answer settles S-1's *Reached when*, or records that UX-F2 step 3 and UX-S5 are met by a later slice once the chain can be read.
- **Answer:** The owner, 2026-12-26: "leave as is for now." The question put to the owner was whether to leave the
  change in flight and its steps in *Running now* and move them in a later stage, once the full list of steps can be
  read. So S-1 does not owe the move, and its *Reached when* stands as worded.
