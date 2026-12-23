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

### 2.1 The SDD's citations into `nfdr.md`, and its claim that they follow NFDR version 10, are stale since the NFDR moved to version 14
- **Raised by:** CTO
- **Seat:** cto

> **No `product-sdd` run wrote this item.** The stand-in's `companion-self-answer` run of 2026-12-23
> raised it, in the CTO's seat, while answering § 5.1. Reading the SDD whole, it found a fact in the
> SDD now false: the NFDR moved from version 10 to version 14 between 2026-12-10 and 2026-12-23, and
> versions 11, 12 and 13 each added entries inside § 1.2 or § 2, so every NFDR line the SDD cites after
> QC-3 moved. Its reasoning is `products/ka-desk/docs/trail/sdd/self_answer-13.md` § Raised on this
> document.

- **Drafted into the SDD:** Nothing yet; this run writes no document. The change for the fold: the Version line's "NFDR version 10" and the Inputs line's "NFDR Settled (10)" read version 14, and every `products/ka-desk/docs/nfdr.md:L…` citation is refreshed to version 14's lines, with a Review Note recording the refresh as RN-24 did for version 10.
- **Rationale:** Measured 2026-12-23 against `products/ka-desk/docs/nfdr.md` version 14: QC-3 is at line 76 (the SDD cites L68), QC-8 at line 130 (cites L113–L117), QC-9 at line 138 (cites L118–L121), QC-47 at line 149 (cites L129–L147), QC-13 at line 214 (cites L178–L191), QC-21 at line 303 (cites L265), the owner-attribution log line at line 505 (cites L465), QC-39 at line 545 (cites L496), QC-45 at line 609 (cites L560–L577), § 9 at line 638 (cites L589) and § 10 at line 699 (cites L640–L696). What each cited entry says is unchanged for this design, so no design statement moves; only the pointers do. The fold § 5.1 already owes can carry the refresh, so the cycle costs no extra run.
- **If overridden:** Nothing in the design changes either way. Left as it stands, a reader following any NFDR citation in §§ 3, 4, 6, RN-3, RN-8, RN-14, RN-23 or RN-24 lands on the wrong entry.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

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
- **Answer:** Both, each where it fits. (1) A port, and every value declared beside it, is owned by the part the seams table names as that port's owner, wherever the file sits: the reading port and the readings it carries (`crates/ka-desk-core/src/ports/journey.rs`, `ports/readings.rs`) are `project-view`'s; the settings port and the discovery ports with their values (`ports/settings.rs`, `ports/environment.rs`) are `instance-session`'s; a value one port declares and another carries, such as `SearchPath` or `Unreadable`, stays the declaring port's owner's. (2) § 3 gains one part, `desk-dispatch`, living in `crates/ka-desk-core`. It owns the one session lock and the set of ports the core works through (`src/domain/desk.rs`, `DeskPorts`), the handing of each named command and each tick to the part whose rule it is, the publication of each revisioned view, and the declaration of the native-service ports and of the log port with the values they carry (`ports/native.rs`, `ports/log.rs`, `ports/failure.rs`, `ports/warning.rs`): the catalogue of failures and warnings, each failure's stable name, and the rule that a line carries only safe identifying context, never a refusal's words, an answer's text or a value NFR-9 keeps out. It must not own any rule of `project-view`, `request-state` or `instance-session`, platform access, or a second domain model. The two seam rows whose owner reads "Core" (Core ↔ `native-services`, Core ↔ `surface-bridge`) name it; the record shapes that cross the second stay `project-view`'s. The units table does not change. (3) The crate's frame, `src/lib.rs`, `src/domain.rs`, `src/ports.rs`, `src/error.rs` with its tests, `Cargo.toml`, `crawk.toml` and `tests/architecture.rs`, belongs to the unit `crates/ka-desk-core` and to no part; the Rust packet, NFDR QC-5 and QC-47 govern it, and a design lists it under the unit's name with no part label. The stamped base error type stays empty: every failure the core meets is a port-carried value, and no variant is added to it. A new port needs its seam row before it is declared, so its owner is read from the table rather than invented. Reasoning in `products/ka-desk/docs/trail/sdd/self_answer-13.md` (stand-in answer, not the owner's)

**How it closes.** `product-sdd` folds it on its next run like every other item in this file.
