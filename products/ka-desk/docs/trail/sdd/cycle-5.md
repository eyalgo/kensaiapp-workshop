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

Companion to `SDD.md` version 6, written by the `product-sdd` run of 2026-12-08. That run folded the
owner's re-cut: `look-and-read` first, installation and CI second, then `pick-and-see` and the other
expansions, each on its own server contracts. The answered companion that carried the re-cut is
preserved whole in `docs/trail/sdd/cycle-4.md`. The one item below is an experience the re-cut needs
and the settled UXD does not yet state.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

### 2.1 Let the owner name the project in a labelled field while the server cannot list projects

- **Raised by:** CTO
- **Seat:** cdo
- **Drafted into the SDD:** § 6 `look-and-read`, *Reached when*, and RN-16. The journey server cannot list an instance's projects, and the owner's answer has the owner name the project (`docs/trail/sdd/cycle-4.md:L76-L82`). The SDD drafts a labelled text field, "Project name", under the instance in the project list, in the place where UX-S9 says the projects cannot be listed yet. Its text is the project of every reading. A name the server cannot read shows the server's answer in its words and keeps the typed name. The opened project is kept as the one open last, so ka-desk reopens on it (SRS DR-2). The field leaves when the listing contract lands, in `switch-and-continue`.
- **Rationale:** The settled UXD gives no way to open a project when the server cannot list them: UX-F5's failure path and UX-S9 only say so under the instance. Without a way to name the project, `look-and-read` cannot show one. The draft keeps SRS FR-54's shape: the gated list is not offered and the rest works. It adds no journey rule, because ka-desk reads no folder to find projects, which the owner ruled out in the same answer. The sources are SRS FR-11, FR-12 and FR-54, and UXD UX-F5 and UX-S9.
- **If overridden:** The setup half of `look-and-read`'s *Reached when* changes, and with it the first-use flow `install-and-use` repeats from the icon. TO-7 and RN-16 change. The SDD's reading boundary, the three readings it shows and the order in § 7 do not move. Whichever form is chosen, the UXD's project-list states (UX-F5, UX-S9) need a matching entry, which is the CDO's through `product-uxd`; this SDD cannot write it.
- **Confirm or override:** confirm — with these additions: the control that opens the typed name is offered only once the field holds text, and is withdrawn with the reason while the server cannot be reached, the text kept; at first use the chosen folder joins the list before the server has said whether it is an instance, and the server's answer to the first reading is its word on the folder, shown under it in the server's words, a folder it says is not an instance staying listed with "Remove from the list"; focus is in the field when the list opens with no project open for that instance, Enter opens and Escape closes the list; the field gives way to the server's list for an instance as soon as that server lists its projects, with no new installer, and removing its code is the CTO's, in `switch-and-continue` as TO-7 says. The matching UXD entry is carried on `products/ka-desk/docs/UXD_open_issues.md` § 2.1 (commit 75b0d6e2), and the reasoning is `products/ka-desk/docs/trail/sdd/self_answer-8.md` (stand-in answer, not the owner's)

### 2.2 Say that the first reading cannot tell a wrong project name from a folder that is not an instance

> **No `product-sdd` run wrote this item.** The `companion-self-answer` run of 2026-12-08 on the
> UXD's companion raised it, in the CDO's seat, while answering `UXD_open_issues.md` § 2.1, the
> matching experience for the field where the owner names the project. Answering that item meant
> re-reading the journey server's source, and it showed that the server never says whether a folder
> is an instance. That is what prompted this item. Its slot is the next answer round's; this run
> decided nothing here.

- **Raised by:** CDO
- **Seat:** cto
- **Drafted into the SDD:** Nothing yet — the run that raised this writes no document. Proposed for
  `product-sdd` to write on its fold, in § 6 `look-and-read` *Rests on* and *Reached when*, RN-16
  and TO-7. Today's journey server does not judge whether a folder is an instance. A reading that
  names a folder that is not an instance, and a reading that names a wrong project in a real
  instance, are refused with the same answer: no journey folder for that project under that folder.
  So in `look-and-read` ka-desk shows that refusal under the instance, in the server's words, and
  keeps the typed name. It does not mark the instance missing on that refusal, and it does not read
  the refusal as "has no journey yet" (UX-S1). The instance can still be removed from the list. Whether
  a folder is an instance becomes the server's word only when the instance-validation contract
  exists, which the SDD's Open Questions already check before `switch-and-continue`.
- **Rationale:** The SDD's *Rests on* for `look-and-read` reads: "Whether a folder serves as an
  instance is taken from the server's answer to its first reading, in the server's words"
  (`products/ka-desk/docs/SDD.md:L325`). The server's own source, read 2026-12-08, does not give
  that answer. A call that names `instance_root` is checked only for being an absolute path. The
  instance-root test (a folder holding `AGENTS.md` and `system/projects/`) is applied only when the
  call leaves `instance_root` out. `read_journey` on a folder with no
  `system/projects/<project>/journey/` is refused with "No journey folder for project '<project>'
  under '<instance_root>'", whichever of the two is wrong. `read_walk_states` says it "does not need
  the project's folder to exist" (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L84-L91,
  L466-L473, L520-L524, L1621-L1653`). A delivery Architect reading the sentence as it stands would
  mark a folder missing on a refused reading. That would show "Missing" for a typo, which FR-10's
  missing state does not mean. SRS FR-9 still holds: ka-desk does not judge the folder from its
  files. It only stops claiming that the server judged it. The matching experience is
  `UXD_open_issues.md` § 2.1, confirmed with this addition by the same run
  (`products/ka-desk/docs/trail/uxd/self_answer-7.md`).
- **If overridden:** The sentence stays, and the UXD's entry for the field has to say what "the
  server's word on the folder" looks like when the server gives none. The reading boundary, the
  three readings and § 7's order do not move.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
