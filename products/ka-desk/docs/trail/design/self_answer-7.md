# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Sources re-read:** None. The answer rests only on documents in this repository: the design
  language, the UXD and the SDD. It relies on no claim about a source outside it.
- **Inputs read:** DESIGN Settled (version 5), whole · DESIGN companion no Status line · UXD Settled
  (version 7), § 5.5 UX-F5, UX-S3a, UX-S9, UX-I6, UX-I14, UX-A4, UX-A9, UX-A10, RN-30, RN-31 · SDD
  Draft (version 6), TO-7 and RN-16 · SDD companion no Status line, § 2.1 · CONTENT Settled
  (version 2), searched for the field's words · design trail `self_answer-6.md` no Status line

## Items worked

### 2.1 — Give the project list's "Project name" field the one-line field contract

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The draft holds, and three things are added.

  The draft's core holds for the reason it gives. UXD version 7 keeps the field and its control
  (UX-F5, `products/ka-desk/docs/UXD.md:L256-L274`; UX-S9 at `L420`; UX-A4 at `L468`; UX-A10 at
  `L474`; RN-30 at `L849-L877`). The design language's *Field* contract names only the answer,
  drop-reason and find fields (`products/ka-desk/docs/DESIGN.md:L458`). The SDD's first slice
  opens a project through this field (TO-7, `products/ka-desk/docs/SDD.md:L475`). One line is
  right: a project's name is a single word, and Enter in the field opens the project (UX-F5
  step 2), so a multi-line box would turn Enter into a line break. The seat is the CDO's. The
  change lands in `DESIGN.md`, binds only that document's consistency, and adds no token. Nothing
  the owner reserved is in it.

  **Addition 1: the in-flight case (check 4, concurrent).** The *Field* paragraph says sending
  "retains the visible text at full contrast while editing is unavailable" (`DESIGN.md:L463-L464`).
  That holds for an answer. It does not hold for this field: UX-F5 step 3 says a second name opened
  while a reading is in flight replaces the first, so the field must stay editable. Without this
  sentence a build would apply the answer field's lock here and break step 3. The pending mark is
  the "named project is being read" line under the instance, which *Not offered and in progress*
  already treats as a text mark (`DESIGN.md:L454`).

  **Addition 2: the empty case (check 4, empty).** The draft leaves the empty field's control to
  `product-design`. Three controls in the UXD share that state: "Send" while the answer field is
  empty (UX-S3a), "Drop the change" while the reason is empty (UX-I4), and "Open the project" while
  this field is empty (UX-F5 step 2). Today the design language gives none of them a treatment. The
  fold should write one rule that covers all three, so this field does not get its own. Which
  treatment it is stays `product-design`'s call. The draft already left it there, and *Not offered
  and in progress* bounds it.

  **Addition 3: the refused case (check 4, refused).** The draft puts the server's refusal under
  the field and naming it. The rule to add is the colour: ink on paper, never waiting red. The
  Don'ts already forbid waiting red for a refusal (`DESIGN.md:L539`), and *Colors* puts a refusal in
  ink and muted text (`DESIGN.md:L292-L294`). Whatever the error says before the server's own words
  is `CONTENT.md`'s, not this document's.

  **Check 3, the settled record.** The draft cites UXD version 6. The UXD has since settled as
  version 7 (`UXD.md:L3-L5`). Version 7 adds "Remove from the list" to every instance row, including
  while the server cannot be reached (RN-31). That puts a removal control on the same row as the
  field. It is an ordinary action, `{components.button}`, so it needs no new contract. The fold's
  inputs line should read UXD version 7. The draft's UXD line numbers for UX-S9, UX-A4, UX-A10 and
  RN-30 are now off by between 4 and 9 lines because of version 7. That is reported here, not
  corrected in the item.

  **Named cases left uncovered.** The *stale* case: when the server can list projects again, the
  field gives way to the list (UX-F5 step 6). Whether a name typed but not opened is kept is an
  experience question. UX-I6 keeps only answers and drop reasons, and the design language does not
  decide it. The *absent* case is already in the draft: "Open the project" is withdrawn with its
  reason while the server cannot be reached, and the text is kept.

  **What would have tipped it.** If UX-F5 had locked the field during a reading, the draft would
  have been confirmed as written.

## Left for the owner

None this run.

## Skipped

None this run. The companion held one open item and no filled slot when this run read it. Its
§ 1 and § 3 read "None."

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
