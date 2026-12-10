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

### 2.1 The SDD's citations into `nfdr.md`, and its claim that they follow NFDR version 9, are stale since the NFDR moved to version 10
- **Raised by:** CTO
- **Seat:** cto

> **No `product-sdd` run wrote this item.** The stand-in's `companion-self-answer` run of 2026-12-10
> raised it, in the CTO's seat, while answering § 5.1. Reading the SDD whole, it found a fact in the
> SDD now false: the NFDR moved from version 9 to version 10 on 2026-12-10, inserting QC-47 at lines
> 129–145, and every NFDR line the SDD cites after that point moved. Its reasoning is
> `products/ka-desk/docs/trail/sdd/self_answer-12.md` § Raised on this document.

- **Drafted into the SDD:** Nothing yet; this run writes no document. The change for the fold: the Version line's "NFDR version 9" and the Inputs line's "NFDR Settled (9)" read version 10, and every `products/ka-desk/docs/nfdr.md:L…` citation is refreshed to version 10's lines, with a Review Note recording the refresh as RN-22 did for version 9.
- **Rationale:** Measured 2026-12-10 against `products/ka-desk/docs/nfdr.md` version 10: QC-3 is at line 68 (the SDD cites L66), QC-21 at line 265 (cites L241), QC-39 at line 496 (cites L472), QC-45 at line 560 (cites L536–L553), § 9 at line 589 (cites L565–L617), the launcher-attribution log entry at line 800 (cites L442). What each cited entry says is unchanged, so no design statement moves; only the pointers do.
- **If overridden:** Nothing in the design changes either way. Left as it stands, a reader following any NFDR citation in §§ 3, 4, 6, RN-3, RN-8, RN-14 or RN-22 lands on the wrong entry.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 § 3 gives `motion-controller` the "CSS scene", but the scene's static drawing now sits with `view-renderer`
- **Raised by:** PM — 2026-12-10
- **Seat:** cto
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked. A reader placing new scene code by § 3 is sent to the wrong
  part. The `motion-controller` row owns "CSS scene" and must not hold "Journey state", but the scene
  is drawn from the view's scene record, whose stones, gate and posts stand for journey facts. NFDR
  QC-9 forbids `web/src/motion/` the bridge's types that record needs, so `motion-controller` cannot
  draw it. The product now draws the static scene in `view-renderer`: `web/src/view/scene.ts` builds
  it from the record, and `web/src/style.css` gives it its look. Nothing in it moves yet.
- **Where it shows:** `SDD.md` § 3, *The parts*, the `motion-controller` row (line 116), "CSS scene,
  state transitions and pause/reduced-motion cancellation", and the `view-renderer` row (line 115),
  "Keyed DOM updates, semantic controls, layers, focus and screen-reader announcements".
- **If a document has to be written:** None. The SDD's owner decides which part owns the scene. One
  reading: `motion-controller` owns "the scene's effects, state transitions and pause/reduced-motion
  cancellation", and `view-renderer` owns "keyed DOM updates, the static scene drawn from the view's
  scene record, semantic controls, layers, focus and screen-reader announcements".
- **Answer:** `view-renderer` owns the static scene, and `motion-controller` owns the scene's motion. The reading proposed above is taken, with three additions. The `motion-controller` row reads "the scene's effects, its turn toward the pointer, state transitions and pause/reduced-motion cancellation", and its *Must not own* keeps "Journey state". The `view-renderer` row reads "keyed DOM updates, the static scene drawn from the view's scene record, semantic controls, layers, focus and screen-reader announcements", and its *Must not own* gains "starting an animation". NFDR QC-9 lets `web/src/motion/` import nothing of the product but the logger, so that part cannot read the scene record. NFDR QC-8 lets `web/src/view/` import the bridge's types, so that part can. Every animation starts in `web/src/motion/` (NFDR QC-13; ADR-0006), so the renderer draws and never animates. The static scene must stay on screen with every animation stopped (UXD UX-I16; SRS FR-58), which is a second reason it cannot sit in the part that pause switches off. The seam row `view-renderer` ↔ `motion-controller` needs no change: the scene's objects are items with stable keys, and what motion needs of their state crosses as marks the renderer puts on the elements, never as the record. The reasoning is `products/ka-desk/docs/trail/sdd/self_answer-12.md` § Items worked. (stand-in answer, not the owner's)
