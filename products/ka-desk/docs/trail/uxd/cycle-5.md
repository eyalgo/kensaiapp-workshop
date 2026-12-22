# UXD open issues — ka-desk

> Companion to `UXD.md`. The CDO authored the UXD non-interactively; this file holds
> what it could not settle from the inputs (the PRD, the project's finish line and its doctrine, the
> SRS when present, and any context the owner handed over) — and, when a design run has produced
> output for this product, the pointer to it. **Answer inline** — fill each **Answer** / **Confirm-or-override**
> slot — **commit this file**, then re-run `product-uxd`. It folds your answers into the UXD
> and drops the resolved items. When nothing is left open, `product-uxd` **deletes this file**:
> no file = the UXD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/uxd/` — so what you decided, and why, stays readable and citable
> for good.
>
> **A third source of items, and it is not the CDO.** § 3 holds what a seat downstream of the UXD
> found missing while working from documents the UXD fed. It is answered here and folded by the same
> run, but it was never this run's question.

> **No `product-uxd` run wrote this file.** The `companion-self-answer` run of 2026-12-08 on the
> SDD's companion opened it, in the CDO's seat, while answering `SDD_open_issues.md` § 2.1. That item
> asks the CDO to confirm a field where the owner names the project while the journey server cannot
> list an instance's projects, and its own text says the UXD's project-list states need a matching
> entry that the SDD cannot write. The UXD had no companion to carry that entry, so this file exists
> to put it in front of `product-uxd`. The one item below is that change. Its slot is the next answer
> round's; this run decided nothing here.

---

## 1. Open issues — experience questions with no answer yet

None.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

### 2.1 Let the owner name the project in a labelled field while the journey server cannot list an instance's projects
- **Drafted into the UXD:** Nothing yet — the run that raised this writes no document. Proposed for
  `product-uxd` to write on its fold, in UX-F5, UX-F6, UX-S9, UX-S10 and § 4. While the journey
  server cannot list an instance's projects, the project list shows under that instance, beside the
  line saying its projects cannot be listed yet, a labelled text field, "Project name", and a
  control that opens the named project. The control is offered only once the field holds text, and
  is withdrawn with the reason while the server cannot be reached; the text is kept. The typed name
  is the project of every reading, of the header and of the window title. A name the server cannot
  read shows the server's answer under the instance, in the server's words, and keeps the typed
  name. On first use, a chosen folder joins the list before the server has said whether it is an
  instance, because the server can only say so in answer to a reading; the field is where the owner
  names the first project, and the server's answer to that first reading is its word on the folder,
  shown under it in the server's words. A folder the server says is not an instance stays listed,
  marked in those words, with "Remove from the list" (UX-I15), as UX-S9's missing state already
  does. When the list opens with no project open for the instance in focus, focus is in the field;
  Enter opens; Escape closes the list, as UX-F5 says. The project open now stays named under its
  instance, marked in words (UX-S9), and the field is empty, for the next name. The field keeps its
  place only while that instance's server cannot list its projects; when it can, the field gives
  way to the list with no new installer (UX-I10; SRS AC-18). ka-desk never works a project list out
  from folders.
- **Rationale:** The SDD's first slice, `look-and-read`, opens one named project while the server
  cannot list projects, and the owner ruled on 2026-12-08 that the owner names it and that no list
  is derived from folders (`products/ka-desk/docs/trail/sdd/cycle-4.md:L76-L82`). The settled UXD
  gives no way to open a project in that case: UX-F5's failure path and UX-S9's error column only
  say the projects cannot be listed yet, and UX-F6 step 7 waits on the server to say whether a
  folder is an instance, which the server cannot say until a reading is asked for (SDD § 6 S-1
  *Rests on*). The SDD drafted the field and asked the CDO to confirm it (`SDD_open_issues.md`
  § 2.1; SDD RN-16, TO-7). The stand-in confirmed it in that document's round, with the additions
  above (`products/ka-desk/docs/trail/sdd/self_answer-8.md`), and the SDD itself says the UXD needs
  a matching entry it cannot write. The field reuses the field contract DESIGN.md already holds for
  the answer, reason and find fields (`products/ka-desk/docs/DESIGN.md:L458-L462`). Sources: PRD
  § Core Features *Project switcher* and § Gates & External Dependencies; SRS FR-11, FR-12, FR-54,
  DR-2, AC-18; UXD UX-F5, UX-F6, UX-S9, UX-S10, UX-I9, UX-I10, UX-I15, UX-A4, UX-A10.
- **If overridden:** The SDD's § 6 `look-and-read` *Reached when* and RN-16 take the other form
  through the SDD's own companion, and `install-and-use`'s first-use path follows. UX-F5, UX-F6,
  UX-S9 and UX-S10 still need an entry for the case, whatever its form, because the first slice
  cannot open a project without one. The scene, the five parts and the reading rules do not move.
- **Confirm or override:** confirm — with these additions and one correction. Today's journey server never says whether a folder is an instance: it refuses a folder that is not one and a wrong project name in a real instance with the same answer, that there is no journey folder for that project under that folder. So the refusal of a reading is shown under the instance in the server's words, with the typed name kept. The instance is not marked "Missing" on that refusal, and the refusal is not read as "<project> has no journey yet". "Remove from the list" is offered on an instance added this way, so a wrong folder chosen at first use can be taken off (UX-I15; SRS FR-10). UX-F6 step 7's order, the server's word on the folder before the project list opens, returns once the server can judge an instance, just as the field gives way once the server can list projects. A second name sent while a reading is in flight replaces the first, and an answer to the earlier name never opens over it. The field is empty when the list opens, with no name pre-filled. The SDD's matching sentence is raised on `products/ka-desk/docs/SDD_open_issues.md` § 2.2 (commit 07f985c9), and the reasoning is `products/ka-desk/docs/trail/uxd/self_answer-7.md` (stand-in answer, not the owner's)

### 2.2 Offer "Remove from the list" on every listed instance, as SRS FR-10 requires

> **No `product-uxd` run wrote this item.** The `companion-self-answer` run of 2026-12-08 on this
> companion raised it, in the CDO's seat, while answering § 2.1. Answering § 2.1 needed a way to take
> a wrongly chosen folder off the list, and reading the UXD whole for that showed it offers "Remove
> from the list" only on an instance marked missing. The SRS requires removal of any instance. This
> item is that change; its slot is the next answer round's.

- **Drafted into the UXD:** Nothing yet — the run that raised this writes no document. Proposed for
  `product-uxd` to write on its fold, in UX-F5's decision points and UX-S9's success column. Every
  instance on the project list offers "Remove from the list", not only one marked "Missing". It asks
  first and touches no folder, as UX-I15 already says. Removing the instance of the project open now
  closes that project, and the body becomes the project list, or the first-use screen when no
  instance is left (§ 4). The missing state keeps its own "Remove from the list", as UX-S9's error
  column says now.
- **Rationale:** SRS FR-10 reads: "The owner must be able to remove any instance, and removing it
  changes nothing in its folder" (`products/ka-desk/docs/SRS.md:L100`). The UXD offers the control
  only on a missing instance: UX-F5's decision point is "the instance is marked missing, so its
  projects are not listed and it offers 'Remove from the list'", and UX-S9's success column lists
  each instance with "Add an instance…" and no removal (`products/ka-desk/docs/UXD.md:L254-L255,
  L369`). So two settled documents disagree, and an owner with an instance they no longer want has no
  way to take it off. The case is no longer rare: while the server cannot say whether a folder is an
  instance (§ 2.1), a wrong folder chosen at first use stays on the list unmarked. The PRD's
  *Project switcher* names removal only for a missing instance, but nothing in it forbids removing
  another. Sources: PRD § Core Features *Project switcher*; SRS FR-10, AC-19; UXD UX-F5, UX-S9,
  UX-I15, UX-A4.
- **If overridden:** SRS FR-10's second sentence is the one that moves instead, through the SRS's own
  companion, and § 2.1's wrong-folder case needs a removal of its own.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
