# Self-answer report — ka-desk software design document

This report records one stand-in round on the software design document's open-issues companion. It confirmed the companion's one item, with additions, and opened the UXD's companion to carry the matching experience entry the SDD says it cannot write.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Sources re-read:** The journey server's own tool list in the shared core, `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, read 2026-12-08: it defines `read_journey`, `read_change_step`, `read_walk_states`, `ask_for_move` and the launcher start and stop tools, and no tool lists an instance's projects. The item's premise, that the server cannot list projects, holds at the source.
- **Inputs read:** SDD Draft (6) · SDD companion no Status line · PRD Settled (8), § Core Features *Project switcher* and § Gates & External Dependencies · SRS Settled (6), FR-11, FR-12, FR-54, DR-2, DR-3, AC-18, AC-19 · UXD Settled (5), § 4, UX-F5, UX-F6, § 6, § 7, § 10 and its Open Questions · DESIGN Settled (5), the field contract · CONTENT Settled (2), searched for the project name · the owner's re-cut, `products/ka-desk/docs/trail/sdd/cycle-4.md` · SDD self-answer reports 1 to 7, read for the prior rounds' shape · Writing bar Settled (1.2.1).
- **Liveness:** Checked 2026-12-08: the companion's header names `SDD.md`, a bare filename, and that file sits beside it (`products/ka-desk/docs/SDD_open_issues.md:L3`; `products/ka-desk/docs/SDD.md:L1-L5`).
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling. The directory held reports numbered 1 to 7 on 2026-12-08, so this run takes 8.
- **Scope:** No item list was supplied, so every open item was eligible. The companion holds one item, 2.1, and §§ 1, 3, 4 and 5 each read "None" (`products/ka-desk/docs/SDD_open_issues.md:L37-L55`).

## Items worked

### 2.1 — Let the owner name the project in a labelled field while the server cannot list projects

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Confirm the field, and add the cases the draft did not reach. The item carries `Seat: cdo`, and this run sits in that seat. Its question is an experience: how the owner reaches a project while the journey server cannot list an instance's projects. The product call behind it is already the owner's, made on 2026-12-08 in the SDD's own companion: the owner names the project, and no list is worked out from folders (`products/ka-desk/docs/trail/sdd/cycle-4.md:L76-L82`). What is left is the form, which the SDD's lane table gives the CDO for a slice's observable *Reached when* (`products/ka-desk/docs/SDD.md:L39`). Nothing here binds a person, money or a risk the owner carries, and no ground is out of sight, so the decision is this seat's and not left for the owner.
  The draft holds for the reason it gives. The settled UXD has no way in for this case: UX-F5's failure path and UX-S9's error column only say the projects cannot be listed yet (`products/ka-desk/docs/UXD.md:L259-L260,L369`). The field keeps SRS FR-54's shape, because the gated list is not offered and the rest works (`products/ka-desk/docs/SRS.md:L165`), and the typed project is the last-open project DR-2 already keeps, so the one setting holds nothing new (`products/ka-desk/docs/SRS.md:L250-L251`). The server's tool list, re-read at the source, confirms the premise.
  The draft is incomplete on five cases, and the additions are those cases, not hedges. First use: UX-F6 step 7 and UX-S10 have the server say whether a chosen folder is an instance before the project list opens (`products/ka-desk/docs/UXD.md:L278-L280,L370`), but the server can only say so in answer to a reading, which needs a project name; the SDD's own *Rests on* already takes the folder's word from the first reading (`products/ka-desk/docs/SDD.md:L325`). So the folder joins the list first, the field is where the first project is named, and the first reading's answer is shown under the folder in the server's words; a folder the server says is not an instance stays listed with "Remove from the list", which UX-S9's missing state and UX-I15 already give (`products/ka-desk/docs/UXD.md:L369,L398`). Empty: the opening control is offered only once the field holds text, as "Send" and "Drop the change" are (`products/ka-desk/docs/UXD.md:L363,L383`). Absent: while the server cannot be reached the control is withdrawn with the reason and the text is kept, as UX-S3a and UX-I9 do (`products/ka-desk/docs/UXD.md:L363,L392`). Stale: the field's presence follows the instance's server, as every gated part's does, so it gives way to the list when that server lists its projects, with no new installer (UX-I10; SRS AC-18, `products/ka-desk/docs/SRS.md:L294`); when the code goes is the CTO's, in `switch-and-continue` as TO-7 says. Keyboard: focus is in the field when the list opens with no project open for that instance, Enter opens, Escape closes the list as UX-F5 says, and the label is visible (UX-A4, UX-A10). Concurrent needs no new rule: a second name while a reading is in flight is handled by the generation tags § 3 already requires (`products/ka-desk/docs/SDD.md:L158`). Two defaults are recorded with their reason: the field is empty when the list opens, because the project open now is already named under its instance (UX-S9) and a pre-filled field would make Enter re-open it; and the words "Project name" are the SDD's, kept because they are plain and the Content Manager revises words to `CONTENT.md`, which this run searched and found silent on the field.
  Check 3 found no contradiction. The PRD still gates the switcher and its contingency still holds, because the list is not offered and the rest works (`products/ka-desk/docs/PRD.md:L554-L577`); the PRD is not reopened, because the product call for a slice's content runs through the SDD's companion by the lane table, where the owner made it. The SRS is not reopened either: FR-54 and DR-2 cover the field and no SRS statement is false; adding a requirement for a stand-in that leaves would be an omission no reader is missing, and the CTO wrote both documents and judged the SRS sources enough (SDD RN-16). `DESIGN.md` already holds the field contract the new field reuses (`products/ka-desk/docs/DESIGN.md:L458-L462`); whether its list of fields gains a word is the fold's consequence, not this run's to raise before the UXD decides the form.
  The UXD is owed the matching entry, and the item itself says so: "the UXD's project-list states (UX-F5, UX-S9) need a matching entry, which is the CDO's through `product-uxd`; this SDD cannot write it" (`products/ka-desk/docs/SDD_open_issues.md:L47`). That is one question with a wide consequence, not a split: the entry follows the form confirmed here. The UXD had no companion, so this run opened one with the entry as a choice to confirm, slot at its placeholder, and committed it before writing this slot (see Companions opened). A plain "confirmed" was close; what tipped it was the first-use gap, which the draft's own *If overridden* did not name and which `install-and-use` repeats from the icon.

## Left for the owner

None this run.

## Skipped

None this run. The companion's one item carried an unfilled slot addressed to the CDO, and no item was addressed to another actor (`products/ka-desk/docs/SDD_open_issues.md:L39-L48`, read 2026-12-08).

## Companions opened

- **products/ka-desk/docs/UXD_open_issues.md** — **opened** — companion to `UXD.md`, landed in commit `75b0d6e2fe0c1a7b60938f814e28fa920fedeb38`

The file was stamped from `<CORE>/templates/product-templates/uxd_open_issues_template.md`, whose pointer names `UXD.md`, and named after the document, `UXD_open_issues.md`, beside `products/ka-desk/docs/UXD.md`. It carries a provenance blockquote saying no `product-uxd` run wrote it, and one item in choices to confirm, 2.1, proposing the entry for UX-F5, UX-F6, UX-S9, UX-S10 and § 4 with the additions above. Its confirm-or-override slot is at its placeholder. `git show --stat 75b0d6e2` reports that file alone, 80 insertions. The slot written on the SDD's companion names this file and that commit, in that order, as the skill requires.

## Launchers owed

- **products/ka-desk/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd ka-desk`
- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk UXD`
