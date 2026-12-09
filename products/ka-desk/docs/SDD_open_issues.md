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

### 5.1 S-1's *Reached when* asks for the running step's place in the chain, which none of the three readings gives
- **Raised by:** PM — 2026-12-09
- **Seat:** cto
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** S-1 `look-and-read` cannot be reached as written. Its *Reached when* says the
  view is "drawn from the server's three readings and nothing else" and, in the same clause list,
  that "What is running now names the running step and its place in the chain, with no role". None
  of the three readings gives a chain or a position. `read_change_step` returns "one per step the
  walk waits on", each with a name and a run and nothing else (the shared core's
  `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, the tool's description, lines 389–397), and
  `read_journey` and `read_walk_states` give no step at all. FDR R-21 and R-68 say a part the server
  does not give keeps its place and says it cannot be shown yet. The product already follows them
  and shows "Its place in the chain can't be shown yet." under each step
  (`crates/ka-desk-core/src/domain/words.rs` line 209). FDR R-105 and SRS FR-25 still ask for every
  step of the chain in order, so the place is wanted in the end. What is unsettled is whether S-1
  requires it now.
- **Where it shows:** `SDD.md` § 6 S-1, *Reached when* (line 326): "What is running now names the
  running step and its place in the chain, with no role."
- **If a document has to be written:** None. The SDD's owner decides between two readings. One:
  S-1 asks only that the step's place says it cannot be shown yet until the journey server gives a
  chain, as R-21 and R-68 require. Two: S-1 keeps the place in the chain, and the journey server's
  missing chain becomes a gate in § 7, outside this product, that S-1 waits on.
- **Answer:** No gates. The first reading: S-1 asks only that the running step's place in the
  chain says it cannot be shown yet until the journey server gives a chain, as R-21 and R-68
  require. S-1 waits on nothing outside the product, and § 7 gains no gate for it. (owner's answer)
