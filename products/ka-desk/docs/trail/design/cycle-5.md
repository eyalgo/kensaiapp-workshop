# DESIGN open issues — ka-desk

> Companion to `DESIGN.md`. The CDO authored the design language non-interactively; this file
> holds the calls it made and wants your sign-off on — each with the reason behind it, and what
> moves underneath it if you override — plus the few things it genuinely could not settle, and,
> when a design run has produced output for this product, the pointer to it.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-design`. It folds your answers into `DESIGN.md` and drops the resolved
> items. When nothing is left open, `product-design` **deletes this file**: no file = the
> design language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/design/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§ 3 is not the CDO asking.** The design language is read by everything built after it, and a
> seat downstream can find a rule missing that the authoring run had no occasion to write. That item
> lands in § 3 and is folded by the same run.

> **No `product-design` run wrote this file.** The `companion-self-answer` run of 2026-12-08 on
> `products/ka-desk/docs/UXD_open_issues.md` opened it, in the CDO's seat, while answering that
> companion's § 2.2. Reading the UXD whole for that answer showed that UXD version 6 added a
> "Project name" field to the project list, and the design language, written off UXD version 5,
> gives that field no contract. The file exists to carry that one change to `product-design`. Its
> slot is the next answer round's.

---

## 1. Open issues

None.

## 2. Choices to confirm

### 2.1 Give the project list's "Project name" field the one-line field contract

- **Drafted into DESIGN.md:** Nothing yet — the run that raised this writes no document. Proposed for
  `product-design` to write on its fold, in § Components, *Field*: the "Project name" field uses
  {components.field} as a one-line field, like the find field, with its visible label outside the
  boundary. Its error text is the server's refusal shown under the instance (UX-F5, UX-S9), adjacent
  to the field and naming it, with the typed name kept and focus in the field. "Open the project"
  follows *Not offered and in progress* where UX-F5 withdraws it: while the journey server cannot
  be reached it is replaced by its reason, never a grey button. How it reads while the field is
  still empty, where UX-F5 does not offer it, is `product-design`'s call on the fold.
- **Grounds:** UXD version 6 added the field and its control (UX-F5's steps while the server cannot
  list an instance's projects, UX-S9, UX-A4, UX-A10, RN-30:
  `products/ka-desk/docs/UXD.md:L256-L274, L416, L459, L465, L840-L871`). The design language's
  *Field* paragraph names three fields only: "Answer, drop-reason and find fields use
  {components.field}" (`products/ka-desk/docs/DESIGN.md:L458`), and its inputs line reads UXD
  version 5 (`products/ka-desk/docs/DESIGN.md:L246`). The field is on the path of the SDD's first
  slice, which opens a project through it (SDD TO-7, `products/ka-desk/docs/SDD.md:L475`), so a
  build would otherwise size and style it with no rule. One line, not the answer field's three,
  because a project's name is a single word or slug and Enter in it opens the project (UX-F5 step 2).
- **Confirm or override:** confirm — with three additions. (1) The field stays editable while its
  named project is being read, because UX-F5 step 3 lets a second name replace the first. So the
  Field paragraph's rule that sending keeps the text but stops editing does not apply to it. The
  "being read" line under the instance is the pending text mark that *Not offered and in progress*
  asks for. (2) "Open the project" is offered only once the field holds text, as "Send" is for an
  answer and "Drop the change" is for a reason. Write one treatment for an empty field's control
  that covers all three, not a rule for this field alone. (3) The server's refusal sits in ink on
  paper under the instance and never takes waiting red, as the Don'ts already require. The fold
  reads the settled UXD version 7, not version 6. Version 7's "Remove from the list" on the same
  instance row is an ordinary {components.button} and needs no new contract. Reasoning:
  `products/ka-desk/docs/trail/design/self_answer-7.md` (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the design language

None.
