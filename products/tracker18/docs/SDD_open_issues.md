# SDD open issues — tracker18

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

### 2.1 § 1's browser bullet says the SRS still names four browsers and the PRD narrows on its companion, and neither is so now
- **Raised by:** CTO — a `companion-self-answer` run, 2026-11-20
- **Seat:** cpo
- **Drafted into the SDD:** § 1's browser bullet, at SDD version 5, now reads: "Every automated check
  passes in the current release of Chrome, Firefox and Safari, with Safari where the machine is a Mac
  (PRD § Success Metrics, the supported-browsers paragraph; SRS NFR-11, NFR-13, NFR-16). The PRD at
  version 4 and the SRS at version 4 name those three, and Edge is in neither (PRD § Out of Scope,
  Edge; SRS RN-22)." Its two earlier sentences are gone: the one that said SRS NFR-11, NFR-13 and
  NFR-16 still name four and the line reads the set as the owner's ruling narrowed it, and the one
  that said the PRD's own line narrows on its companion § 4.1. The bullet carries the marker
  *(awaiting the CPO: `products/tracker18/docs/SDD_open_issues.md` § 2.1; why, RN-26)* until this
  item is answered. The `product-sdd` run of 2026-11-20 that folded item 5.1 wrote the draft; SDD
  RN-26 records it.
- **Rationale:** The bullet was true on 2026-11-20 when SDD version 4 was written, and was false by
  the time this item was raised the same day. The SRS at version 4 names three browsers in NFR-13 and
  counts them in NFR-11 and NFR-16 (SRS RN-22). The PRD at version 4 says the same (PRD § UX Notes,
  "Where people use it"; § Out of Scope, "Edge"). Their companions are folded and gone:
  `ls products/tracker18/docs/*_open_issues.md`, read 2026-11-20, lists only `fdr_open_issues.md`
  and this file, so the path the old bullet pointed a reader at does not exist. § 1 is the CPO's part
  by SDD § *Who decides what*, so the item carries that seat, though the owner's ruling and PRD
  version 4 have already made the call and the change is a citation catching up. SDD RN-23's dated
  record of how the inputs stood is history and stays.
- **If overridden:** § 1's bullet is rewritten to what the override says. Nothing in SDD § 2 to § 12
  depends on the bullet's wording.
- **Confirm or override:** confirm. The redrafted bullet stands as written. Each thing it cites was read
  on 2026-11-20 and says what the bullet says it says. PRD § Success Metrics, the supported-browsers
  paragraph, has every automated check pass in each of the three supported browsers at the release
  current on the day. PRD § UX Notes, *Where people use it*, names Chrome, Firefox and Safari, with
  Safari where the machine is a Mac. PRD § Out of Scope carries an *Edge* entry. SRS NFR-13 names the
  same three with the same Mac clause, and NFR-11 and NFR-16 count the browsers NFR-13 names. SRS
  RN-22 records the narrowing and says Edge is not among them. `ls products/tracker18/docs/*_open_issues.md`
  lists `fdr_open_issues.md` and this file only, so the pointer the old bullet carried led nowhere.
  The lead words "in three browsers" stand, with the Mac clause beside them, as the PRD's own version
  line puts it. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-5.md` § 2.1.

### 2.2 § 11 R-5 and RN-12 still count four browser legs, and the design has three
- **Raised by:** CPO — a `companion-self-answer` run, 2026-11-20
- **Seat:** cto
- **Drafted into the SDD:** nothing yet; this run may not edit the SDD. The draft the fold writes: § 11
  R-5's *shows up as* clause reads "the Safari leg failing where the other two pass", and RN-12's last
  sentence reads "standard in all three browsers", or says in its own words that its count is the
  record of version 1, as RN-4 says of its own.
- **Rationale:** Version 4 narrowed the browsers to three (RN-23), and version 5 caught § 1 up (RN-26).
  Two counts did not move. `SDD.md` line 1354, § 11 R-5, says "the Safari leg failing where the other
  three pass"; with Chrome, Firefox and Safari there are two other legs. `SDD.md` line 1571, RN-12,
  says the font check and the outbound check are "standard in all four browsers". Both read
  2026-11-20. RN-4 and RN-21 carry the old count too, and each says it is the record of an earlier
  version, so they stand; RN-12 says no such thing, and R-5 is a live risk. § 11 and the review notes
  are the CTO's by § *Who decides what*, so the item carries that seat. The change is a count catching
  up, and no design moves.
- **If overridden:** R-5 keeps naming a fourth leg a reader cannot find, and RN-12 keeps a count the
  rest of the document contradicts. Nothing else in the document depends on either sentence.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

> **No producing run wrote this item.** A `companion-self-answer` run raised it on 2026-11-20 while
> answering item 2.1 in the CPO's seat, having read the SDD whole: two browser counts in the CTO's
> parts, § 11 R-5 and RN-12, still say four where the design has had three since version 4. The SDD
> itself was not edited.

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
