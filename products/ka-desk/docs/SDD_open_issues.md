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

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
