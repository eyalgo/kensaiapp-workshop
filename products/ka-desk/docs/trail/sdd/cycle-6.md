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

Companion to `SDD.md` version 7, written by the `product-sdd` run of 2026-12-08. That run folded the
stand-in's confirmation of the field where the owner names the project, given in the CDO's seat, and
retired the answered companion whole to `docs/trail/sdd/cycle-5.md`. It followed UXD version 7 for
that field. The one item below was raised by the CDO on the same day and is the CTO's to answer; this
run wrote its draft into the SDD and left its slot as it found it. Its number is kept as 2.2, because
the record that raised it names it so (`docs/trail/uxd/self_answer-7.md`).

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

### 2.2 Say that the first reading cannot tell a wrong project name from a folder that is not an instance

> **No `product-sdd` run raised this item.** The `companion-self-answer` run of 2026-12-08 on the
> UXD's companion raised it, in the CDO's seat, while answering `UXD_open_issues.md` § 2.1, the
> matching experience for the field where the owner names the project. Answering that item meant
> re-reading the journey server's source, and it showed that the server never says whether a folder
> is an instance. That is what prompted this item. The `product-sdd` run of 2026-12-08 wrote the
> draft below into SDD version 7 and decided nothing in the slot.

- **Raised by:** CDO
- **Seat:** cto
- **Drafted into the SDD:** Version 7, § 6 `look-and-read` *Rests on* and *Reached when*, § 11's row
  for a named project the server cannot read, the first Open Question, and RN-18. The *Rests on* no
  longer says that whether a folder serves as an instance is taken from the first reading. It says
  that today's server does not judge the folder, with the source lines, and that a refused first
  reading is shown under the instance in the server's words and read as neither a wrong name nor a
  folder that is not an instance. The instance is not marked missing on it, and the refusal is not
  read as "has no journey yet". The typed name is kept with focus in the field, and the instance can
  be removed from the list. SRS FR-9 still holds. Instance validation stays checked before
  `switch-and-continue`.
- **Rationale:** Version 6's *Rests on* for `look-and-read` read: "Whether a folder serves as an
  instance is taken from the server's answer to its first reading, in the server's words"
  (`products/ka-desk/docs/SDD.md`, version 6, § 6 S-1). The server's own source, read 2026-12-08,
  does not give that answer. A call that names `instance_root` is checked only for being an absolute
  path. The instance-root test (a folder holding `AGENTS.md` and `system/projects/`) is applied only
  when the call leaves `instance_root` out. `read_journey` on a folder with no
  `system/projects/<project>/journey/` is refused with "No journey folder for project '<project>'
  under '<instance_root>'", whichever of the two is wrong. `read_walk_states` says it "does not need
  the project's folder to exist" (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L84-L91,
  L466-L473, L520-L524, L1621-L1653`). A delivery Architect reading the version 6 sentence as it
  stood would mark a folder missing on a refused reading. That would show "Missing" for a typo, which
  FR-10's missing state does not mean. SRS FR-9 still holds: ka-desk does not judge the folder from
  its files. It only stops claiming that the server judged it. The matching experience is settled in
  UXD version 7 (UX-F5, UX-F6 step 8, UX-S9, UXD RN-30), confirmed with this addition by the same run
  (`products/ka-desk/docs/trail/uxd/self_answer-7.md`).
- **If overridden:** The version 6 sentence returns to *Rests on*, and the settled UXD's entry for the
  field (UX-F5, UX-S9) then disagrees with it, which only the CDO can reopen, through `product-uxd`.
  The reading boundary, the three readings and § 7's order do not move either way.
- **Confirm or override:** confirm — with this addition: the reading whose refusal is shown is `read_journey`, and its answer is the one that opens the project view on the typed name. `read_change_step` and `read_walk_states` answer for a project name that has no folder under the instance, so an answer from either of them alone never opens a project, and neither is shown as the named project's state while `read_journey` is refused. A refusal because a journey file could not be read is shown the same way, in the server's words, and is read as neither a wrong name nor a folder that is not an instance. The reasoning is `products/ka-desk/docs/trail/sdd/self_answer-9.md` (stand-in answer, not the owner's)

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
