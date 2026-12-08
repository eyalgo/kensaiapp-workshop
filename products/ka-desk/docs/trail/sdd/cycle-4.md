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

> **No `product-sdd` run wrote this file.** An interactive session wrote it on 2026-12-08, at the
> owner's word, after the PM's `seed-pick` refused `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result`.
> The seed's entry gate (SDD § 6 S-1, *Rests on*, and the Open Questions) needs server contracts the
> journey server does not offer yet, so the first slice cannot start. The owner re-ordered the cut in
> answer. The one item below carries that answer, already filled in.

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

### 5.1 The first slice cannot start, because its entry gate waits on server work outside ka-desk
- **Raised by:** the owner — 2026-12-08
- **Seat:** cpo
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result`
- **What it blocks:** S-1 `pick-and-see`, and with it S-2 `install-and-use`, which installs S-1's
  workflow. The PM's `seed-pick` refused the S-1 seed on 2026-12-08 because its entry gate is not met.
  The gate needs instance validation, project enumeration, a role-attributed pick offer, admission
  and request/run reconciliation. The journey server offers none of these today. The workshop's
  finding `docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md` lists
  them as the development instance's work (items 7, 8, 10 and 12).
- **Where it shows:** § 6 S-1 *Rests on*; § 7, which puts S-1 first and S-2 second; the Open
  Questions on server schemas and duplicate admission.
- **If a document has to be written:** none. The SDD's § 6, § 7 and § 8 are re-cut.
- **Answer:** Re-cut the order. (owner's answer)
  1. **First, a new slice: the look, with one real reading.** The window in the approved look
     (scene, depth, motion, pause and reduced motion, as the UXD, DESIGN and CONTENT settle them)
     shows one real project's journey, read live from the readings the journey server already
     gives: the picked seed, its stations, the trail, and where each walk stands. It is read-only:
     no control that asks for a move. The server cannot list an instance's projects yet, so the
     owner names the project, and the slice must not work the list out from folders. What it shows
     comes only from the server's readings.
  2. **Second, CI and installation**, as S-2 `install-and-use` is now, installing and checking the
     first slice in place of S-1.
  3. **Then `pick-and-see` and the other expansions**, each entering when its own server contracts
     exist. Their entry gates are unchanged.

  Naming the new slice, its reached-when, its machine bar and its trace-back are the CTO's, within
  this answer.
